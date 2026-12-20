<script lang="ts">
  import { AudioLines, SlidersHorizontal } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import type { AudioSpectrum, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('audio.spectrum'));

  const spec = $derived(conn.data['audio.spectrum'] as AudioSpectrum | undefined);

  let mode = $state<'both' | 'bars' | 'wave'>('both');
  let sensitivity = $state(1.2);
  let showControls = $state(false);

  $effect(() => {
    const cfgMode = def.config?.mode;
    if (cfgMode === 'bars' || cfgMode === 'wave' || cfgMode === 'both') mode = cfgMode;
    const cfgSens = Number(def.config?.sensitivity);
    if (Number.isFinite(cfgSens) && cfgSens > 0) sensitivity = cfgSens;
  });

  const bars = $derived.by(() => {
    const raw = spec?.bars ?? Array(24).fill(0);
    return raw.map((v) => Math.min(1, Math.max(0.03, v * sensitivity)));
  });

  const wavePath = $derived.by(() => {
    const pts = spec?.wave ?? Array(32).fill(0);
    if (pts.length === 0) return 'M 0 50 L 100 50';
    return pts
      .map((v, i) => {
        const x = (i / Math.max(1, pts.length - 1)) * 100;
        const y = 50 - Math.max(-1, Math.min(1, v * sensitivity)) * 42;
        return `${i === 0 ? 'M' : 'L'} ${x.toFixed(1)} ${y.toFixed(1)}`;
      })
      .join(' ');
  });

  const barColor = $derived((def.config?.color as string) || 'var(--accent)');
  const secondaryColor = $derived((def.config?.secondaryColor as string) || '#a855f7');

  function cycleMode() {
    buzz();
    mode = mode === 'both' ? 'bars' : mode === 'bars' ? 'wave' : 'both';
  }
</script>

<div class="card vis">
  <div class="head">
    <span class="label"><AudioLines size="2.4vmin" /> Audio Visualizer</span>
    <div class="actions">
      <button class="chip" onclick={cycleMode}>{mode.toUpperCase()}</button>
      <button class="chip icon" aria-label="Sensitivity" onclick={() => { buzz(); showControls = !showControls; }}>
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
    {#if mode === 'both' || mode === 'bars'}
      <div class="bars" aria-hidden="true">
        {#each bars as v, i (i)}
          <div class="bar-slot">
            <i
              class="bar"
              style="height:{Math.round(v * 100)}%;background:linear-gradient(180deg, {secondaryColor}, {barColor});opacity:{spec?.active ? 0.95 : 0.25}"
            ></i>
          </div>
        {/each}
      </div>
    {/if}

    {#if mode === 'both' || mode === 'wave'}
      <svg class="wave" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
        <path d={wavePath} fill="none" stroke={barColor} stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" vector-effect="non-scaling-stroke" />
      </svg>
    {/if}

    {#if !spec}
      <div class="idle">Listening to Windows audio…</div>
    {:else if !spec.active}
      <div class="idle">Silent</div>
    {/if}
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
    gap: 1vmin;
    margin-bottom: 1vmin;
  }
  .label {
    display: inline-flex;
    align-items: center;
    gap: 0.8vmin;
  }
  .actions {
    display: flex;
    gap: 0.6vmin;
  }
  .chip {
    padding: 0.4vmin 1vmin;
    border-radius: 99px;
    background: var(--card-hi);
    color: var(--dim);
    font-size: 1.9vmin;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
  }
  .ctrl {
    display: flex;
    align-items: center;
    gap: 1.2vmin;
    font-size: 2.1vmin;
    color: var(--dim);
    margin-bottom: 0.8vmin;
  }
  .ctrl input {
    flex: 1;
    accent-color: var(--accent);
  }
  .stage {
    position: relative;
    flex: 1 1 0;
    min-height: 0;
    display: flex;
    align-items: flex-end;
    border-radius: 1.8vmin;
    background: rgba(0, 0, 0, 0.25);
    padding: 1.2vmin 1vmin 0.8vmin;
    overflow: hidden;
  }
  .bars {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: flex-end;
    gap: 0.5vmin;
    z-index: 1;
  }
  .bar-slot {
    flex: 1;
    height: 100%;
    display: flex;
    align-items: flex-end;
  }
  .bar {
    display: block;
    width: 100%;
    border-radius: 0.9vmin 0.9vmin 0.3vmin 0.3vmin;
    transition: height 60ms linear;
    box-shadow: 0 0 1.2vmin rgba(0, 229, 255, 0.3);
  }
  .wave {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    z-index: 2;
    pointer-events: none;
    filter: drop-shadow(0 0 0.8vmin var(--accent));
  }
  .idle {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 2.4vmin;
    color: var(--mute);
    pointer-events: none;
    z-index: 3;
  }
</style>
