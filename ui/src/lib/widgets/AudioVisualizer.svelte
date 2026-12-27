<script lang="ts">
  import { AudioLines, Disc3, Loader2, Music, Pause, Play, SkipBack, SkipForward, SlidersHorizontal } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import SpectrumCanvas, { type VisualizerMode } from '../SpectrumCanvas.svelte';
  import type { AudioSpectrum, MediaNow, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('audio.spectrum'));
  $effect(() => conn.subscribe('media.now'));

  const spec = $derived(conn.data['audio.spectrum'] as AudioSpectrum | undefined);
  const media = $derived(conn.data['media.now'] as MediaNow | null | undefined);

  const PALETTES: { id: string; label: string; c1: string; c2: string }[] = [
    { id: 'cover', label: 'Album', c1: '#38bdf8', c2: '#ec4899' },
    { id: 'theme', label: 'Theme', c1: 'var(--accent)', c2: '#a855f7' },
    { id: 'neon', label: 'Neon', c1: '#00e5ff', c2: '#ec4899' },
    { id: 'sunset', label: 'Sunset', c1: '#f97316', c2: '#f43f5e' },
    { id: 'emerald', label: 'Mint', c1: '#34d399', c2: '#06b6d4' },
    { id: 'gold', label: 'Gold', c1: '#fbbf24', c2: '#ef4444' },
  ];

  const MODES: { id: VisualizerMode; label: string }[] = [
    { id: 'both', label: 'Studio' },
    { id: 'mirror', label: 'Mirror' },
    { id: 'bars', label: 'Bars' },
    { id: 'wave', label: 'Wave' },
    { id: 'orb', label: 'Orb' },
  ];

  let mode = $state<VisualizerMode>('mirror');
  let sensitivity = $state(1.25);
  let paletteId = $state('cover');
  let showControls = $state(false);
  let showMiniMonitor = $state(true);
  let showCoverBg = $state(true);
  let busyTransport = $state<string | null>(null);

  function saveVisPrefs() {
    try {
      localStorage.setItem(
        `streamphone.vis.${def.id}`,
        JSON.stringify({ mode, sensitivity, paletteId, showMiniMonitor, showCoverBg }),
      );
    } catch {
      /* ignore */
    }
  }

  $effect(() => {
    let loaded = false;
    try {
      const raw = localStorage.getItem(`streamphone.vis.${def.id}`);
      if (raw) {
        const p = JSON.parse(raw);
        if (p.mode) mode = p.mode;
        if (typeof p.sensitivity === 'number' && p.sensitivity > 0) sensitivity = p.sensitivity;
        if (typeof p.paletteId === 'string') paletteId = p.paletteId;
        if (typeof p.showMiniMonitor === 'boolean') showMiniMonitor = p.showMiniMonitor;
        if (typeof p.showCoverBg === 'boolean') showCoverBg = p.showCoverBg;
        loaded = true;
      }
    } catch {
      /* ignore */
    }
    if (loaded) return;
    const cfgMode = def.config?.mode;
    if (cfgMode === 'bars' || cfgMode === 'wave' || cfgMode === 'both' || cfgMode === 'glow' || cfgMode === 'mirror' || cfgMode === 'orb') {
      mode = cfgMode === 'glow' ? 'orb' : cfgMode;
    }
    const cfgSens = Number(def.config?.sensitivity);
    if (Number.isFinite(cfgSens) && cfgSens > 0) sensitivity = cfgSens;
    if (def.config?.miniMonitor === false) showMiniMonitor = false;
    if (def.config?.coverBackground === false) showCoverBg = false;
  });

  const coverUrl = $derived(media?.art ? `/art/${media.art}` : null);
  const hasCoverBg = $derived(showCoverBg && !!coverUrl);
  const activePalette = $derived(PALETTES.find((p) => p.id === paletteId) ?? PALETTES[0]);
  const barColor = $derived(
    paletteId === 'theme' ? ((def.config?.color as string) || activePalette.c1) : activePalette.c1,
  );
  const secondaryColor = $derived(
    paletteId === 'theme' ? ((def.config?.secondaryColor as string) || activePalette.c2) : activePalette.c2,
  );
  const peakNorm = $derived(spec?.active ? Math.min(1, (spec.peak ?? 0) * sensitivity) : 0);
  const peakPct = $derived(Math.round(peakNorm * 100));
  const progress = $derived(
    media && media.durationMs > 0 ? Math.min(100, (media.positionMs / media.durationMs) * 100) : 0,
  );

  async function transport(cmd: 'media.prev' | 'media.play_pause' | 'media.next') {
    if (busyTransport) return;
    buzz();
    busyTransport = cmd;
    const minWait = new Promise((r) => setTimeout(r, 220));
    await Promise.all([conn.action({ do: cmd }), minWait]);
    busyTransport = null;
  }
</script>

<div class="card vis" class:has-cover={hasCoverBg}>
  {#if hasCoverBg && coverUrl}
    <img class="cover-backdrop" src={coverUrl} alt="" aria-hidden="true" />
    <div class="cover-scrim" aria-hidden="true"></div>
  {/if}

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
              saveVisPrefs();
            }}
          >
            {m.label}
          </button>
        {/each}
      </div>
      <button
        class="chip icon"
        class:on={showMiniMonitor}
        aria-label="Toggle Mini Monitor"
        title="Toggle Now Playing Mini Monitor"
        onclick={() => {
          buzz();
          showMiniMonitor = !showMiniMonitor;
          saveVisPrefs();
        }}
      >
        <Disc3 size="2.2vmin" />
      </button>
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
        <input type="range" min="0.5" max="3" step="0.1" bind:value={sensitivity} onchange={saveVisPrefs} />
        <button
          class="bg-toggle"
          class:on={showCoverBg}
          onclick={() => {
            buzz();
            showCoverBg = !showCoverBg;
            saveVisPrefs();
          }}
        >
          Cover BG
        </button>
      </div>
      <div class="palettes">
        {#each PALETTES as p (p.id)}
          <button
            class="pal-btn"
            class:on={paletteId === p.id}
            onclick={() => {
              buzz();
              paletteId = p.id;
              saveVisPrefs();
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
    <SpectrumCanvas
      {spec}
      {mode}
      {sensitivity}
      primaryColor={barColor}
      {secondaryColor}
      coverArtUrl={coverUrl}
      autoColor={paletteId === 'cover'}
      hasCoverCenter={mode === 'orb' && !!coverUrl}
      showIdle={!media}
    />

    {#if mode === 'orb' && coverUrl}
      <div
        class="orb-cover"
        class:spinning={media?.playing}
        style="transform:translate(-50%,-50%) scale({(1 + peakNorm * 0.06).toFixed(3)})"
      >
        <img src={coverUrl} alt="" />
      </div>
    {/if}

    {#if showMiniMonitor && media}
      <div class="mini-monitor">
        <div class="mm-art" class:playing={media.playing}>
          {#if coverUrl}
            <img src={coverUrl} alt="" />
          {:else}
            <Music size="2.6vmin" />
          {/if}
        </div>
        <div class="mm-meta">
          <div class="mm-title">{media.title || 'Now Playing'}</div>
          <div class="mm-sub">
            <span class="mm-artist">{media.artist || media.appName || media.app}</span>
            {#if media.appName}
              <span class="mm-app">{media.appName}</span>
            {/if}
          </div>
          {#if media.durationMs > 0}
            <div class="mm-bar"><i style="width:{progress}%"></i></div>
          {/if}
        </div>
        <div class="mm-ctrl">
          <button aria-label="Previous" disabled={busyTransport !== null} onclick={() => transport('media.prev')}>
            {#if busyTransport === 'media.prev'}
              <Loader2 size="2.2vmin" class="spin" />
            {:else}
              <SkipBack size="2.2vmin" fill="currentColor" />
            {/if}
          </button>
          <button class="mm-play" aria-label="Play / Pause" disabled={busyTransport !== null} onclick={() => transport('media.play_pause')}>
            {#if busyTransport === 'media.play_pause'}
              <Loader2 size="2.3vmin" class="spin" />
            {:else if media.playing}
              <Pause size="2.3vmin" fill="currentColor" strokeWidth={0} />
            {:else}
              <Play size="2.3vmin" fill="currentColor" />
            {/if}
          </button>
          <button aria-label="Next" disabled={busyTransport !== null} onclick={() => transport('media.next')}>
            {#if busyTransport === 'media.next'}
              <Loader2 size="2.2vmin" class="spin" />
            {:else}
              <SkipForward size="2.2vmin" fill="currentColor" />
            {/if}
          </button>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .vis {
    position: relative;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding: 2vmin 2.4vmin;
  }
  .vis.has-cover {
    --text: #fff;
    --dim: rgba(255, 255, 255, 0.78);
    --mute: rgba(255, 255, 255, 0.56);
    color: #fff;
  }
  .cover-backdrop {
    position: absolute;
    inset: -12%;
    width: 124%;
    height: 124%;
    object-fit: cover;
    filter: blur(5.5vmin) saturate(1.65) brightness(0.62);
    transform: scale(1.12);
    pointer-events: none;
    z-index: 0;
  }
  .cover-scrim {
    position: absolute;
    inset: 0;
    background: radial-gradient(circle at 50% 45%, rgba(8, 10, 18, 0.34), rgba(6, 8, 14, 0.78));
    pointer-events: none;
    z-index: 0;
  }
  .head,
  .ctrl-panel,
  .stage {
    position: relative;
    z-index: 1;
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
    background: color-mix(in srgb, var(--ok) 22%, rgba(0, 0, 0, 0.25));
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
    gap: 0.65vmin;
    flex: none;
  }
  .mode-seg {
    display: inline-flex;
    background: rgba(12, 16, 26, 0.78);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 99px;
    padding: 0.25vmin;
  }
  .mode-seg button {
    padding: 0.4vmin 1vmin;
    border-radius: 99px;
    font-size: calc(1.75vmin * var(--font-scale, 1));
    font-weight: 700;
    color: var(--dim);
    transition: background 0.16s, color 0.16s;
  }
  .mode-seg button.on {
    background: var(--accent);
    color: #000;
  }
  .chip {
    padding: 0.55vmin 0.95vmin;
    border-radius: 99px;
    background: rgba(12, 16, 26, 0.55);
    border: 1px solid rgba(255, 255, 255, 0.14);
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
    background: rgba(12, 16, 26, 0.66);
    -webkit-backdrop-filter: blur(12px);
    backdrop-filter: blur(12px);
    border: 1px solid rgba(255, 255, 255, 0.12);
  }
  .ctrl {
    display: flex;
    align-items: center;
    gap: 1vmin;
    font-size: calc(2vmin * var(--font-scale, 1));
    color: var(--dim);
  }
  .ctrl span {
    white-space: nowrap;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .ctrl input {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
  }
  .bg-toggle {
    padding: 0.35vmin 1vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.16);
    color: var(--dim);
    font-size: calc(1.75vmin * var(--font-scale, 1));
    font-weight: 700;
    flex: none;
  }
  .bg-toggle.on {
    background: var(--accent);
    color: #000;
    border-color: transparent;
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
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: var(--dim);
    font-size: calc(1.85vmin * var(--font-scale, 1));
    font-weight: 650;
  }
  .pal-btn.on {
    border-color: var(--accent);
    color: #fff;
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
    background: radial-gradient(circle at 50% 100%, rgba(255, 255, 255, 0.05), rgba(0, 0, 0, 0.32));
    border: 1px solid rgba(255, 255, 255, 0.1);
    padding: 0.8vmin;
    overflow: hidden;
  }
  .orb-cover {
    position: absolute;
    top: 50%;
    left: 50%;
    width: min(38%, 16vmin);
    aspect-ratio: 1;
    border-radius: 50%;
    overflow: hidden;
    border: 2px solid rgba(255, 255, 255, 0.35);
    box-shadow: 0 0 2.6vmin rgba(0, 0, 0, 0.65);
    pointer-events: none;
    z-index: 2;
    transition: transform 0.1s ease-out;
  }
  .orb-cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .orb-cover.spinning img {
    animation: vinyl-spin 18s linear infinite;
  }
  .mini-monitor {
    position: absolute;
    left: 1.2vmin;
    right: 1.2vmin;
    bottom: 1.2vmin;
    z-index: 3;
    display: flex;
    align-items: center;
    gap: 1.2vmin;
    padding: 0.9vmin 1.2vmin;
    border-radius: 1.8vmin;
    background: linear-gradient(180deg, rgba(22, 28, 44, 0.88), rgba(10, 14, 24, 0.9));
    border: 1px solid rgba(255, 255, 255, 0.18);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.12), 0 0.8vmin 2.4vmin rgba(0, 0, 0, 0.5);
  }
  .mm-art {
    width: 6.2vmin;
    height: 6.2vmin;
    flex: none;
    border-radius: 1.2vmin;
    overflow: hidden;
    background: rgba(255, 255, 255, 0.08);
    display: grid;
    place-items: center;
    color: var(--dim);
    box-shadow: 0 0.4vmin 1.2vmin rgba(0, 0, 0, 0.45);
  }
  .mm-art.playing {
    box-shadow: 0 0 0 1.5px color-mix(in srgb, var(--accent) 75%, transparent), 0 0.4vmin 1.4vmin rgba(0, 0, 0, 0.5);
  }
  .mm-art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .mm-meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.25vmin;
  }
  .mm-title {
    font-size: calc(2.35vmin * var(--font-scale, 1));
    font-weight: 700;
    color: #fff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .mm-sub {
    display: flex;
    align-items: center;
    gap: 0.7vmin;
    min-width: 0;
  }
  .mm-artist {
    font-size: calc(1.95vmin * var(--font-scale, 1));
    color: rgba(255, 255, 255, 0.74);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .mm-app {
    flex: none;
    font-size: calc(1.55vmin * var(--font-scale, 1));
    font-weight: 700;
    padding: 0.1vmin 0.65vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.14);
    color: rgba(255, 255, 255, 0.85);
  }
  .mm-bar {
    height: 0.45vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.2);
    overflow: hidden;
    margin-top: 0.35vmin;
  }
  .mm-bar i {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: var(--accent);
    transition: width 0.4s linear;
  }
  .mm-ctrl {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    flex: none;
  }
  .mm-ctrl button {
    width: 4.6vmin;
    height: 4.6vmin;
    border-radius: 50%;
    display: grid;
    place-items: center;
    color: #fff;
    background: rgba(255, 255, 255, 0.1);
    transition: transform 0.16s, background 0.16s;
  }
  .mm-ctrl button:active {
    transform: scale(0.9);
  }
  .mm-ctrl .mm-play {
    background: #fff;
    color: #0b0e14;
  }
  .mm-ctrl :global(.spin) {
    animation: spin 0.75s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes vinyl-spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
