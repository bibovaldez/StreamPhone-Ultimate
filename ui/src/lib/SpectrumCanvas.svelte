<script lang="ts">
  import type { AudioSpectrum } from './types';

  export type VisualizerMode = 'both' | 'bars' | 'mirror' | 'wave' | 'glow' | 'orb';

  let {
    spec = null,
    mode = 'both',
    sensitivity = 1.25,
    primaryColor = 'var(--accent)',
    secondaryColor = '#a855f7',
    compact = false,
    showIdle = true,
  }: {
    spec?: AudioSpectrum | null;
    mode?: VisualizerMode;
    sensitivity?: number;
    primaryColor?: string;
    secondaryColor?: string;
    compact?: boolean;
    showIdle?: boolean;
  } = $props();

  let wrapEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);

  const BAR_COUNT = 28;
  const WAVE_COUNT = 36;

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

  let resolvedPrimary = '#00e5ff';
  let resolvedSecondary = '#a855f7';

  function resolveCssColor(input: string, fallback: string): string {
    if (!input) return fallback;
    if (!input.startsWith('var(')) return input;
    if (!wrapEl || typeof getComputedStyle === 'undefined') return fallback;
    const varName = input.slice(4, -1).trim();
    const val = getComputedStyle(wrapEl).getPropertyValue(varName).trim();
    return val || fallback;
  }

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
  });

  $effect(() => {
    resolvedPrimary = resolveCssColor(primaryColor, '#00e5ff');
    resolvedSecondary = resolveCssColor(secondaryColor, '#a855f7');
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
    let lastTs = performance.now();

    const draw = (now: number) => {
      const dt = Math.min(0.05, (now - lastTs) / 1000);
      lastTs = now;
      const step = dt * 60;
      phase += dt * (isActive ? 2.4 : 0.6);

      // Update smoothed values
      let maxEnergy = 0;
      for (let i = 0; i < BAR_COUNT; i++) {
        const tgt = targetBars[i];
        const cur = smoothBars[i];
        const rate = tgt > cur ? 0.5 : 0.16;
        const next = cur + (tgt - cur) * Math.min(1, rate * step);
        smoothBars[i] = next < 0.002 ? 0 : next;
        if (smoothBars[i] > maxEnergy) maxEnergy = smoothBars[i];

        // Peak-hold cap with gravity
        if (smoothBars[i] >= peakCaps[i]) {
          peakCaps[i] = smoothBars[i];
          peakVel[i] = 0;
        } else {
          peakVel[i] += 0.0022 * step;
          peakCaps[i] = Math.max(smoothBars[i], peakCaps[i] - peakVel[i] * step);
        }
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
      for (let i = 6; i < 16; i++) mid += smoothBars[i];
      mid /= 10;

      ctx.save();
      ctx.scale(dpr, dpr);
      ctx.clearRect(0, 0, width, height);

      const c1 = resolvedPrimary;
      const c2 = resolvedSecondary;
      const activeMode = mode;

      // 1. Ambient reactive glow backdrop (for 'both', 'glow', 'orb', 'mirror')
      if (!compact && (activeMode === 'both' || activeMode === 'glow' || activeMode === 'orb' || activeMode === 'mirror')) {
        const g1 = ctx.createRadialGradient(
          width * 0.28,
          height * 0.62,
          2,
          width * 0.28,
          height * 0.62,
          Math.max(width, height) * (0.34 + bass * 0.26),
        );
        g1.addColorStop(0, c1);
        g1.addColorStop(1, 'transparent');
        ctx.globalAlpha = isActive ? 0.14 + bass * 0.26 : 0.06;
        ctx.fillStyle = g1;
        ctx.fillRect(0, 0, width, height);

        const g2 = ctx.createRadialGradient(
          width * 0.72,
          height * 0.38,
          2,
          width * 0.72,
          height * 0.38,
          Math.max(width, height) * (0.3 + mid * 0.24),
        );
        g2.addColorStop(0, c2);
        g2.addColorStop(1, 'transparent');
        ctx.globalAlpha = isActive ? 0.12 + mid * 0.24 : 0.05;
        ctx.fillStyle = g2;
        ctx.fillRect(0, 0, width, height);
        ctx.globalAlpha = 1;
      }

      // 2. Orb / Radial Spectrum mode ('orb' or 'glow')
      if (activeMode === 'orb' || activeMode === 'glow') {
        const cx = width / 2;
        const cy = height / 2;
        const minDim = Math.min(width, height);
        const baseR = minDim * (0.22 + bass * 0.06);
        const maxBarLen = minDim * 0.22;

        // Inner breathing halo
        const orbGrad = ctx.createRadialGradient(cx, cy, baseR * 0.1, cx, cy, baseR * 1.45);
        orbGrad.addColorStop(0, c1);
        orbGrad.addColorStop(0.6, c2);
        orbGrad.addColorStop(1, 'transparent');
        ctx.globalAlpha = isActive ? 0.26 + bass * 0.38 : 0.12;
        ctx.fillStyle = orbGrad;
        ctx.beginPath();
        ctx.arc(cx, cy, baseR * 1.45, 0, Math.PI * 2);
        ctx.fill();

        // Radial spectrum spokes around the ring
        ctx.globalAlpha = isActive ? 0.95 : 0.3;
        const spokeCount = BAR_COUNT * 2;
        for (let i = 0; i < spokeCount; i++) {
          const bandIdx = i < BAR_COUNT ? i : spokeCount - 1 - i;
          const v = smoothBars[bandIdx];
          const angle = (i / spokeCount) * Math.PI * 2 - Math.PI / 2 + phase * 0.12;
          const len = Math.max(3, v * maxBarLen);
          const x1 = cx + Math.cos(angle) * (baseR + 2);
          const y1 = cy + Math.sin(angle) * (baseR + 2);
          const x2 = cx + Math.cos(angle) * (baseR + 2 + len);
          const y2 = cy + Math.sin(angle) * (baseR + 2 + len);

          ctx.strokeStyle = i % 2 === 0 ? c1 : c2;
          ctx.lineWidth = Math.max(2, (minDim / spokeCount) * 1.35);
          ctx.lineCap = 'round';
          ctx.beginPath();
          ctx.moveTo(x1, y1);
          ctx.lineTo(x2, y2);
          ctx.stroke();
        }

        // Crisp center ring
        ctx.globalAlpha = isActive ? 0.7 + smoothPeak * 0.3 : 0.22;
        ctx.strokeStyle = c1;
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.arc(cx, cy, baseR, 0, Math.PI * 2);
        ctx.stroke();
        ctx.globalAlpha = 1;
      }

      // 3. Mirror Center-Out Bars mode
      if (activeMode === 'mirror') {
        const midY = height / 2;
        const slotW = width / BAR_COUNT;
        const barW = Math.max(2, slotW * 0.64);
        const barGrad = ctx.createLinearGradient(0, 0, 0, height);
        barGrad.addColorStop(0, c2);
        barGrad.addColorStop(0.5, c1);
        barGrad.addColorStop(1, c2);

        // Center horizon line
        ctx.globalAlpha = 0.25;
        ctx.strokeStyle = c1;
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.moveTo(0, midY);
        ctx.lineTo(width, midY);
        ctx.stroke();

        ctx.fillStyle = barGrad;
        for (let i = 0; i < BAR_COUNT; i++) {
          const v = smoothBars[i];
          const halfH = Math.max(2.5, v * (height * 0.44));
          const x = i * slotW + (slotW - barW) / 2;
          ctx.globalAlpha = isActive ? 0.94 : 0.24;
          roundRectPath(ctx, x, midY - halfH, barW, halfH * 2, barW * 0.45);
          ctx.fill();

          if (!compact && peakCaps[i] > 0.05) {
            const pH = peakCaps[i] * (height * 0.44);
            ctx.globalAlpha = 0.9;
            ctx.fillStyle = '#ffffff';
            ctx.fillRect(x, midY - pH - 2.5, barW, 2);
            ctx.fillRect(x, midY + pH + 0.5, barW, 2);
            ctx.fillStyle = barGrad;
          }
        }
        ctx.globalAlpha = 1;
      }

      // 4. Pro EQ Bars (for 'bars' and 'both')
      if (activeMode === 'bars' || activeMode === 'both') {
        const count = compact ? 14 : BAR_COUNT;
        const slotW = width / count;
        const barW = Math.max(2, slotW * (compact ? 0.68 : 0.64));
        const floorY = compact ? height - 1 : height * 0.84;
        const maxH = floorY - (compact ? 2 : 8);

        const barGrad = ctx.createLinearGradient(0, floorY - maxH, 0, floorY);
        barGrad.addColorStop(0, c2);
        barGrad.addColorStop(0.55, c1);
        barGrad.addColorStop(1, c1);

        for (let i = 0; i < count; i++) {
          const srcIdx = compact ? Math.floor((i / count) * BAR_COUNT) : i;
          const v = smoothBars[srcIdx];
          const h = Math.max(compact ? 2.5 : 4, v * maxH);
          const x = i * slotW + (slotW - barW) / 2;
          const y = floorY - h;

          // Main bar
          ctx.fillStyle = barGrad;
          ctx.globalAlpha = isActive ? (activeMode === 'both' ? 0.86 : 0.96) : 0.22;
          roundRectPath(ctx, x, y, barW, h, barW * 0.45);
          ctx.fill();

          // Floor reflection (non-compact)
          if (!compact) {
            const refH = Math.min(height - floorY - 2, h * 0.28);
            if (refH > 1) {
              const refGrad = ctx.createLinearGradient(0, floorY + 2, 0, floorY + 2 + refH);
              refGrad.addColorStop(0, c1);
              refGrad.addColorStop(1, 'transparent');
              ctx.fillStyle = refGrad;
              ctx.globalAlpha = isActive ? 0.24 : 0.05;
              roundRectPath(ctx, x, floorY + 2, barW, refH, barW * 0.35);
              ctx.fill();
            }

            // Glowing Peak-Hold Cap
            const capH = peakCaps[srcIdx] * maxH;
            if (capH > 5) {
              const capY = Math.max(2, floorY - capH - 3.5);
              ctx.fillStyle = '#ffffff';
              ctx.globalAlpha = isActive ? 0.92 : 0.25;
              roundRectPath(ctx, x, capY, barW, 2.5, 1.25);
              ctx.fill();
            }
          }
        }
        ctx.globalAlpha = 1;
      }

      // 5. Liquid Smooth Bezier Waveform (for 'wave' and 'both')
      if (activeMode === 'wave' || activeMode === 'both') {
        const midY = activeMode === 'both' ? height * 0.44 : height * 0.5;
        const amp = height * (compact ? 0.36 : 0.34);

        const buildWave = (amplitude: number) => {
          ctx.beginPath();
          for (let i = 0; i < WAVE_COUNT; i++) {
            const x = (i / (WAVE_COUNT - 1)) * width;
            const y = midY - smoothWave[i] * amplitude;
            if (i === 0) {
              ctx.moveTo(x, y);
            } else {
              const prevX = ((i - 1) / (WAVE_COUNT - 1)) * width;
              const prevY = midY - smoothWave[i - 1] * amplitude;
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
        ctx.globalAlpha = isActive ? (activeMode === 'wave' ? 0.28 : 0.16) : 0.04;
        ctx.fillStyle = fillGrad;
        ctx.fill();

        // Outer neon glow stroke
        if (!compact && isActive) {
          buildWave(amp);
          ctx.strokeStyle = strokeGrad;
          ctx.lineWidth = 5;
          ctx.lineCap = 'round';
          ctx.lineJoin = 'round';
          ctx.globalAlpha = 0.22;
          ctx.stroke();
        }

        // Crisp core line
        buildWave(amp);
        ctx.strokeStyle = strokeGrad;
        ctx.lineWidth = compact ? 1.8 : 2.4;
        ctx.lineCap = 'round';
        ctx.lineJoin = 'round';
        ctx.globalAlpha = isActive ? 0.96 : 0.3;
        ctx.stroke();
        ctx.globalAlpha = 1;
      }

      ctx.restore();
      rafId = requestAnimationFrame(draw);
    };

    rafId = requestAnimationFrame(draw);
    return () => {
      cancelAnimationFrame(rafId);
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
