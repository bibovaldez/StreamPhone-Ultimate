<script lang="ts">
  import { t } from '../strings';
  import { Mic, MicOff, Music, Pause, Play, SkipBack, SkipForward, Volume1, Volume2, VolumeX } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import SpectrumCanvas from '../SpectrumCanvas.svelte';
  import type { AudioSpectrum, MediaNow, Volume, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  const visEnabled = $derived(def.config?.showVisualizer !== false && def.config?.visualizer !== false);
  const visMode = $derived<'bars' | 'wave' | 'glow' | 'both'>(
    def.config?.visualizerMode === 'wave' ||
      def.config?.visualizerMode === 'glow' ||
      def.config?.visualizerMode === 'both'
      ? def.config.visualizerMode
      : 'bars',
  );
  const isPhonebox = $derived(def.config?.variant === 'phonebox');
  const isNook = $derived(def.config?.variant === 'nookdeck');

  $effect(() => conn.subscribe('media.now'));
  $effect(() => conn.subscribe('audio.volume'));
  $effect(() => {
    if (!visEnabled) return;
    return conn.subscribe('audio.spectrum');
  });

  const media = $derived(conn.data['media.now'] as MediaNow | null | undefined);
  const volume = $derived(conn.data['audio.volume'] as Volume | null | undefined);
  const spec = $derived(conn.data['audio.spectrum'] as AudioSpectrum | undefined);

  // The cover, blurred, colours the whole card (off with "artBackground": false).
  const glow = $derived(!isNook && def.config?.artBackground !== false && !!media?.art);
  const specEnergy = $derived(visEnabled && spec?.active ? Math.min(1, (spec.peak ?? 0) * 1.45) : 0);

  const progress = $derived(
    media && media.durationMs > 0 ? Math.min(100, (media.positionMs / media.durationMs) * 100) : 0,
  );

  const appColor = $derived.by(() => {
    const key = (media?.appName || media?.app || '').toLowerCase();
    if (key.includes('spotify')) return '#e879f9';
    if (key.includes('youtube')) return '#f87171';
    if (key.includes('tidal') || key.includes('apple')) return '#38bdf8';
    return 'var(--accent)';
  });

  function clock(ms: number) {
    const s = Math.max(0, Math.floor(ms / 1000));
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
  }

  function remainingClock(posMs: number, durMs: number) {
    if (durMs <= 0) return '';
    return `-${clock(Math.max(0, durMs - posMs))}`;
  }

  function tap(name: 'media.prev' | 'media.play_pause' | 'media.next' | 'audio.mute_toggle' | 'audio.mic_mute_toggle') {
    buzz();
    conn.action({ do: name });
  }

  function selectSession(app: string) {
    buzz();
    conn.action({ do: 'media.select_session', app });
  }

  function onSeek(e: MouseEvent) {
    if (!media || media.durationMs <= 0) return;
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const ratio = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width));
    buzz();
    conn.action({ do: 'media.seek', position_ms: Math.round(ratio * media.durationMs) });
  }

  // While the finger is on the slider, show the local value and send at most ~12×/s.
  let dragging = $state<number | null>(null);
  let lastSent = 0;
  let volResetTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => () => clearTimeout(volResetTimer));
  function onVolume(e: Event) {
    clearTimeout(volResetTimer);
    const level = Number((e.currentTarget as HTMLInputElement).value) / 100;
    dragging = level;
    const now = Date.now();
    if (now - lastSent > 80) {
      lastSent = now;
      conn.action({ do: 'audio.set_volume', level });
    }
  }
  function onVolumeEnd() {
    if (dragging !== null) conn.action({ do: 'audio.set_volume', level: dragging });
    clearTimeout(volResetTimer);
    volResetTimer = setTimeout(() => (dragging = null), 600);
  }

  const shown = $derived(Math.round((dragging ?? volume?.level ?? 0) * 100));
  const sessions = $derived(media?.sessions ?? []);
</script>

<div class="card media" class:glow class:phonebox={isPhonebox} class:nook={isNook}>
  {#if glow && media?.art}
    <img class="wash" src="/art/{media.art}" alt="" aria-hidden="true" />
    <div class="shade"></div>
  {/if}

  {#if !isNook && visEnabled && spec?.active}
    <div
      class="audio-aura"
      aria-hidden="true"
      style="opacity:{(0.14 + specEnergy * 0.34).toFixed(2)}"
    ></div>
  {/if}

  {#if isNook}
    <!-- NookDeck Vinyl Now Playing Layout -->
    <div class="nk-top">
      <div class="nk-vinyl" class:spinning={media?.playing}>
        {#if media?.art}
          <img src="/art/{media.art}" alt="" />
        {:else}
          <div class="nk-vinyl-fallback"></div>
        {/if}
        <span class="nk-spindle"></span>
      </div>

      <div class="nk-meta">
        {#if media}
          <div class="nk-title">{media.title || t('Neznámá skladba')}</div>
          <div class="nk-artist">{media.artist || media.appName || media.app}</div>
        {:else}
          <div class="nk-title idle">{t('Nic nehraje')}</div>
          <div class="nk-artist">Ready</div>
        {/if}
      </div>

      {#if media?.playing}
        <span class="nk-live-pill">LIVE</span>
      {/if}
    </div>

    {#if visEnabled}
      <div class="nk-vis-stage" aria-hidden="true">
        <SpectrumCanvas
          {spec}
          mode={visMode === 'bars' ? 'both' : visMode}
          showIdle={true}
          primaryColor="#38bdf8"
          secondaryColor="#a855f7"
        />
      </div>
    {/if}

    <div
      class="seek nk-seek"
      role="slider"
      aria-label="Seek"
      aria-valuenow={Math.round(progress)}
      aria-valuemin={0}
      aria-valuemax={100}
      tabindex="0"
      onclick={onSeek}
      onkeydown={(e) => {
        if (e.key === 'Enter') tap('media.play_pause');
      }}
    >
      <div class="nk-bar">
        <i class="nk-fill" style="width:{progress}%"></i>
      </div>
      <div class="times nk-times">
        <span>{media ? clock(media.positionMs) : '0:00'}</span>
        <span>{media && media.durationMs > 0 ? remainingClock(media.positionMs, media.durationMs) : ''}</span>
      </div>
    </div>

    <div class="nk-bottom">
      <div class="nk-spacer"></div>
      <div class="nk-transport">
        <button class="nk-skip" aria-label={t('Předchozí')} onclick={() => tap('media.prev')}>
          <SkipBack size="calc(5.2vmin * var(--btn-scale, 1))" strokeWidth={2} />
        </button>
        <button class="nk-play" aria-label={t('Přehrát / pauza')} onclick={() => tap('media.play_pause')}>
          {#if media?.playing}
            <Pause size="calc(6vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={0} />
          {:else}
            <Play size="calc(6vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={1.5} />
          {/if}
        </button>
        <button class="nk-skip" aria-label={t('Další')} onclick={() => tap('media.next')}>
          <SkipForward size="calc(5.2vmin * var(--btn-scale, 1))" strokeWidth={2} />
        </button>
      </div>
      <button
        class="nk-vol-btn"
        class:muted={volume?.muted}
        aria-label={t('Ztlumit')}
        onclick={() => tap('audio.mute_toggle')}
      >
        {#if volume?.muted}
          <VolumeX size="calc(4.4vmin * var(--btn-scale, 1))" />
        {:else}
          <Volume2 size="calc(4.4vmin * var(--btn-scale, 1))" />
        {/if}
      </button>
    </div>
  {:else if isPhonebox}
    <!-- PhoneBox Media Layout -->
    <div class="pb-top">
      <div class="pb-art">
        {#if media?.art}
          <img src="/art/{media.art}" alt="" />
        {:else}
          <Music size="42%" strokeWidth={1.8} />
        {/if}
      </div>

      <div class="pb-meta">
        <div class="pb-app-row">
          <span class="pb-app" style="color:{appColor}">
            {(media?.appName || media?.app || 'MEDIA').toUpperCase()}
          </span>
          {#if visEnabled}
            <div class="pb-vis">
              <SpectrumCanvas
                {spec}
                mode={visMode}
                compact
                showIdle={true}
                primaryColor={appColor}
                secondaryColor="#a855f7"
              />
            </div>
          {/if}
        </div>

        {#if media}
          <div class="pb-title">{media.title || t('Neznámá skladba')}</div>
          <div class="pb-artist">
            {media.artist}{#if media.album} - {media.album}{/if}
          </div>
        {:else}
          <div class="pb-title idle">{t('Nic nehraje')}</div>
        {/if}

        {#if sessions.length > 1}
          <div class="sessions pb-sessions">
            {#each sessions as s (s.app)}
              <button class="sess" class:active={s.active} onclick={() => selectSession(s.app)}>
                {#if s.playing}<i class="live-dot"></i>{/if}
                {s.name}
              </button>
            {/each}
          </div>
        {/if}
      </div>
    </div>

    <div
      class="seek pb-seek"
      role="slider"
      aria-label="Seek"
      aria-valuenow={Math.round(progress)}
      aria-valuemin={0}
      aria-valuemax={100}
      tabindex="0"
      onclick={onSeek}
      onkeydown={(e) => {
        if (e.key === 'Enter') tap('media.play_pause');
      }}
    >
      <div class="pb-bar">
        <i class="pb-fill" style="width:{progress}%"></i>
        {#if media && media.durationMs > 0}
          <span class="pb-thumb" style="left:{progress}%"></span>
        {/if}
      </div>
      <div class="times pb-times">
        <span>{media ? clock(media.positionMs) : ''}</span>
        <span>{media && media.durationMs > 0 ? clock(media.durationMs) : ''}</span>
      </div>
    </div>

    <div class="pb-bottom">
      <div class="pb-transport">
        <button class="pb-skip" aria-label={t('Předchozí')} onclick={() => tap('media.prev')}>
          <SkipBack size="calc(5.2vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={1.5} />
        </button>
        <button class="pb-play" aria-label={t('Přehrát / pauza')} onclick={() => tap('media.play_pause')}>
          {#if media?.playing}
            <Pause size="calc(5.8vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={0} />
          {:else}
            <Play size="calc(5.8vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={1.5} />
          {/if}
        </button>
        <button class="pb-skip" aria-label={t('Další')} onclick={() => tap('media.next')}>
          <SkipForward size="calc(5.2vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={1.5} />
        </button>
      </div>

      {#if volume}
        <div class="pb-vol">
          <button
            class="pb-mute"
            class:muted={volume.muted}
            aria-label={t('Ztlumit')}
            onclick={() => tap('audio.mute_toggle')}
          >
            {#if volume.muted}
              <VolumeX size="3.3vmin" fill="currentColor" />
            {:else}
              <Volume1 size="3.3vmin" fill="currentColor" />
            {/if}
          </button>
          <input
            type="range"
            min="0"
            max="100"
            value={shown}
            aria-label={t('Hlasitost')}
            oninput={onVolume}
            onchange={onVolumeEnd}
            style="--fill:{shown}%"
          />
          <span class="pb-vol-num">{volume.muted ? 0 : shown}</span>
          {#if volume.micMuted != null}
            <button
              aria-label="Mic Mute"
              class="pb-mic"
              class:muted={volume.micMuted}
              onclick={() => tap('audio.mic_mute_toggle')}
            >
              {#if volume.micMuted}
                <MicOff size="3vmin" />
              {:else}
                <Mic size="3vmin" />
              {/if}
            </button>
          {/if}
        </div>
      {/if}
    </div>
  {:else}
    <!-- Default Media Layout -->
    {#if sessions.length > 1}
      <div class="sessions">
        {#each sessions as s (s.app)}
          <button class="sess" class:active={s.active} onclick={() => selectSession(s.app)}>
            {#if s.playing}<i class="live-dot"></i>{/if}
            {s.name}
          </button>
        {/each}
      </div>
    {/if}

    <div class="top">
      <div class="art">
        {#if media?.art}
          <img src="/art/{media.art}" alt="" />
        {:else}
          <Music size="42%" strokeWidth={1.8} />
        {/if}
      </div>
      <div class="meta">
        {#if media}
          <div class="title">{media.title || t('Neznámá skladba')}</div>
          <div class="artist">
            {media.artist}{#if media.album} · {media.album}{/if}
          </div>
          <div class="source-row">
            <span class="app-pill">{media.appName || media.app}</span>
            <span class="status-pill" class:playing={media.playing}>{media.playing ? 'Playing' : 'Paused'}</span>
            {#if visEnabled && spec?.active}
              <div class="def-vis">
                <SpectrumCanvas {spec} mode={visMode} compact showIdle={false} primaryColor={appColor} />
              </div>
            {/if}
          </div>
        {:else}
          <div class="title idle">{t('Nic nehraje')}</div>
        {/if}
      </div>
    </div>

    <div
      class="seek"
      role="slider"
      aria-label="Seek"
      aria-valuenow={Math.round(progress)}
      aria-valuemin={0}
      aria-valuemax={100}
      tabindex="0"
      onclick={onSeek}
      onkeydown={(e) => {
        if (e.key === 'Enter') tap('media.play_pause');
      }}
    >
      <div class="bar"><i style="width:{progress}%"></i></div>
      <div class="times">
        <span>{media ? clock(media.positionMs) : ''}</span>
        <span>{media && media.durationMs > 0 ? clock(media.durationMs) : ''}</span>
      </div>
    </div>

    <div class="controls">
      <button aria-label={t('Předchozí')} onclick={() => tap('media.prev')}>
        <SkipBack size="calc(6.8vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={1.5} />
      </button>
      <button class="main" aria-label={t('Přehrát / pauza')} onclick={() => tap('media.play_pause')}>
        {#if media?.playing}
          <Pause size="calc(9.2vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={0} />
        {:else}
          <Play size="calc(9.2vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={1.5} />
        {/if}
      </button>
      <button aria-label={t('Další')} onclick={() => tap('media.next')}>
        <SkipForward size="calc(6.8vmin * var(--btn-scale, 1))" fill="currentColor" strokeWidth={1.5} />
      </button>
    </div>

    {#if volume}
      <div class="vol">
        <button aria-label={t('Ztlumit')} class:muted={volume.muted} onclick={() => tap('audio.mute_toggle')}>
          {#if volume.muted}
            <VolumeX size="4.2vmin" fill="currentColor" />
          {:else}
            <Volume1 size="4.2vmin" fill="currentColor" />
          {/if}
        </button>
        <input
          type="range"
          min="0"
          max="100"
          value={shown}
          aria-label={t('Hlasitost')}
          oninput={onVolume}
          onchange={onVolumeEnd}
          style="--fill:{shown}%"
        />
        <span class="loud"><Volume2 size="4.2vmin" fill="currentColor" /></span>
        {#if volume.micMuted != null}
          <button aria-label="Mic Mute" class="mic-btn" class:muted={volume.micMuted} onclick={() => tap('audio.mic_mute_toggle')}>
            {#if volume.micMuted}
              <MicOff size="4vmin" />
            {:else}
              <Mic size="4vmin" />
            {/if}
          </button>
        {/if}
      </div>
    {/if}
  {/if}
</div>

<style>
  .media {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    --track: var(--line);
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .media.phonebox {
    padding: 2.6vmin 3vmin;
  }
  .media.nook {
    padding: 3vmin 3.4vmin;
  }
  .nk-top {
    display: flex;
    align-items: center;
    min-width: 0;
  }
  .nk-vinyl {
    position: relative;
    width: 11.5vmin;
    height: 11.5vmin;
    flex: none;
    border-radius: 50%;
    overflow: hidden;
    margin-right: 2.4vmin;
    background: #1a1a20;
    box-shadow: 0 0.6vmin 2vmin rgba(0, 0, 0, 0.5), inset 0 0 0 1px rgba(255, 255, 255, 0.14);
  }
  .nk-vinyl.spinning {
    animation: nk-spin 9s linear infinite;
  }
  @keyframes nk-spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
  .nk-vinyl img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nk-vinyl-fallback {
    width: 100%;
    height: 100%;
    background: conic-gradient(from 45deg, #38bdf8, #34d399, #facc15, #f97316, #a855f7, #38bdf8);
    opacity: 0.85;
  }
  .nk-spindle {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 3vmin;
    height: 3vmin;
    margin: -1.5vmin 0 0 -1.5vmin;
    border-radius: 50%;
    background: #e5e7eb;
    border: 0.9vmin solid #111114;
    box-shadow: 0 0 0 0.3vmin rgba(255, 255, 255, 0.25);
  }
  .nk-meta {
    flex: 1;
    min-width: 0;
  }
  .nk-title {
    font-size: calc(3.3vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .nk-title.idle {
    color: var(--dim);
    font-weight: 500;
  }
  .nk-artist {
    margin-top: 0.35vmin;
    font-size: calc(2.45vmin * var(--font-scale, 1));
    color: var(--dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .nk-live-pill {
    margin-left: 1.2vmin;
    padding: 0.35vmin 1vmin;
    border-radius: 99px;
    background: rgba(56, 189, 248, 0.16);
    border: 1px solid rgba(56, 189, 248, 0.4);
    color: #38bdf8;
    font-size: calc(1.65vmin * var(--font-scale, 1));
    font-weight: 800;
    letter-spacing: 0.08em;
    flex: none;
  }
  .nk-vis-stage {
    position: relative;
    z-index: 1;
    width: 100%;
    height: 8.5vmin;
    min-height: 28px;
    margin: 0.6vmin 0;
    border-radius: 1.6vmin;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.06);
    padding: 0.6vmin 1vmin;
    overflow: hidden;
  }
  .nk-seek {
    padding: 0.4vmin 0 0;
  }
  .nk-bar {
    height: 0.8vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.14);
    overflow: hidden;
  }
  .nk-fill {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: #ffffff;
    transition: width 0.4s linear;
  }
  .nk-times {
    margin-top: 0.8vmin;
    font-size: calc(2.1vmin * var(--font-scale, 1));
    color: var(--mute);
  }
  .nk-bottom {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .nk-spacer,
  .nk-vol-btn {
    width: calc(8vmin * var(--btn-scale, 1));
    height: calc(8vmin * var(--btn-scale, 1));
    display: grid;
    place-items: center;
    color: var(--dim);
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.06);
    flex: none;
    transition: transform 0.18s, background 0.18s;
  }
  .nk-spacer {
    background: transparent;
  }
  .nk-vol-btn:active {
    transform: scale(0.9);
  }
  .nk-vol-btn.muted {
    color: var(--bad);
    background: rgba(239, 68, 68, 0.16);
  }
  .nk-transport {
    display: flex;
    align-items: center;
    gap: 2.2vmin;
  }
  .nk-skip {
    width: calc(9.6vmin * var(--btn-scale, 1));
    height: calc(9.6vmin * var(--btn-scale, 1));
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.07);
    display: grid;
    place-items: center;
    color: var(--text);
    transition: transform 0.2s, background 0.2s;
  }
  .nk-skip:active {
    transform: scale(0.88);
    background: rgba(255, 255, 255, 0.16);
  }
  .nk-play {
    width: calc(13.2vmin * var(--btn-scale, 1));
    height: calc(13.2vmin * var(--btn-scale, 1));
    border-radius: 50%;
    background: #ffffff;
    color: #0b0b0e;
    display: grid;
    place-items: center;
    box-shadow: 0 0.8vmin 2.8vmin rgba(0, 0, 0, 0.5), 0 0 2vmin rgba(255, 255, 255, 0.18);
    transition: transform 0.2s var(--spring);
  }
  .nk-play:active {
    transform: scale(0.9);
  }
  .glow {
    --text: #fff;
    --dim: rgba(255, 255, 255, 0.74);
    --mute: rgba(255, 255, 255, 0.58);
    --track: rgba(255, 255, 255, 0.24);
    color: #fff;
  }
  .wash {
    position: absolute;
    top: -20%;
    left: -20%;
    width: 140%;
    height: 140%;
    object-fit: cover;
    filter: blur(7vmin) saturate(1.5);
  }
  .shade {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    background: linear-gradient(180deg, rgba(0, 0, 0, 0.38), rgba(0, 0, 0, 0.72));
  }
  .audio-aura {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    pointer-events: none;
    background: radial-gradient(circle at 22% 30%, rgba(232, 121, 249, 0.34), transparent 55%),
      radial-gradient(circle at 82% 75%, rgba(56, 189, 248, 0.26), transparent 55%);
    transition: opacity 0.14s ease-out;
  }
  .sessions,
  .top,
  .seek,
  .controls,
  .vol,
  .pb-top,
  .pb-bottom {
    position: relative;
    z-index: 1;
  }
  .sessions {
    display: flex;
    overflow-x: auto;
    scrollbar-width: none;
    margin-bottom: 0.8vmin;
  }
  .sessions::-webkit-scrollbar {
    display: none;
  }
  .sess {
    display: inline-flex;
    align-items: center;
    padding: 0.45vmin 1.2vmin;
    border-radius: 99px;
    font-size: calc(2.15vmin * var(--font-scale, 1));
    font-weight: 650;
    background: rgba(255, 255, 255, 0.1);
    color: var(--dim);
    white-space: nowrap;
    margin-right: 0.8vmin;
  }
  .sess.active {
    background: var(--accent);
    color: #000;
  }
  .live-dot {
    width: 1vmin;
    height: 1vmin;
    border-radius: 50%;
    background: var(--ok);
    margin-right: 0.6vmin;
  }
  .sess.active .live-dot {
    background: #000;
  }

  /* PhoneBox Variant Styles */
  .pb-top {
    display: flex;
    align-items: center;
    min-width: 0;
    min-height: 0;
  }
  .pb-art {
    width: 16.2vmin;
    height: 16.2vmin;
    flex: none;
    border-radius: 2.4vmin;
    background: var(--card-hi);
    color: var(--mute);
    display: grid;
    place-items: center;
    overflow: hidden;
    margin-right: 2.6vmin;
    box-shadow: 0 1vmin 2.4vmin rgba(0, 0, 0, 0.5);
  }
  .pb-art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .pb-meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
  }
  .pb-app-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 2.8vmin;
    margin-bottom: 0.4vmin;
  }
  .pb-app {
    font-size: calc(2.15vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: 0.08em;
    white-space: nowrap;
  }
  .pb-vis {
    width: 18vmin;
    height: 3.8vmin;
    flex: none;
    margin-left: 1vmin;
  }
  .pb-title {
    font-size: calc(4.4vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: -0.025em;
    line-height: 1.12;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pb-title.idle {
    color: var(--dim);
    font-weight: 500;
  }
  .pb-artist {
    font-size: calc(3vmin * var(--font-scale, 1));
    font-weight: 500;
    letter-spacing: -0.01em;
    color: var(--dim);
    margin-top: 0.45vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pb-sessions {
    margin-top: 0.6vmin;
    margin-bottom: 0;
  }
  .pb-seek {
    padding: 0.5vmin 0 0;
  }
  .pb-bar {
    position: relative;
    height: 0.75vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.22);
  }
  .pb-fill {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: #fff;
    transition: width 0.4s linear;
  }
  .pb-thumb {
    position: absolute;
    top: 50%;
    width: 2vmin;
    height: 2vmin;
    margin-top: -1vmin;
    margin-left: -1vmin;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0.2vmin 0.8vmin rgba(0, 0, 0, 0.5);
  }
  .pb-times {
    margin-top: 0.8vmin;
    min-height: 2.6vmin;
    font-size: calc(2.3vmin * var(--font-scale, 1));
    color: var(--dim);
  }
  .pb-bottom {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-width: 0;
  }
  .pb-transport {
    display: flex;
    align-items: center;
    flex: none;
  }
  .pb-skip {
    width: calc(8.6vmin * var(--btn-scale, 1));
    height: calc(8.6vmin * var(--btn-scale, 1));
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.08);
    display: grid;
    place-items: center;
    color: var(--text);
    transition: transform 0.2s, background 0.2s;
  }
  .pb-skip:active {
    transform: scale(0.88);
    background: rgba(255, 255, 255, 0.16);
  }
  .pb-play {
    width: calc(11.2vmin * var(--btn-scale, 1));
    height: calc(11.2vmin * var(--btn-scale, 1));
    margin: 0 1.4vmin;
    border-radius: 50%;
    background: #fff;
    color: #0b0e14;
    display: grid;
    place-items: center;
    box-shadow: 0 0.6vmin 2vmin rgba(0, 0, 0, 0.4);
    transition: transform 0.2s var(--spring);
  }
  .pb-play:active {
    transform: scale(0.9);
  }
  .pb-vol {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    margin-left: 2vmin;
    color: var(--dim);
  }
  .pb-mute {
    width: 5vmin;
    height: 5.5vmin;
    flex: none;
    display: grid;
    place-items: center;
  }
  .pb-mute.muted {
    color: var(--bad);
  }
  .pb-vol input[type='range'] {
    flex: 1;
    min-width: 0;
    height: 5vmin;
    margin: 0 0.8vmin;
  }
  .pb-vol-num {
    width: 4.4vmin;
    text-align: right;
    font-size: calc(2.45vmin * var(--font-scale, 1));
    font-weight: 600;
    color: var(--dim);
    flex: none;
    font-variant-numeric: tabular-nums;
  }
  .pb-mic {
    width: 4.8vmin;
    height: 4.8vmin;
    margin-left: 0.7vmin;
    border-radius: 1.2vmin;
    background: rgba(255, 255, 255, 0.08);
    display: grid;
    place-items: center;
    flex: none;
  }
  .pb-mic.muted {
    color: var(--bad);
  }

  /* Default Variant Styles */
  .top {
    display: flex;
    align-items: center;
    min-height: 0;
  }
  .art {
    width: 13.5vmin;
    height: 13.5vmin;
    flex: none;
    border-radius: 2.2vmin;
    background: var(--card-hi);
    color: var(--mute);
    display: grid;
    place-items: center;
    overflow: hidden;
    margin-right: 2.6vmin;
    box-shadow: 0 1vmin 2.6vmin rgba(0, 0, 0, 0.45);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .meta {
    flex: 1;
    min-width: 0;
  }
  .title,
  .artist {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .title {
    font-size: calc(4.1vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 1.14;
  }
  .title.idle {
    color: var(--dim);
    font-weight: 500;
  }
  .artist {
    color: var(--dim);
    font-size: calc(3.05vmin * var(--font-scale, 1));
    letter-spacing: -0.01em;
    margin-top: 0.3vmin;
  }
  .source-row {
    display: flex;
    align-items: center;
    margin-top: 0.6vmin;
  }
  .app-pill,
  .status-pill {
    font-size: calc(2vmin * var(--font-scale, 1));
    font-weight: 700;
    padding: 0.25vmin 0.9vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.12);
    color: var(--dim);
    margin-right: 0.8vmin;
  }
  .status-pill.playing {
    color: var(--ok);
  }
  .def-vis {
    width: 11vmin;
    height: 2.6vmin;
    margin-left: auto;
    flex: none;
  }
  .seek {
    cursor: pointer;
    padding: 0.6vmin 0;
  }
  .bar {
    height: 1vmin;
    border-radius: 1vmin;
    background: var(--track);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--accent, var(--text));
    border-radius: 1vmin;
    transition: width 0.5s linear;
  }
  .times {
    display: flex;
    justify-content: space-between;
    font-size: calc(2.3vmin * var(--font-scale, 1));
    font-weight: 600;
    color: var(--dim);
    min-height: 2.8vmin;
    margin-top: 0.6vmin;
    font-variant-numeric: tabular-nums;
  }
  .controls {
    display: flex;
    justify-content: center;
    align-items: center;
  }
  .controls button {
    width: calc(11.8vmin * var(--btn-scale, 1));
    height: calc(11.8vmin * var(--btn-scale, 1));
    margin: 0 2.2vmin;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.06);
    display: grid;
    place-items: center;
    transition: transform 0.4s var(--spring), background 0.25s;
  }
  .controls button:active {
    transform: scale(0.86);
    background: var(--track);
    transition: transform 0.07s, background 0.07s;
  }
  .vol {
    display: flex;
    align-items: center;
    color: var(--dim);
  }
  .vol button,
  .loud {
    display: grid;
    place-items: center;
    width: 5.8vmin;
    height: 6.5vmin;
    flex: none;
  }
  .vol .muted {
    color: var(--bad);
  }
  .mic-btn {
    margin-left: 0.6vmin;
    border-radius: 1.4vmin;
    background: rgba(255, 255, 255, 0.08);
  }
  input[type='range'] {
    flex: 1;
    min-width: 0;
    height: 6.5vmin;
    margin: 0 0.8vmin;
    background: none;
    -webkit-appearance: none;
    appearance: none;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 0.85vmin;
    border-radius: 1vmin;
    background: linear-gradient(to right, var(--text) var(--fill), var(--track) var(--fill));
  }
  input[type='range']::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 3vmin;
    height: 3vmin;
    margin-top: -1.08vmin;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0.4vmin 1.2vmin rgba(0, 0, 0, 0.45);
  }
</style>
