<script lang="ts">
  import type { AudioSpectrum } from './types';

  export type VisualizerMode = 'neon-ring' | 'orb' | 'both' | 'mirror' | 'bars' | 'wave' | 'aurora' | 'particles' | 'glow';

  let {
    spec = null,
    mode = 'both',
    sensitivity = 1.25,
    primaryColor = 'var(--accent)',
    secondaryColor = '#a855f7',
    coverArtUrl = null,
    autoColor = false,
    hasCoverCenter = false,
    compact = false,
    showIdle = true,
  }: {
    spec?: AudioSpectrum | null;
    mode?: VisualizerMode;
    sensitivity?: number;
    primaryColor?: string;
    secondaryColor?: string;
    coverArtUrl?: string | null;
    autoColor?: boolean;
    hasCoverCenter?: boolean;
    compact?: boolean;
    showIdle?: boolean;
  } = $props();

  let wrapEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);

  const BAR_COUNT = 32;
  const WAVE_COUNT = 40;

  // Smoothed state kept outside Svelte reactivity so 60fps rAF stays ultra-lightweight.
  let smoothBars = new Float32Array(BAR_COUNT);
  let peakCaps = new Float32Array(BAR_COUNT);
  let peakVel = new Float32Array(BAR_COUNT);
  let smoothWave = new Float32Array(WAVE_COUNT);
  let targetBars = new Float32Array(BAR_COUNT);
  let targetWave = new Float32Array(WAVE_COUNT);
  let targetPeak = 0;
  let smoothPeak = 0;
  let isActive = false;
  let phase = 0;
  let wakeLoop: (() => void) | null = null;

  interface Particle {
    x: number;
    y: number;
    vx: number;
    vy: number;
    r: number;
    life: number;
    maxLife: number;
    hollow: boolean;
    hueMix: number;
  }
  const particles: Particle[] = [];

  let resolvedPrimary = '#00e5ff';
  let resolvedSecondary = '#a855f7';
  let extractedColors = $state<[string, string] | null>(null);

  function resolveCssColor(input: string, fallback: string): string {
    if (!input) return fallback;
    if (!input.startsWith('var(')) return input;
    if (!wrapEl || typeof getComputedStyle === 'undefined') return fallback;
    const varName = input.slice(4, -1).trim();
    const val = getComputedStyle(wrapEl).getPropertyValue(varName).trim();
    return val || fallback;
  }

  // Extract two vibrant dominant colors from album artwork on a tiny 16x16 offscreen canvas.
  $effect(() => {
    const url = coverArtUrl;
    if (!autoColor || !url || typeof Image === 'undefined') {
      extractedColors = null;
      return;
    }
    let cancelled = false;
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => {
      if (cancelled) return;
      try {
        const off = document.createElement('canvas');
        off.width = 16;
        off.height = 16;
        const octx = off.getContext('2d', { willReadFrequently: true });
        if (!octx) return;
        octx.drawImage(img, 0, 0, 16, 16);
        const data = octx.getImageData(0, 0, 16, 16).data;
        const candidates: { r: number; g: number; b: number; score: number }[] = [];
        for (let i = 0; i < data.length; i += 4) {
          const r = data[i];
          const g = data[i + 1];
          const b = data[i + 2];
          const max = Math.max(r, g, b);
          const min = Math.min(r, g, b);
          const lum = (max + min) / 510;
          const sat = max === 0 ? 0 : (max - min) / max;
          // Prefer vibrant, readable colors that pop on dark glass.
          if (lum > 0.22 && lum < 0.88 && sat > 0.22) {
            candidates.push({ r, g, b, score: sat * 2 + (1 - Math.abs(lum - 0.58)) });
          }
        }
        if (candidates.length === 0) {
          extractedColors = null;
          return;
        }
        candidates.sort((a, b) => b.score - a.score);
        const first = candidates[0];
        const second =
          candidates.find(
            (c) => Math.abs(c.r - first.r) + Math.abs(c.g - first.g) + Math.abs(c.b - first.b) > 130,
          ) ?? {
            r: Math.min(255, Math.round(first.b * 0.85 + 45)),
            g: Math.min(255, Math.round(first.r * 0.75 + 35)),
            b: Math.min(255, Math.round(first.g * 0.95 + 55)),
          };
        const toHex = (c: { r: number; g: number; b: number }) =>
          `#${[c.r, c.g, c.b].map((n) => Math.max(0, Math.min(255, n)).toString(16).padStart(2, '0')).join('')}`;
        extractedColors = [toHex(first), toHex(second)];
      } catch {
        extractedColors = null;
      }
    };
    img.onerror = () => {
      if (!cancelled) extractedColors = null;
    };
    img.src = url;
    return () => {
      cancelled = true;
    };
  });

  function resample(src: number[] | undefined, dst: Float32Array, scale: number, clampMin: number, clampMax: number) {
    if (!src || src.length === 0) {
      dst.fill(0);
      return;
    }
    const n = dst.length;
    const m = src.length;
    for (let i = 0; i < n; i++) {
      const pos = (i / Math.max(1, n - 1)) * Math.max(0, m - 1);
      const lo = Math.floor(pos);
      const hi = Math.min(m - 1, lo + 1);
      const frac = pos - lo;
      const v0 = Number.isFinite(src[lo]) ? src[lo] : 0;
      const v1 = Number.isFinite(src[hi]) ? src[hi] : 0;
      const v = (v0 + (v1 - v0) * frac) * scale;
      dst[i] = Math.max(clampMin, Math.min(clampMax, v));
    }
  }

  // Push incoming WebSocket audio frames into target buffers.
  $effect(() => {
    const sens = Number.isFinite(sensitivity) && sensitivity > 0 ? sensitivity : 1.25;
    isActive = !!spec?.active;
    if (isActive && spec) {
      resample(spec.bars, targetBars, sens, 0, 1);
      resample(spec.wave, targetWave, sens, -1, 1);
      targetPeak = Math.min(1, Math.max(0, (spec.peak ?? 0) * sens));
    } else {
      targetBars.fill(0);
      targetWave.fill(0);
      targetPeak = 0;
    }
    wakeLoop?.();
  });

  $effect(() => {
    if (autoColor && extractedColors) {
      resolvedPrimary = extractedColors[0];
      resolvedSecondary = extractedColors[1];
    } else {
      resolvedPrimary = resolveCssColor(primaryColor, '#00e5ff');
      resolvedSecondary = resolveCssColor(secondaryColor, '#a855f7');
    }
    wakeLoop?.();
  });

  function roundRectPath(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
    const rad = Math.min(r, w * 0.5, h * 0.5);
    ctx.beginPath();
    ctx.moveTo(x + rad, y);
    ctx.lineTo(x + w - rad, y);
    ctx.quadraticCurveTo(x + w, y, x + w, y + rad);
    ctx.lineTo(x + w, y + h - rad);
    ctx.quadraticCurveTo(x + w, y + h, x + w - rad, y + h);
    ctx.lineTo(x + rad, y + h);
    ctx.quadraticCurveTo(x, y + h, x, y + h - rad);
    ctx.lineTo(x, y + rad);
    ctx.quadraticCurveTo(x, y, x + rad, y);
    ctx.closePath();
  }

  $effect(() => {
    const canvas = canvasEl;
    const wrap = wrapEl;
    if (!canvas || !wrap) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    let width = 1;
    let height = 1;
    let dpr = Math.min(2, window.devicePixelRatio || 1);

    const resize = () => {
      const rect = wrap.getBoundingClientRect();
      width = Math.max(1, rect.width);
      height = Math.max(1, rect.height);
      dpr = Math.min(2, window.devicePixelRatio || 1);
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
    };
    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(wrap);

    let rafId = 0;
    let running = false;
    let lastTs = performance.now();

    const startLoop = () => {
      if (running || document.hidden) return;
      running = true;
      lastTs = performance.now();
      rafId = requestAnimationFrame(draw);
    };
    wakeLoop = startLoop;

    const onVisibility = () => {
      if (document.hidden) {
        running = false;
        cancelAnimationFrame(rafId);
      } else {
        startLoop();
      }
    };
    document.addEventListener('visibilitychange', onVisibility);

    const draw = (now: number) => {
      if (!running) return;
      const dt = Math.min(0.05, (now - lastTs) / 1000);
      lastTs = now;
      const step = dt * 60;
      phase += dt * (isActive ? 2.4 : 0.55);

      // Update smoothed values
      let maxResidual = 0;
      for (let i = 0; i < BAR_COUNT; i++) {
        const tgt = targetBars[i];
        const cur = smoothBars[i];
        const rate = tgt > cur ? 0.52 : 0.15;
        const next = cur + (tgt - cur) * Math.min(1, rate * step);
        smoothBars[i] = next < 0.002 ? 0 : next;
        if (smoothBars[i] > maxResidual) maxResidual = smoothBars[i];

        // Peak-hold cap with smooth gravity
        if (smoothBars[i] >= peakCaps[i]) {
          peakCaps[i] = smoothBars[i];
          peakVel[i] = 0;
        } else {
          peakVel[i] += 0.002 * step;
          peakCaps[i] = Math.max(smoothBars[i], peakCaps[i] - peakVel[i] * step);
        }
        if (peakCaps[i] > maxResidual) maxResidual = peakCaps[i];
      }
      for (let i = 0; i < WAVE_COUNT; i++) {
        const tgt = targetWave[i];
        smoothWave[i] += (tgt - smoothWave[i]) * Math.min(1, 0.42 * step);
      }
      smoothPeak += (targetPeak - smoothPeak) * Math.min(1, 0.25 * step);

      let bass = 0;
      for (let i = 0; i < 6; i++) bass += smoothBars[i];
      bass /= 6;
      let mid = 0;
      for (let i = 6; i < 18; i++) mid += smoothBars[i];
      mid /= 12;

      ctx.save();
      ctx.scale(dpr, dpr);
      ctx.clearRect(0, 0, width, height);

      const c1 = resolvedPrimary;
      const c2 = resolvedSecondary;
      const activeMode = mode;

      // 1. Ambient reactive glow backdrop
      if (!compact && (activeMode === 'both' || activeMode === 'glow' || activeMode === 'orb' || activeMode === 'mirror')) {
        const g1 = ctx.createRadialGradient(
          width * 0.28,
          height * 0.62,
          2,
          width * 0.28,
          height * 0.62,
          Math.max(width, height) * (0.34 + bass * 0.28),
        );
        g1.addColorStop(0, c1);
        g1.addColorStop(1, 'transparent');
        ctx.globalAlpha = isActive ? 0.16 + bass * 0.28 : 0.05;
        ctx.fillStyle = g1;
        ctx.fillRect(0, 0, width, height);

        const g2 = ctx.createRadialGradient(
          width * 0.72,
          height * 0.36,
          2,
          width * 0.72,
          height * 0.36,
          Math.max(width, height) * (0.3 + mid * 0.24),
        );
        g2.addColorStop(0, c2);
        g2.addColorStop(1, 'transparent');
        ctx.globalAlpha = isActive ? 0.14 + mid * 0.24 : 0.04;
        ctx.fillStyle = g2;
        ctx.fillRect(0, 0, width, height);
        ctx.globalAlpha = 1;
      }

      // 2. Orb / Vinyl Radial Spectrum mode ('orb' or 'glow')
      if (activeMode === 'orb' || activeMode === 'glow') {
        const cx = width / 2;
        const cy = height / 2;
        const minDim = Math.min(width, height);
        const baseR = minDim * (hasCoverCenter ? 0.26 + bass * 0.035 : 0.22 + bass * 0.06);
        const maxBarLen = minDim * (hasCoverCenter ? 0.19 : 0.23);

        // Inner breathing halo
        const orbGrad = ctx.createRadialGradient(cx, cy, baseR * 0.25, cx, cy, baseR * 1.55);
        orbGrad.addColorStop(0, c1);
        orbGrad.addColorStop(0.55, c2);
        orbGrad.addColorStop(1, 'transparent');
        ctx.globalAlpha = isActive ? 0.28 + bass * 0.38 : 0.12;
        ctx.fillStyle = orbGrad;
        ctx.beginPath();
        ctx.arc(cx, cy, baseR * 1.55, 0, Math.PI * 2);
        ctx.fill();

        // Radial spectrum spokes around the ring
        ctx.globalAlpha = isActive ? 0.96 : 0.28;
        const spokeCount = BAR_COUNT * 2;
        for (let i = 0; i < spokeCount; i++) {
          const bandIdx = i < BAR_COUNT ? i : spokeCount - 1 - i;
          const v = smoothBars[bandIdx];
          const angle = (i / spokeCount) * Math.PI * 2 - Math.PI / 2 + phase * 0.09;
          const len = Math.max(3.5, v * maxBarLen);
          const x1 = cx + Math.cos(angle) * (baseR + 3);
          const y1 = cy + Math.sin(angle) * (baseR + 3);
          const x2 = cx + Math.cos(angle) * (baseR + 3 + len);
          const y2 = cy + Math.sin(angle) * (baseR + 3 + len);

          ctx.strokeStyle = i % 2 === 0 ? c1 : c2;
          ctx.lineWidth = Math.max(2.2, (minDim / spokeCount) * 1.45);
          ctx.lineCap = 'round';
          ctx.beginPath();
          ctx.moveTo(x1, y1);
          ctx.lineTo(x2, y2);
          ctx.stroke();
        }

        // Crisp center ring
        ctx.globalAlpha = isActive ? 0.78 + smoothPeak * 0.22 : 0.24;
        ctx.strokeStyle = c1;
        ctx.lineWidth = 2.2;
        ctx.beginPath();
        ctx.arc(cx, cy, baseR, 0, Math.PI * 2);
        ctx.stroke();
        ctx.globalAlpha = 1;
      }

      // 3. Monstercat-Style Mirror Center-Out Bars mode
      if (activeMode === 'mirror') {
        const midY = height / 2;
        const slotW = width / BAR_COUNT;
        const barW = Math.max(2.5, slotW * 0.62);
        const barGrad = ctx.createLinearGradient(0, 0, 0, height);
        barGrad.addColorStop(0, c2);
        barGrad.addColorStop(0.5, c1);
        barGrad.addColorStop(1, c2);

        // Glowing center horizon line
        ctx.globalAlpha = isActive ? 0.35 + bass * 0.35 : 0.2;
        ctx.strokeStyle = c1;
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.moveTo(0, midY);
        ctx.lineTo(width, midY);
        ctx.stroke();

        ctx.fillStyle = barGrad;
        for (let i = 0; i < BAR_COUNT; i++) {
          // Symmetric bass-centered mapping (lows in center, highs outward)
          const symIdx = Math.abs(i - (BAR_COUNT - 1) / 2) / ((BAR_COUNT - 1) / 2);
          const band = Math.min(BAR_COUNT - 1, Math.floor(symIdx * (BAR_COUNT - 1)));
          const v = smoothBars[band];
          const halfH = Math.max(2.5, v * (height * 0.43));
          const x = i * slotW + (slotW - barW) / 2;
          ctx.globalAlpha = isActive ? 0.94 : 0.22;
          roundRectPath(ctx, x, midY - halfH, barW, halfH * 2, barW * 0.48);
          ctx.fill();

          if (!compact && peakCaps[band] > 0.06) {
            const pH = peakCaps[band] * (height * 0.43);
            ctx.globalAlpha = 0.92;
            ctx.fillStyle = '#ffffff';
            roundRectPath(ctx, x, midY - pH - 3.5, barW, 2.2, 1.1);
            ctx.fill();
            roundRectPath(ctx, x, midY + pH + 1.3, barW, 2.2, 1.1);
            ctx.fill();
            ctx.fillStyle = barGrad;
          }
        }
        ctx.globalAlpha = 1;
      }

      // 4. Pro EQ Bars (for 'bars' and 'both')
      if (activeMode === 'bars' || activeMode === 'both') {
        const count = compact ? 14 : BAR_COUNT;
        const slotW = width / count;
        const barW = Math.max(2, slotW * (compact ? 0.68 : 0.62));
        const floorY = compact ? height - 1 : height * 0.84;
        const maxH = floorY - (compact ? 2 : 10);

        const barGrad = ctx.createLinearGradient(0, floorY - maxH, 0, floorY);
        barGrad.addColorStop(0, '#ffffff');
        barGrad.addColorStop(0.18, c2);
        barGrad.addColorStop(0.65, c1);
        barGrad.addColorStop(1, c1);

        const maxRefH = Math.max(1, height - floorY - 2);
        const refGrad = !compact ? ctx.createLinearGradient(0, floorY + 2, 0, floorY + 2 + maxRefH) : null;
        if (refGrad) {
          refGrad.addColorStop(0, c1);
          refGrad.addColorStop(1, 'transparent');
        }

        for (let i = 0; i < count; i++) {
          const srcIdx = compact ? Math.floor((i / count) * BAR_COUNT) : i;
          const v = smoothBars[srcIdx];
          const h = Math.max(compact ? 2.5 : 4, v * maxH);
          const x = i * slotW + (slotW - barW) / 2;
          const y = floorY - h;

          ctx.fillStyle = barGrad;
          ctx.globalAlpha = isActive ? (activeMode === 'both' ? 0.88 : 0.96) : 0.22;
          roundRectPath(ctx, x, y, barW, h, barW * 0.48);
          ctx.fill();

          if (!compact && refGrad) {
            // Floor reflection (shared gradient avoids per-bar allocation)
            const refH = Math.min(maxRefH, h * 0.28);
            if (refH > 1) {
              ctx.fillStyle = refGrad;
              ctx.globalAlpha = isActive ? 0.24 : 0.05;
              roundRectPath(ctx, x, floorY + 2, barW, refH, barW * 0.35);
              ctx.fill();
            }

            // Crisp Peak-Hold Cap
            const capH = peakCaps[srcIdx] * maxH;
            if (capH > 5) {
              const capY = Math.max(2, floorY - capH - 4);
              ctx.fillStyle = '#ffffff';
              ctx.globalAlpha = isActive ? 0.94 : 0.24;
              roundRectPath(ctx, x, capY, barW, 2.4, 1.2);
              ctx.fill();
            }
          }
        }
        ctx.globalAlpha = 1;
      }

      // 5. Layered Aurora Bezier Waveform (for 'wave' and 'both')
      if (activeMode === 'wave' || activeMode === 'both') {
        const midY = activeMode === 'both' ? height * 0.42 : height * 0.5;
        const amp = height * (compact ? 0.36 : 0.34);

        const buildWave = (amplitude: number, phaseShift = 0) => {
          ctx.beginPath();
          for (let i = 0; i < WAVE_COUNT; i++) {
            const x = (i / (WAVE_COUNT - 1)) * width;
            const val = smoothWave[i] * Math.cos(phaseShift) + (smoothBars[i % BAR_COUNT] - 0.3) * 0.18 * Math.sin(phaseShift);
            const y = midY - val * amplitude;
            if (i === 0) {
              ctx.moveTo(x, y);
            } else {
              const prevX = ((i - 1) / (WAVE_COUNT - 1)) * width;
              const prevVal =
                smoothWave[i - 1] * Math.cos(phaseShift) +
                (smoothBars[(i - 1) % BAR_COUNT] - 0.3) * 0.18 * Math.sin(phaseShift);
              const prevY = midY - prevVal * amplitude;
              const cx = (prevX + x) / 2;
              const cy = (prevY + y) / 2;
              ctx.quadraticCurveTo(prevX, prevY, cx, cy);
            }
          }
          ctx.lineTo(width, midY - smoothWave[WAVE_COUNT - 1] * amplitude);
        };

        const strokeGrad = ctx.createLinearGradient(0, 0, width, 0);
        strokeGrad.addColorStop(0, c1);
        strokeGrad.addColorStop(0.5, c2);
        strokeGrad.addColorStop(1, c1);

        // Soft gradient fill underneath
        buildWave(amp);
        ctx.lineTo(width, height);
        ctx.lineTo(0, height);
        ctx.closePath();
        const fillGrad = ctx.createLinearGradient(0, midY - amp, 0, height);
        fillGrad.addColorStop(0, c1);
        fillGrad.addColorStop(1, 'transparent');
        ctx.globalAlpha = isActive ? (activeMode === 'wave' ? 0.3 : 0.16) : 0.04;
        ctx.fillStyle = fillGrad;
        ctx.fill();

        // Secondary aurora harmonic ribbon in wave mode
        if (!compact && activeMode === 'wave' && isActive) {
          buildWave(amp * 0.72, 0.65);
          ctx.strokeStyle = c2;
          ctx.lineWidth = 2;
          ctx.globalAlpha = 0.45;
          ctx.stroke();
        }

        // Outer neon glow stroke
        if (!compact && isActive) {
          buildWave(amp);
          ctx.strokeStyle = strokeGrad;
          ctx.lineWidth = 6;
          ctx.lineCap = 'round';
          ctx.lineJoin = 'round';
          ctx.globalAlpha = 0.24;
          ctx.stroke();
        }

        // Crisp core line
        buildWave(amp);
        ctx.strokeStyle = strokeGrad;
        ctx.lineWidth = compact ? 1.8 : 2.5;
        ctx.lineCap = 'round';
        ctx.lineJoin = 'round';
        ctx.globalAlpha = isActive ? 0.98 : 0.3;
        ctx.stroke();
        ctx.globalAlpha = 1;
      }

      // 5. Neon Ring + Ember Particle Burst mode ('neon-ring')
      if (activeMode === 'neon-ring') {
        const cx = width / 2;
        const cy = height * 0.46;
        const minDim = Math.min(width, height);
        const baseR = minDim * (0.27 + bass * 0.045);
        const pts = 96;

        // Spawn ember/spark particles from the ring on energy peaks
        const spawnCount = isActive ? Math.floor(1 + (bass + smoothPeak) * 4.5) : Math.random() < 0.15 ? 1 : 0;
        for (let s = 0; s < spawnCount && particles.length < 75; s++) {
          // Bias some sparks toward the top crown (-PI/2) like the classic neon ring burst
          const topBias = Math.random() < 0.42;
          const angle = topBias
            ? -Math.PI / 2 + (Math.random() - 0.5) * 0.75
            : Math.random() * Math.PI * 2;
          const speed = (18 + Math.random() * 44) * (0.55 + bass * 1.4);
          particles.push({
            x: cx + Math.cos(angle) * baseR,
            y: cy + Math.sin(angle) * baseR,
            vx: Math.cos(angle) * speed + (Math.random() - 0.5) * 14,
            vy: Math.sin(angle) * speed - (topBias ? 18 : 6),
            r: 1.5 + Math.random() * 3.2,
            life: 0,
            maxLife: 0.7 + Math.random() * 1.1,
            hollow: Math.random() < 0.45,
            hueMix: Math.random(),
          });
        }

        // Update & render floating ember particles
        for (let i = particles.length - 1; i >= 0; i--) {
          const p = particles[i];
          p.life += dt;
          if (p.life >= p.maxLife) {
            particles.splice(i, 1);
            continue;
          }
          p.x += p.vx * dt;
          p.y += p.vy * dt;
          p.vx *= 0.985;
          p.vy *= 0.985;
          const alpha = (1 - p.life / p.maxLife) * (isActive ? 0.9 : 0.4);
          ctx.save();
          ctx.globalAlpha = alpha;
          const pColor = p.hueMix < 0.5 ? c1 : c2;
          if (p.hollow) {
            ctx.strokeStyle = pColor;
            ctx.lineWidth = 1.4;
            ctx.beginPath();
            ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
            ctx.stroke();
          } else {
            ctx.fillStyle = pColor;
            ctx.beginPath();
            ctx.arc(p.x, p.y, p.r * 0.85, 0, Math.PI * 2);
            ctx.fill();
          }
          ctx.restore();
        }

        const ringGrad = ctx.createLinearGradient(cx - baseR, cy + baseR, cx + baseR, cy - baseR);
        ringGrad.addColorStop(0, c2);
        ringGrad.addColorStop(0.55, c1);
        ringGrad.addColorStop(1, '#fbbf24');

        const buildRing = (ampScale: number) => {
          ctx.beginPath();
          for (let i = 0; i <= pts; i++) {
            const t = i / pts;
            const angle = -Math.PI / 2 + t * Math.PI * 2;
            const bIdx = Math.floor(((i % pts) / pts) * BAR_COUNT);
            const wIdx = Math.floor(((i % pts) / pts) * WAVE_COUNT);
            // Crown burst emphasis near top of circle (-PI/2) + smooth radial ripple everywhere
            const distFromTop = Math.min(t, 1 - t);
            const crown = Math.exp(-Math.pow(distFromTop * 11, 2));
            const spike =
              (smoothWave[wIdx] * 0.65 + smoothBars[bIdx] * 0.75) *
              (0.28 + crown * 1.45) *
              minDim *
              0.16 *
              ampScale;
            const r = baseR + (isActive ? spike : Math.sin(phase * 2 + i * 0.35) * 1.6);
            const px = cx + Math.cos(angle) * r;
            const py = cy + Math.sin(angle) * r;
            if (i === 0) ctx.moveTo(px, py);
            else ctx.lineTo(px, py);
          }
          ctx.closePath();
        };

        // Soft outer neon halo
        buildRing(1.0);
        ctx.strokeStyle = ringGrad;
        ctx.lineWidth = 10;
        ctx.globalAlpha = isActive ? 0.26 + bass * 0.25 : 0.14;
        ctx.stroke();

        // Mid glow
        buildRing(1.0);
        ctx.strokeStyle = ringGrad;
        ctx.lineWidth = 5;
        ctx.globalAlpha = isActive ? 0.55 : 0.28;
        ctx.stroke();

        // Crisp neon core
        buildRing(1.0);
        ctx.strokeStyle = ringGrad;
        ctx.lineWidth = 2.6;
        ctx.globalAlpha = isActive ? 1 : 0.65;
        ctx.stroke();
        ctx.globalAlpha = 1;
      }

      // 6. Aurora Ribbons mode ('aurora')
      if (activeMode === 'aurora') {
        const layers = [
          { color: c1, freq: 1.4, shift: 0, amp: 0.24, yBase: 0.54, alpha: 0.38 },
          { color: c2, freq: 2.1, shift: 1.9, amp: 0.2, yBase: 0.48, alpha: 0.34 },
          { color: '#34d399', freq: 1.7, shift: 3.6, amp: 0.16, yBase: 0.6, alpha: 0.26 },
        ];
        for (const layer of layers) {
          ctx.beginPath();
          ctx.moveTo(0, height);
          const steps = 48;
          for (let i = 0; i <= steps; i++) {
            const x = (i / steps) * width;
            const bIdx = Math.min(BAR_COUNT - 1, Math.floor((i / steps) * BAR_COUNT));
            const energy = smoothBars[bIdx] * (isActive ? 1 : 0.12);
            const y =
              height * layer.yBase -
              energy * height * layer.amp -
              Math.sin(phase * layer.freq + i * 0.22 + layer.shift) * height * (0.04 + bass * 0.08);
            ctx.lineTo(x, y);
          }
          ctx.lineTo(width, height);
          ctx.closePath();
          const grad = ctx.createLinearGradient(0, height * 0.18, 0, height);
          grad.addColorStop(0, layer.color);
          grad.addColorStop(1, 'transparent');
          ctx.globalAlpha = isActive ? layer.alpha + bass * 0.25 : 0.14;
          ctx.fillStyle = grad;
          ctx.fill();
        }
        ctx.globalAlpha = 1;
      }

      // 7. Galaxy Particles & Shockwaves mode ('particles')
      if (activeMode === 'particles') {
        const cx = width / 2;
        const cy = height * 0.46;
        const count = 42;
        for (let i = 0; i < count; i++) {
          const angle = (i / count) * Math.PI * 2 + phase * (i % 2 === 0 ? 0.22 : -0.16);
          const bVal = smoothBars[i % BAR_COUNT];
          const orbit = (0.14 + ((i * 37) % 100) / 140) * Math.min(width, height) * (0.62 + bVal * 0.55);
          const px = cx + Math.cos(angle) * orbit;
          const py = cy + Math.sin(angle) * orbit;
          const rad = (2 + bVal * 7.5) * (isActive ? 1 : 0.55);
          ctx.save();
          ctx.globalAlpha = isActive ? 0.35 + bVal * 0.65 : 0.22;
          ctx.fillStyle = i % 2 === 0 ? c1 : c2;
          ctx.beginPath();
          ctx.arc(px, py, rad, 0, Math.PI * 2);
          ctx.fill();
          ctx.restore();
        }
        // Subtle bass shockwave ring
        const waveR = Math.min(width, height) * (0.12 + ((phase * 0.45) % 0.42) + bass * 0.12);
        ctx.strokeStyle = c1;
        ctx.lineWidth = 2;
        ctx.globalAlpha = isActive ? Math.max(0, 0.45 - ((phase * 0.45) % 0.42)) : 0.08;
        ctx.beginPath();
        ctx.arc(cx, cy, waveR, 0, Math.PI * 2);
        ctx.stroke();
        ctx.globalAlpha = 1;
      }

      ctx.restore();
      // Idle-stop rAF once silent and decayed to save battery/GPU on Android WebView.
      if (!isActive && maxResidual <= 0.002) {
        running = false;
        return;
      }
      rafId = requestAnimationFrame(draw);
    };

    startLoop();
    return () => {
      running = false;
      wakeLoop = null;
      cancelAnimationFrame(rafId);
      document.removeEventListener('visibilitychange', onVisibility);
      ro.disconnect();
    };
  });
</script>

<div class="spectrum-canvas" class:compact bind:this={wrapEl}>
  <canvas bind:this={canvasEl} aria-hidden="true"></canvas>

  {#if showIdle && !compact}
    {#if !spec}
      <div class="idle">Listening to Windows audio…</div>
    {:else if !spec.active}
      <div class="idle">Silent</div>
    {/if}
  {/if}
</div>

<style>
  .spectrum-canvas {
    position: relative;
    width: 100%;
    height: 100%;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
    pointer-events: none;
  }
  .idle {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: calc(2.3vmin * var(--font-scale, 1));
    font-weight: 500;
    color: var(--mute);
    pointer-events: none;
    z-index: 2;
  }
</style>
