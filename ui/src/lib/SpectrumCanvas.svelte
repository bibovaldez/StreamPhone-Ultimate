<script lang="ts">
  import type { AudioSpectrum } from './types';

  let {
    spec = null,
    mode = 'both',
    sensitivity = 1.2,
    primaryColor = 'var(--accent)',
    secondaryColor = '#a855f7',
    compact = false,
    showIdle = true,
  }: {
    spec?: AudioSpectrum | null;
    mode?: 'both' | 'bars' | 'wave' | 'glow';
    sensitivity?: number;
    primaryColor?: string;
    secondaryColor?: string;
    compact?: boolean;
    showIdle?: boolean;
  } = $props();

  const uid = Math.random().toString(36).slice(2, 10);
  const barGradId = `spec-bar-${uid}`;
  const waveStrokeId = `spec-wave-s-${uid}`;
  const waveFillId = `spec-wave-f-${uid}`;
  const glowOrb1Id = `spec-glow1-${uid}`;
  const glowOrb2Id = `spec-glow2-${uid}`;

  const sens = $derived(Number.isFinite(sensitivity) && sensitivity > 0 ? sensitivity : 1.2);
  const isActive = $derived(!!spec?.active);

  const bars = $derived.by(() => {
    const raw = spec?.bars && spec.bars.length > 0 ? spec.bars : Array(24).fill(0);
    return raw.map((v) => Math.min(1, Math.max(0.03, (Number.isFinite(v) ? v : 0) * sens)));
  });

  const wavePaths = $derived.by(() => {
    const pts = spec?.wave && spec.wave.length > 0 ? spec.wave : Array(32).fill(0);
    const coords = pts.map((v, i) => {
      const x = (i / Math.max(1, pts.length - 1)) * 100;
      const clamped = Math.max(-1, Math.min(1, (Number.isFinite(v) ? v : 0) * sens));
      const y = 50 - clamped * (compact ? 36 : 40);
      return { x, y };
    });

    if (coords.length < 2) {
      return {
        line: 'M 0 50 L 100 50',
        area: 'M 0 50 L 100 50 L 100 100 L 0 100 Z',
      };
    }

    let d = `M ${coords[0].x.toFixed(2)} ${coords[0].y.toFixed(2)}`;
    if (coords.length === 2) {
      d += ` L ${coords[1].x.toFixed(2)} ${coords[1].y.toFixed(2)}`;
    } else {
      const m0x = (coords[0].x + coords[1].x) / 2;
      const m0y = (coords[0].y + coords[1].y) / 2;
      d += ` L ${m0x.toFixed(2)} ${m0y.toFixed(2)}`;
      for (let i = 1; i < coords.length - 1; i++) {
        const mx = (coords[i].x + coords[i + 1].x) / 2;
        const my = (coords[i].y + coords[i + 1].y) / 2;
        d += ` Q ${coords[i].x.toFixed(2)} ${coords[i].y.toFixed(2)} ${mx.toFixed(2)} ${my.toFixed(2)}`;
      }
      const last = coords[coords.length - 1];
      d += ` L ${last.x.toFixed(2)} ${last.y.toFixed(2)}`;
    }

    return {
      line: d,
      area: `${d} L 100 100 L 0 100 Z`,
    };
  });

  const energy = $derived.by(() => {
    const bassSlice = bars.slice(0, 6);
    const midSlice = bars.slice(6, 15);
    const trebleSlice = bars.slice(15);
    const avg = (arr: number[]) => (arr.length ? arr.reduce((a, b) => a + b, 0) / arr.length : 0);
    const bass = Math.min(1, avg(bassSlice));
    const mid = Math.min(1, avg(midSlice));
    const treble = Math.min(1, avg(trebleSlice));
    const peak = Math.min(1, Math.max(0, (spec?.peak ?? 0) * sens));
    return { bass, mid, treble, peak };
  });

  const showGlow = $derived(mode === 'glow' || mode === 'both');
  const showBars = $derived(mode === 'bars' || mode === 'both');
  const showWave = $derived(mode === 'wave' || mode === 'both');
</script>

<div class="spectrum-canvas" class:compact>
  {#if showGlow}
    <svg class="layer glow-layer" viewBox="0 0 100 100" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <defs>
        <radialGradient id={glowOrb1Id} cx="50%" cy="50%" r="50%">
          <stop offset="0%" stop-color={primaryColor} stop-opacity={isActive ? (0.35 + energy.bass * 0.45).toFixed(2) : '0.12'} />
          <stop offset="65%" stop-color={primaryColor} stop-opacity={isActive ? (0.1 + energy.bass * 0.2).toFixed(2) : '0.03'} />
          <stop offset="100%" stop-color={primaryColor} stop-opacity="0" />
        </radialGradient>
        <radialGradient id={glowOrb2Id} cx="50%" cy="50%" r="50%">
          <stop offset="0%" stop-color={secondaryColor} stop-opacity={isActive ? (0.28 + energy.mid * 0.45).toFixed(2) : '0.1'} />
          <stop offset="70%" stop-color={secondaryColor} stop-opacity={isActive ? (0.08 + energy.treble * 0.16).toFixed(2) : '0.02'} />
          <stop offset="100%" stop-color={secondaryColor} stop-opacity="0" />
        </radialGradient>
      </defs>

      <circle
        cx={mode === 'glow' ? 36 : 25}
        cy={mode === 'glow' ? 52 : 65}
        r={mode === 'glow' ? 28 + energy.bass * 26 : 22 + energy.bass * 18}
        fill="url(#{glowOrb1Id})"
      />
      <circle
        cx={mode === 'glow' ? 66 : 75}
        cy={mode === 'glow' ? 48 : 35}
        r={mode === 'glow' ? 24 + energy.mid * 24 : 20 + energy.mid * 16}
        fill="url(#{glowOrb2Id})"
      />

      {#if mode === 'glow'}
        <circle
          cx="50"
          cy="50"
          r={(14 + energy.bass * 22).toFixed(1)}
          fill="none"
          stroke={primaryColor}
          stroke-width="1.4"
          stroke-opacity={isActive ? (0.4 + energy.peak * 0.5).toFixed(2) : '0.18'}
        />
        <circle
          cx="50"
          cy="50"
          r={(24 + energy.peak * 20).toFixed(1)}
          fill="none"
          stroke={secondaryColor}
          stroke-width="1"
          stroke-opacity={isActive ? (0.25 + energy.mid * 0.45).toFixed(2) : '0.1'}
        />
      {/if}
    </svg>
  {/if}

  {#if showBars}
    <svg class="layer bars-layer" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
      <defs>
        <linearGradient id={barGradId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color={secondaryColor} />
          <stop offset="100%" stop-color={primaryColor} />
        </linearGradient>
      </defs>
      {#each bars as v, i (i)}
        {@const slotW = 100 / bars.length}
        {@const barW = slotW * (compact ? 0.66 : 0.64)}
        {@const x = i * slotW + (slotW - barW) / 2}
        {@const h = Math.max(compact ? 6 : 4, v * 94)}
        {@const y = 98 - h}
        <rect
          {x}
          {y}
          width={barW}
          height={h}
          rx={barW * 0.42}
          ry={barW * 0.42}
          fill="url(#{barGradId})"
          fill-opacity={isActive ? (mode === 'both' ? 0.85 : 0.95) : 0.24}
        />
      {/each}
    </svg>
  {/if}

  {#if showWave}
    <svg class="layer wave-layer" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
      <defs>
        <linearGradient id={waveStrokeId} x1="0" y1="0" x2="1" y2="0">
          <stop offset="0%" stop-color={primaryColor} />
          <stop offset="50%" stop-color={secondaryColor} />
          <stop offset="100%" stop-color={primaryColor} />
        </linearGradient>
        <linearGradient id={waveFillId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color={primaryColor} stop-opacity={isActive ? '0.26' : '0.06'} />
          <stop offset="100%" stop-color={secondaryColor} stop-opacity="0" />
        </linearGradient>
      </defs>
      <path d={wavePaths.area} fill="url(#{waveFillId})" />
      <path
        d={wavePaths.line}
        fill="none"
        stroke="url(#{waveStrokeId})"
        stroke-width={compact ? '1.8' : '2.2'}
        stroke-linecap="round"
        stroke-linejoin="round"
        stroke-opacity={isActive ? '0.96' : '0.32'}
        vector-effect="non-scaling-stroke"
      />
    </svg>
  {/if}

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
  .layer {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    width: 100%;
    height: 100%;
    display: block;
    pointer-events: none;
  }
  .glow-layer {
    z-index: 1;
  }
  .bars-layer {
    z-index: 2;
  }
  .wave-layer {
    z-index: 3;
  }
  .idle {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    display: grid;
    place-items: center;
    font-size: 2.3vmin;
    color: var(--mute);
    pointer-events: none;
    z-index: 4;
  }
</style>
