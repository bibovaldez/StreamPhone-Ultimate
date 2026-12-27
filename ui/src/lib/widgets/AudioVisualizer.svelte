<script lang="ts">
  import { Loader2, MicVocal, Music, Pause, Play, SkipBack, SkipForward } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import SpectrumCanvas, { type VisualizerMode } from '../SpectrumCanvas.svelte';
  import type { AudioSpectrum, MediaLyrics, MediaNow, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('audio.spectrum'));
  $effect(() => conn.subscribe('media.now'));

  const spec = $derived(conn.data['audio.spectrum'] as AudioSpectrum | undefined);
  const media = $derived(conn.data['media.now'] as MediaNow | null | undefined);

  const PALETTES: Record<string, { c1: string; c2: string }> = {
    sunset: { c1: '#f97316', c2: '#ec4899' },
    cover: { c1: '#38bdf8', c2: '#ec4899' },
    theme: { c1: 'var(--accent)', c2: '#a855f7' },
    neon: { c1: '#00e5ff', c2: '#ec4899' },
    emerald: { c1: '#34d399', c2: '#06b6d4' },
    gold: { c1: '#fbbf24', c2: '#ef4444' },
  };

  const VALID_MODES: VisualizerMode[] = [
    'neon-ring',
    'orb',
    'both',
    'mirror',
    'bars',
    'wave',
    'aurora',
    'particles',
    'glow',
  ];

  // All visualizer style & behavior options come strictly from widget settings (Editor / TouchEditor).
  const mode = $derived.by<VisualizerMode>(() => {
    const raw = def.config?.mode as VisualizerMode | undefined;
    if (raw && VALID_MODES.includes(raw)) return raw === 'glow' ? 'orb' : raw;
    return 'neon-ring';
  });
  const sensitivity = $derived.by(() => {
    const n = Number(def.config?.sensitivity);
    return Number.isFinite(n) && n > 0 ? Math.min(3, Math.max(0.5, n)) : 1.35;
  });
  const paletteId = $derived((def.config?.palette as string) || 'sunset');
  const showCoverBg = $derived(def.config?.coverBackground !== false);
  const showMiniMonitor = $derived(def.config?.miniMonitor !== false);

  // Lyrics can be enabled by default in widget settings OR toggled quickly from the bottom dock.
  let lyricsOverride = $state<boolean | null>(null);
  const showLyrics = $derived(lyricsOverride ?? def.config?.showLyrics === true);

  $effect(() => {
    if (!showLyrics) return;
    return conn.subscribe('media.lyrics');
  });
  const lyrics = $derived(conn.data['media.lyrics'] as MediaLyrics | undefined);

  // Smoothly interpolate playback position between 1-second SMTC updates so karaoke lines stay locked.
  let anchorPosMs = $state(0);
  let anchorAt = $state(Date.now());
  let livePosMs = $state(0);

  $effect(() => {
    anchorPosMs = media?.positionMs ?? 0;
    anchorAt = Date.now();
    livePosMs = anchorPosMs;
  });

  $effect(() => {
    if (!showLyrics || !media?.playing) return;
    const timer = setInterval(() => {
      livePosMs = anchorPosMs + (Date.now() - anchorAt);
    }, 180);
    return () => clearInterval(timer);
  });

  const activeLyricIdx = $derived.by(() => {
    if (!lyrics?.synced || lyrics.lines.length === 0) return -1;
    let idx = -1;
    for (let i = 0; i < lyrics.lines.length; i++) {
      if (lyrics.lines[i].timeMs <= livePosMs + 250) idx = i;
      else break;
    }
    return idx;
  });

  const visibleLyricLines = $derived.by(() => {
    if (!lyrics?.synced || lyrics.lines.length === 0) return [];
    const cur = Math.max(0, activeLyricIdx);
    const start = Math.max(0, cur - 1);
    const end = Math.min(lyrics.lines.length, cur + 3);
    return lyrics.lines.slice(start, end).map((line, offset) => ({
      ...line,
      state: start + offset === activeLyricIdx ? 'active' : start + offset < activeLyricIdx ? 'past' : 'next',
    }));
  });

  const coverUrl = $derived(media?.art ? `/art/${media.art}` : null);
  const hasCoverBg = $derived(showCoverBg && !!coverUrl);
  const activePalette = $derived(PALETTES[paletteId] ?? PALETTES.sunset);
  const barColor = $derived(
    paletteId === 'theme' ? ((def.config?.color as string) || activePalette.c1) : activePalette.c1,
  );
  const secondaryColor = $derived(
    paletteId === 'theme' ? ((def.config?.secondaryColor as string) || activePalette.c2) : activePalette.c2,
  );
  const peakNorm = $derived(spec?.active ? Math.min(1, (spec.peak ?? 0) * sensitivity) : 0);
  const progress = $derived(
    media && media.durationMs > 0 ? Math.min(100, (livePosMs / media.durationMs) * 100) : 0,
  );

  let busyTransport = $state<string | null>(null);

  function clock(ms: number) {
    const s = Math.max(0, Math.floor(ms / 1000));
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
  }

  async function transport(cmd: 'media.prev' | 'media.play_pause' | 'media.next') {
    if (busyTransport) return;
    buzz();
    busyTransport = cmd;
    const minWait = new Promise((r) => setTimeout(r, 200));
    await Promise.all([conn.action({ do: cmd }), minWait]);
    busyTransport = null;
  }

  function onSeek(e: MouseEvent) {
    if (!media || media.durationMs <= 0) return;
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const ratio = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width));
    buzz();
    conn.action({ do: 'media.seek', position_ms: Math.round(ratio * media.durationMs) });
  }

  function toggleLyrics() {
    buzz();
    lyricsOverride = !showLyrics;
  }
</script>

<div class="card vis" class:has-cover={hasCoverBg}>
  {#if hasCoverBg && coverUrl}
    <img class="cover-backdrop" src={coverUrl} alt="" aria-hidden="true" />
    <div class="cover-scrim" aria-hidden="true"></div>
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
      hasCoverCenter={(mode === 'orb' || mode === 'neon-ring') && !!coverUrl && !showLyrics}
      showIdle={!media}
    />

    {#if (mode === 'orb' || mode === 'neon-ring') && coverUrl && !showLyrics}
      <div
        class="orb-cover"
        class:spinning={media?.playing}
        class:ring={mode === 'neon-ring'}
        style="transform:translate(-50%,-50%) scale({(1 + peakNorm * 0.08).toFixed(3)})"
      >
        <img src={coverUrl} alt="" />
      </div>
    {/if}

    {#if showLyrics && media}
      <div class="lyrics-layer" class:with-dock={showMiniMonitor}>
        {#if lyrics?.synced && visibleLyricLines.length > 0}
          <div class="lrc-synced">
            {#each visibleLyricLines as line (line.timeMs + line.text)}
              <div class="lrc-line {line.state}">{line.text || '♪'}</div>
            {/each}
          </div>
        {:else if lyrics?.available && lyrics.plain}
          <div class="lrc-plain">{lyrics.plain}</div>
        {:else if lyrics && !lyrics.available}
          <div class="lrc-empty">No synced lyrics found for “{media.title}”</div>
        {:else}
          <div class="lrc-empty">Searching lyrics for “{media.title}”…</div>
        {/if}
      </div>
    {/if}

    {#if showMiniMonitor && media}
      <div class="dock">
        {#if media.durationMs > 0}
          <!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
          <div class="dock-seek" onclick={onSeek} title="Tap to seek">
            <div class="dock-bar"><i style="width:{progress}%"></i></div>
          </div>
        {/if}
        <div class="dock-row">
          <div class="mm-art" class:playing={media.playing}>
            {#if coverUrl}
              <img src={coverUrl} alt="" />
            {:else}
              <Music size="3vmin" />
            {/if}
          </div>
          <div class="mm-meta">
            <div class="mm-title">{media.title || 'Now Playing'}</div>
            <div class="mm-sub">
              <span class="mm-artist">{media.artist || media.appName || media.app}</span>
              {#if media.durationMs > 0}
                <span class="mm-time">{clock(livePosMs)} / {clock(media.durationMs)}</span>
              {/if}
            </div>
          </div>
          <div class="mm-ctrl">
            <button
              class="mm-btn lyrics-btn"
              class:on={showLyrics}
              aria-label="Toggle Lyrics"
              title="Sing-along Lyrics"
              onclick={toggleLyrics}
            >
              <MicVocal size="calc(3.2vmin * var(--btn-scale, 1))" />
            </button>
            <button
              class="mm-btn"
              aria-label="Previous"
              disabled={busyTransport !== null}
              onclick={() => transport('media.prev')}
            >
              {#if busyTransport === 'media.prev'}
                <Loader2 size="calc(3.2vmin * var(--btn-scale, 1))" class="spin" />
              {:else}
                <SkipBack size="calc(3.4vmin * var(--btn-scale, 1))" fill="currentColor" />
              {/if}
            </button>
            <button
              class="mm-play"
              aria-label="Play / Pause"
              disabled={busyTransport !== null}
              onclick={() => transport('media.play_pause')}
            >
              {#if busyTransport === 'media.play_pause'}
                <Loader2 size="calc(3.6vmin * var(--btn-scale, 1))" class="spin" />
              {:else if media.playing}
                <Pause size="calc(3.8vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={0} />
              {:else}
                <Play size="calc(3.8vmin * var(--btn-scale, 1))" fill="currentColor" />
              {/if}
            </button>
            <button
              class="mm-btn"
              aria-label="Next"
              disabled={busyTransport !== null}
              onclick={() => transport('media.next')}
            >
              {#if busyTransport === 'media.next'}
                <Loader2 size="calc(3.2vmin * var(--btn-scale, 1))" class="spin" />
              {:else}
                <SkipForward size="calc(3.4vmin * var(--btn-scale, 1))" fill="currentColor" />
              {/if}
            </button>
          </div>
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
    padding: 0;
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
    filter: blur(5.5vmin) saturate(1.65) brightness(0.55);
    transform: scale(1.12);
    pointer-events: none;
    z-index: 0;
  }
  .cover-scrim {
    position: absolute;
    inset: 0;
    background: radial-gradient(circle at 50% 44%, rgba(8, 10, 18, 0.25), rgba(4, 6, 12, 0.82));
    pointer-events: none;
    z-index: 0;
  }
  .stage {
    position: relative;
    z-index: 1;
    flex: 1 1 0;
    min-height: 0;
    overflow: hidden;
  }
  .orb-cover {
    position: absolute;
    top: 46%;
    left: 50%;
    width: min(34%, 15vmin);
    aspect-ratio: 1;
    border-radius: 50%;
    overflow: hidden;
    border: 2px solid rgba(255, 255, 255, 0.32);
    box-shadow: 0 0 3vmin rgba(0, 0, 0, 0.7);
    pointer-events: none;
    z-index: 2;
    transition: transform 0.1s ease-out;
  }
  .orb-cover.ring {
    width: min(26%, 12.5vmin);
    border-color: rgba(255, 255, 255, 0.2);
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

  /* Sing-Along Lyrics Overlay */
  .lyrics-layer {
    position: absolute;
    inset: 2vmin 3.5vmin 2vmin;
    z-index: 3;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    text-align: center;
    background: radial-gradient(circle at 50% 50%, rgba(6, 8, 16, 0.62), rgba(6, 8, 16, 0.32));
    border-radius: 2vmin;
    padding: 2vmin 3vmin;
    overflow: hidden;
  }
  .lyrics-layer.with-dock {
    bottom: 13.5vmin;
  }
  .lrc-synced {
    display: flex;
    flex-direction: column;
    gap: 1.5vmin;
    max-width: 100%;
  }
  .lrc-line {
    font-size: calc(3.2vmin * var(--font-scale, 1));
    font-weight: 600;
    line-height: 1.24;
    transition: opacity 0.28s ease, transform 0.28s ease, color 0.28s ease;
    text-shadow: 0 0.3vmin 1.2vmin rgba(0, 0, 0, 0.75);
  }
  .lrc-line.past {
    opacity: 0.38;
    font-size: calc(2.5vmin * var(--font-scale, 1));
    color: var(--dim);
  }
  .lrc-line.active {
    opacity: 1;
    font-size: calc(4.2vmin * var(--font-scale, 1));
    font-weight: 800;
    color: #ffffff;
    transform: scale(1.03);
    text-shadow: 0 0 2.4vmin color-mix(in srgb, var(--accent) 65%, transparent), 0 0.3vmin 1.2vmin rgba(0, 0, 0, 0.85);
  }
  .lrc-line.next {
    opacity: 0.56;
    font-size: calc(2.8vmin * var(--font-scale, 1));
    color: rgba(255, 255, 255, 0.8);
  }
  .lrc-plain {
    width: 100%;
    height: 100%;
    overflow-y: auto;
    white-space: pre-wrap;
    font-size: calc(2.6vmin * var(--font-scale, 1));
    line-height: 1.55;
    color: rgba(255, 255, 255, 0.9);
    scrollbar-width: none;
  }
  .lrc-plain::-webkit-scrollbar {
    display: none;
  }
  .lrc-empty {
    font-size: calc(2.4vmin * var(--font-scale, 1));
    color: var(--dim);
  }

  /* Upgraded Bottom Playback Dock */
  .dock {
    position: absolute;
    left: 1.6vmin;
    right: 1.6vmin;
    bottom: 1.6vmin;
    z-index: 4;
    display: flex;
    flex-direction: column;
    border-radius: 2.2vmin;
    background: linear-gradient(180deg, rgba(20, 25, 38, 0.86), rgba(10, 13, 22, 0.92));
    -webkit-backdrop-filter: blur(14px);
    backdrop-filter: blur(14px);
    border: 1px solid rgba(255, 255, 255, 0.16);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.12), 0 1vmin 2.8vmin rgba(0, 0, 0, 0.55);
    overflow: hidden;
  }
  .dock-seek {
    padding: 0.6vmin 1.6vmin 0.2vmin;
    cursor: pointer;
  }
  .dock-bar {
    height: 0.65vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.16);
    overflow: hidden;
  }
  .dock-bar i {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: linear-gradient(90deg, var(--accent), #a855f7);
    transition: width 0.25s linear;
  }
  .dock-row {
    display: flex;
    align-items: center;
    gap: 1.4vmin;
    padding: 1vmin 1.5vmin 1.2vmin;
  }
  .mm-art {
    width: 7.4vmin;
    height: 7.4vmin;
    flex: none;
    border-radius: 1.4vmin;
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
  }
  .mm-meta {
    flex: 1;
    min-width: 0;
  }
  .mm-title {
    font-size: calc(2.7vmin * var(--font-scale, 1));
    font-weight: 700;
    color: #fff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .mm-sub {
    display: flex;
    align-items: center;
    gap: 1vmin;
    margin-top: 0.25vmin;
    font-size: calc(2.05vmin * var(--font-scale, 1));
    color: var(--dim);
  }
  .mm-artist {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .mm-time {
    flex: none;
    font-size: calc(1.85vmin * var(--font-scale, 1));
    color: var(--mute);
    font-variant-numeric: tabular-nums;
  }
  .mm-ctrl {
    display: flex;
    align-items: center;
    gap: 1vmin;
    flex: none;
  }
  .mm-btn {
    width: calc(6.4vmin * var(--btn-scale, 1));
    height: calc(6.4vmin * var(--btn-scale, 1));
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.09);
    color: #fff;
    display: grid;
    place-items: center;
    transition: transform 0.16s, background 0.16s;
  }
  .mm-btn:active {
    transform: scale(0.88);
    background: rgba(255, 255, 255, 0.2);
  }
  .lyrics-btn.on {
    background: var(--accent);
    color: #000;
  }
  .mm-play {
    width: calc(7.8vmin * var(--btn-scale, 1));
    height: calc(7.8vmin * var(--btn-scale, 1));
    border-radius: 50%;
    background: #ffffff;
    color: #090b10;
    display: grid;
    place-items: center;
    box-shadow: 0 0.4vmin 1.6vmin rgba(0, 0, 0, 0.45);
    transition: transform 0.18s var(--spring);
  }
  .mm-play:active {
    transform: scale(0.9);
  }
  :global(.spin) {
    animation: vinyl-spin 0.9s linear infinite;
  }
  @keyframes vinyl-spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
</style>
