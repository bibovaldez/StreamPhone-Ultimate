<script lang="ts">
  import { AudioLines, SlidersHorizontal } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import SpectrumCanvas, { type VisualizerMode } from '../SpectrumCanvas.svelte';
  import type { AudioSpectrum, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('audio.spectrum'));

  const spec = $derived(conn.data['audio.spectrum'] as AudioSpectrum | undefined);

  const PALETTES: { id: string; label: string; c1: string; c2: string }[] = [
    { id: 'theme', label: 'Theme', c1: 'var(--accent)', c2: '#a855f7' },
    { id: 'neon', label: 'Neon', c1: '#00e5ff', c2: '#ec4899' },
    { id: 'sunset', label: 'Sunset', c1: '#f97316', c2: '#f43f5e' },
    { id: 'emerald', label: 'Mint', c1: '#34d399', c2: '#06b6d4' },
    { id: 'gold', label: 'Gold', c1: '#fbbf24', c2: '#ef4444' },
  ];

  const MODES: { id: VisualizerMode; label: string }[] = [
    { id: 'both', label: 'Studio' },
    { id: 'bars', label: 'Bars' },
    { id: 'mirror', label: 'Mirror' },
    { id: 'wave', label: 'Wave' },
    { id: 'orb', label: 'Orb' },
  ];

  let mode = $state<VisualizerMode>('both');
  let sensitivity = $state(1.25);
  let paletteId = $state('theme');
  let showControls = $state(false);

  $effect(() => {
    const cfgMode = def.config?.mode;
    if (cfgMode === 'bars' || cfgMode === 'wave' || cfgMode === 'both' || cfgMode === 'glow' || cfgMode === 'mirror' || cfgMode === 'orb') {
      mode = cfgMode === 'glow' ? 'orb' : cfgMode;
    }
    const cfgSens = Number(def.config?.sensitivity);
    if (Number.isFinite(cfgSens) && cfgSens > 0) sensitivity = cfgSens;
  });

  const activePalette = $derived(PALETTES.find((p) => p.id === paletteId) ?? PALETTES[0]);
  const barColor = $derived(
    paletteId === 'theme' ? ((def.config?.color as string) || activePalette.c1) : activePalette.c1,
  );
  const secondaryColor = $derived(
    paletteId === 'theme' ? ((def.config?.secondaryColor as string) || activePalette.c2) : activePalette.c2,
  );
  const peakPct = $derived(spec?.active ? Math.min(100, Math.round((spec.peak ?? 0) * sensitivity * 100)) : 0);
</script>

<div class="card vis">
  <div class="head">
    <span class="label">
      <AudioLines size="2.4vmin" />
      <span>Audio Visualizer</span>
      {#if spec?.active}
        <span class="live-pill"><i class="dot"></i>{peakPct}%</span>
      {/if}
    </span>
    <div class="actions">
      <div class="mode-seg" role="group" aria-label="Visualizer mode">
        {#each MODES as m (m.id)}
          <button
            class:on={mode === m.id}
            onclick={() => {
              buzz();
              mode = m.id;
            }}
          >
            {m.label}
          </button>
        {/each}
      </div>
      <button
        class="chip icon"
        class:on={showControls}
        aria-label="Visualizer settings"
        onclick={() => {
          buzz();
          showControls = !showControls;
        }}
      >
        <SlidersHorizontal size="2.2vmin" />
      </button>
    </div>
  </div>

  {#if showControls}
    <div class="ctrl-panel">
      <div class="ctrl">
        <span>Gain {sensitivity.toFixed(1)}×</span>
        <input type="range" min="0.5" max="3" step="0.1" bind:value={sensitivity} />
      </div>
      <div class="palettes">
        {#each PALETTES as p (p.id)}
          <button
            class="pal-btn"
            class:on={paletteId === p.id}
            onclick={() => {
              buzz();
              paletteId = p.id;
            }}
          >
            <i class="sw" style="background:linear-gradient(135deg,{p.c1},{p.c2})"></i>
            {p.label}
          </button>
        {/each}
      </div>
    </div>
  {/if}

  <div class="stage">
    <SpectrumCanvas {spec} {mode} {sensitivity} primaryColor={barColor} {secondaryColor} />
  </div>
</div>

<style>
  .vis {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding: 2vmin 2.4vmin;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1vmin;
    margin-bottom: 1.1vmin;
    flex-wrap: wrap;
  }
  .label {
    display: inline-flex;
    align-items: center;
    min-width: 0;
  }
  .label > span {
    margin-left: 0.7vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .live-pill {
    display: inline-flex;
    align-items: center;
    gap: 0.45vmin;
    margin-left: 0.9vmin;
    padding: 0.2vmin 0.85vmin;
    border-radius: 99px;
    background: color-mix(in srgb, var(--ok) 18%, transparent);
    color: var(--ok);
    font-size: calc(1.75vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: 0;
    text-transform: none;
    font-variant-numeric: tabular-nums;
  }
  .live-pill .dot {
    width: 0.9vmin;
    height: 0.9vmin;
    border-radius: 50%;
    background: var(--ok);
    box-shadow: 0 0 0.7vmin var(--ok);
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 0.7vmin;
    flex: none;
  }
  .mode-seg {
    display: inline-flex;
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 99px;
    padding: 0.25vmin;
  }
  .mode-seg button {
    padding: 0.4vmin 1.05vmin;
    border-radius: 99px;
    font-size: calc(1.8vmin * var(--font-scale, 1));
    font-weight: 700;
    color: var(--dim);
    transition: background 0.16s, color 0.16s;
  }
  .mode-seg button.on {
    background: var(--accent);
    color: #000;
  }
  .chip {
    padding: 0.55vmin 1vmin;
    border-radius: 99px;
    background: var(--card-hi);
    border: 1px solid var(--line);
    color: var(--dim);
    display: inline-flex;
    align-items: center;
  }
  .chip.on {
    background: var(--accent);
    color: #000;
    border-color: transparent;
  }
  .ctrl-panel {
    display: flex;
    flex-direction: column;
    gap: 0.8vmin;
    margin-bottom: 1vmin;
    padding: 1vmin 1.2vmin;
    border-radius: 1.6vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
  }
  .ctrl {
    display: flex;
    align-items: center;
    font-size: calc(2vmin * var(--font-scale, 1));
    color: var(--dim);
  }
  .ctrl span {
    margin-right: 1.2vmin;
    white-space: nowrap;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .ctrl input {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
  }
  .palettes {
    display: flex;
    gap: 0.6vmin;
    flex-wrap: wrap;
  }
  .pal-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    padding: 0.4vmin 1vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid var(--line);
    color: var(--dim);
    font-size: calc(1.85vmin * var(--font-scale, 1));
    font-weight: 650;
  }
  .pal-btn.on {
    border-color: var(--accent);
    color: var(--text);
  }
  .pal-btn .sw {
    width: 1.6vmin;
    height: 1.6vmin;
    border-radius: 50%;
  }
  .stage {
    position: relative;
    flex: 1 1 0;
    min-height: 0;
    border-radius: 2vmin;
    background: radial-gradient(circle at 50% 100%, rgba(255, 255, 255, 0.04), rgba(0, 0, 0, 0.36));
    border: 1px solid rgba(255, 255, 255, 0.06);
    padding: 0.8vmin;
    overflow: hidden;
  }
</style>
