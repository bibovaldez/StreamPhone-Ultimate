<script lang="ts">
  import { AudioLines, SlidersHorizontal } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import SpectrumCanvas from '../SpectrumCanvas.svelte';
  import type { AudioSpectrum, WidgetDef } from '../types';

  type VisMode = 'both' | 'bars' | 'wave' | 'glow';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('audio.spectrum'));

  const spec = $derived(conn.data['audio.spectrum'] as AudioSpectrum | undefined);

  let mode = $state<VisMode>('both');
  let sensitivity = $state(1.2);
  let showControls = $state(false);

  $effect(() => {
    const cfgMode = def.config?.mode;
    if (cfgMode === 'bars' || cfgMode === 'wave' || cfgMode === 'both' || cfgMode === 'glow') {
      mode = cfgMode;
    }
    const cfgSens = Number(def.config?.sensitivity);
    if (Number.isFinite(cfgSens) && cfgSens > 0) sensitivity = cfgSens;
  });

  const barColor = $derived((def.config?.color as string) || 'var(--accent)');
  const secondaryColor = $derived((def.config?.secondaryColor as string) || '#a855f7');

  const MODES: VisMode[] = ['both', 'bars', 'wave', 'glow'];

  function cycleMode() {
    buzz();
    const idx = MODES.indexOf(mode);
    mode = MODES[(idx + 1) % MODES.length];
  }
</script>

<div class="card vis">
  <div class="head">
    <span class="label"><AudioLines size="2.4vmin" /> <span>Audio Visualizer</span></span>
    <div class="actions">
      <button class="chip" onclick={cycleMode}>{mode.toUpperCase()}</button>
      <button
        class="chip icon"
        aria-label="Sensitivity"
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
    <div class="ctrl">
      <span>Gain {sensitivity.toFixed(1)}×</span>
      <input type="range" min="0.5" max="3" step="0.1" bind:value={sensitivity} />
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
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1vmin;
  }
  .label {
    display: inline-flex;
    align-items: center;
    min-width: 0;
  }
  .label span {
    margin-left: 0.8vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .actions {
    display: flex;
    align-items: center;
    flex: none;
  }
  .chip {
    padding: 0.4vmin 1.1vmin;
    border-radius: 99px;
    background: var(--card-hi);
    color: var(--dim);
    font-size: 1.9vmin;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    margin-left: 0.6vmin;
  }
  .ctrl {
    display: flex;
    align-items: center;
    font-size: 2.1vmin;
    color: var(--dim);
    margin-bottom: 0.8vmin;
  }
  .ctrl span {
    margin-right: 1.2vmin;
    white-space: nowrap;
  }
  .ctrl input {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
  }
  .stage {
    position: relative;
    flex: 1 1 0;
    min-height: 0;
    border-radius: 1.8vmin;
    background: rgba(0, 0, 0, 0.25);
    padding: 1vmin 0.9vmin 0.8vmin;
    overflow: hidden;
  }
</style>
