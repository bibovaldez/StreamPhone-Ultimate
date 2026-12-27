<script lang="ts">
  import { buzz, conn } from './lib/conn.svelte';
  import Page from './lib/Page.svelte';
  import Offline from './lib/Offline.svelte';
  import Backdrop from './lib/Backdrop.svelte';
  import Overlay from './lib/Overlay.svelte';
  import AlertBanner from './lib/AlertBanner.svelte';
  import { alerts, type AlertLevel, type ToneKind } from './lib/alerts.svelte';
  import TouchEditor from './lib/TouchEditor.svelte';
  import type { NotificationFeed, OnAirState, PhoneNotification, SystemStats } from './lib/types';
  import { Maximize2, Minimize2, Pencil, Radio, Smartphone } from '@lucide/svelte';
  import { keepAwake } from './lib/awake';
  import { setLanguage } from './lib/i18n.svelte';
  import { loadFont, resolveTheme, themeVars } from './lib/theme';

  let pager = $state<HTMLDivElement>();
  let current = $state(0);
  let editing = $state(false);
  const inIframe = typeof window !== 'undefined' && window.parent !== window;

  // Long-press (650ms) anywhere on the dashboard to enter on-device Edit Mode.
  let holdTimer: ReturnType<typeof setTimeout> | undefined;
  let holdOrigin: { x: number; y: number } | null = null;
  $effect(() => () => clearTimeout(holdTimer));
  function onDashPointerDown(e: PointerEvent) {
    if (editing || inIframe) return;
    const tag = (e.target as HTMLElement)?.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
    holdOrigin = { x: e.clientX, y: e.clientY };
    clearTimeout(holdTimer);
    holdTimer = setTimeout(() => {
      buzz(25);
      editing = true;
    }, 650);
  }
  function onDashPointerMove(e: PointerEvent) {
    if (!holdOrigin) return;
    if (Math.hypot(e.clientX - holdOrigin.x, e.clientY - holdOrigin.y) > 14) {
      clearTimeout(holdTimer);
      holdOrigin = null;
    }
  }
  function onDashPointerUp() {
    clearTimeout(holdTimer);
    holdOrigin = null;
  }

  conn.connect();

  // The language chosen on the PC, or the phone's own when it says "auto".
  $effect(() => setLanguage(conn.config?.language));

  const themes = $derived(conn.config?.themes ?? {});
  const theme = $derived(resolveTheme(conn.config?.theme, themes));
  const orientation = $derived<'auto' | 'portrait' | 'landscape'>(conn.config?.orientation ?? 'auto');
  const isNookTheme = $derived(
    conn.config?.theme === 'nookdeck' ||
      (typeof conn.config?.theme === 'object' && conn.config?.theme?.preset === 'nookdeck'),
  );
  const showStatusBar = $derived(conn.config?.statusBar === true || isNookTheme);

  $effect(() => {
    document.documentElement.dataset.orientation = orientation;
  });

  $effect(() => {
    if (!showStatusBar) return;
    const u1 = conn.subscribe('system.stats');
    const u2 = conn.subscribe('system.onair');
    return () => {
      u1();
      u2();
    };
  });

  const topStats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  const topOnAir = $derived(conn.data['system.onair'] as OnAirState | undefined);
  const topRamPct = $derived(
    topStats && topStats.memTotal > 0 ? Math.round((topStats.memUsed / topStats.memTotal) * 100) : null,
  );

  let isFullscreen = $state(false);
  function toggleFullscreen() {
    buzz();
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen?.().then(() => (isFullscreen = true)).catch(() => {});
    } else {
      document.exitFullscreen?.().then(() => (isFullscreen = false)).catch(() => {});
    }
  }

  function cycleOrientation() {
    if (!conn.config) return;
    buzz();
    const order: Array<'auto' | 'portrait' | 'landscape'> = ['auto', 'portrait', 'landscape'];
    const next = order[(order.indexOf(orientation) + 1) % order.length];
    const cloned = JSON.parse(JSON.stringify(conn.config));
    cloned.orientation = next;
    conn.saveConfig(cloned);
  }

  // The theme lives on <html>, so it also covers the offline screen.
  $effect(() => {
    const root = document.documentElement;
    const pairs = themeVars(theme)
      .split(';')
      .map((pair) => [pair.slice(0, pair.indexOf(':')), pair.slice(pair.indexOf(':') + 1)]);
    for (const [name, value] of pairs) root.style.setProperty(name, value);
    loadFont(theme.font);
    return () => pairs.forEach(([name]) => root.style.removeProperty(name));
  });

  // A page removed from the config must not leave us scrolled past the end.
  $effect(() => {
    const count = conn.config?.pages.length ?? 0;
    if (count && current >= count) current = count - 1;
  });

  // Sideways (forced landscape while phone is upright) rotates the pager 90deg,
  // so map vertical swipes to horizontal paging only in that legacy mode.
  let touch: { x: number; y: number } | null = null;
  const sideways = () => orientation === 'landscape' && window.matchMedia('(orientation: portrait)').matches;

  function onTouchStart(e: TouchEvent) {
    const el = e.target as HTMLElement;
    touch = sideways() && el.tagName !== 'INPUT' ? { x: e.touches[0].clientX, y: e.touches[0].clientY } : null;
  }

  function onTouchEnd(e: TouchEvent) {
    if (!touch) return;
    const dx = e.changedTouches[0].clientX - touch.x;
    const dy = e.changedTouches[0].clientY - touch.y;
    touch = null;
    if (Math.abs(dy) > 60 && Math.abs(dy) > Math.abs(dx) * 1.5) go(current + (dy < 0 ? 1 : -1));
  }

  function onScroll() {
    if (!pager) return;
    current = Math.round(pager.scrollLeft / pager.clientWidth);
  }

  function go(i: number) {
    const count = conn.config?.pages.length ?? 0;
    if (!pager || i < 0 || i >= count) return;
    pager.scrollTo({ left: i * pager.clientWidth, behavior: 'smooth' });
  }

  // Night mode: darker (optionally red-only) between two times of day.
  let minute = $state(Date.now());
  $effect(() => {
    const t = setInterval(() => (minute = Date.now()), 20000);
    return () => clearInterval(t);
  });
  const night = $derived.by(() => {
    const n = conn.config?.night;
    if (!n?.enabled) return null;
    const at = (text: string | undefined, fallback: number) => {
      const [h, m] = (text ?? '').split(':').map(Number);
      return Number.isFinite(h) ? h * 60 + (m || 0) : fallback;
    };
    const d = new Date(minute);
    const now = d.getHours() * 60 + d.getMinutes();
    const from = at(n.from, 22 * 60);
    const to = at(n.to, 7 * 60);
    // The span usually crosses midnight.
    const dark = from <= to ? now >= from && now < to : now >= from || now < to;
    return dark ? n : null;
  });

  // Turn to the bedside page once, when the night starts.
  let wasNight = false;
  $effect(() => {
    if (!pager) return;
    const target = night?.page;
    if (night && !wasNight && target) {
      const index = conn.config?.pages.findIndex((p) => p.id === target) ?? -1;
      if (index >= 0) go(index);
    }
    wasNight = !!night;
  });

  // The editor shows the dashboard in a frame and asks it to turn to the page
  // being edited. Turning pages is all a message can do.
  function onMessage(e: MessageEvent) {
    if (e.source !== window.parent || e.source === window) return;
    if (e.data?.type === 'streamphone:page') go(Number(e.data.index));
  }

  function onKey(e: KeyboardEvent) {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
    // Otherwise the browser also scrolls the pager itself and a page is skipped.
    e.preventDefault();
    go(current + (e.key === 'ArrowRight' ? 1 : -1));
  }

  // Keep the phone's screen on while the dashboard is visible.
  $effect(() => keepAwake());

  // Listen for PC-pushed notifications (`POST /api/notify`) and trigger pop-ups + phone sound chimes.
  $effect(() => conn.subscribe('system.notify'));
  let lastNotifId = 0;
  $effect(() => {
    const n = conn.data['system.notify'] as PhoneNotification | undefined;
    if (!n || n.id === lastNotifId) return;
    lastNotifId = n.id;
    const validLevels: AlertLevel[] = ['info', 'ok', 'warn', 'bad'];
    const level = validLevels.includes(n.level as AlertLevel) ? (n.level as AlertLevel) : 'info';
    const validTones: ToneKind[] = ['chime', 'cyber', 'bell', 'alert', 'alarm'];
    const tone = n.sound && validTones.includes(n.sound as ToneKind) ? (n.sound as ToneKind) : undefined;
    alerts.push({ title: n.title, body: n.body, level, source: 'PC', tone });
  });

  // Globally capture live Windows desktop notifications across all pages (deduping initial snapshot & `push`).
  $effect(() => conn.subscribe('system.notifications'));
  let notifInitialized = false;
  let lastNotifSeq = 0;
  const seenNotifIds = new Set<string>();
  function recordSeenNotifs(items: NotificationFeed['items']) {
    for (const it of items) seenNotifIds.add(it.id);
    while (seenNotifIds.size > 200) {
      const oldest = seenNotifIds.values().next().value;
      if (oldest === undefined) break;
      seenNotifIds.delete(oldest);
    }
  }
  $effect(() => {
    const feed = conn.data['system.notifications'] as NotificationFeed | undefined;
    if (!feed) return;
    if (!notifInitialized) {
      notifInitialized = true;
      lastNotifSeq = feed.latestSeq;
      recordSeenNotifs(feed.items);
      return;
    }
    if (feed.latestSeq < lastNotifSeq) {
      lastNotifSeq = feed.latestSeq;
      recordSeenNotifs(feed.items);
      return;
    }
    if (feed.latestSeq > lastNotifSeq) {
      lastNotifSeq = feed.latestSeq;
      const unseen = [...feed.items]
        .sort((a, b) => b.ts - a.ts)
        .filter((it) => !it.read && it.source !== 'push' && !seenNotifIds.has(it.id))
        .slice(0, 3);
      recordSeenNotifs(feed.items);
      if (!feed.dndActive) {
        unseen.forEach((item, idx) => {
          alerts.push({
            title: `${item.app}: ${item.title}`,
            body: item.body,
            level: 'info',
            source: item.app,
            tone: 'chime',
            silent: idx > 0,
          });
        });
      }
    } else {
      recordSeenNotifs(feed.items);
    }
  });
</script>

<svelte:window onkeydown={onKey} onmessage={onMessage} />

{#if conn.config}
  <Backdrop background={theme.background} scene={theme.fx.scene} motion={theme.fx.motion} fixed />
  {#if showStatusBar}
    <header class="nook-topbar">
      <div class="tb-left">
        <span class="tb-dot" class:ok={conn.status === 'online'}></span>
        <span class="tb-host">{topStats?.hostname || 'My computer'}</span>
        {#if topStats}
          <span class="tb-sep">·</span>
          <span class="tb-stat">CPU {Math.round(topStats.cpu)}%</span>
          {#if topRamPct != null}
            <span class="tb-sep">·</span>
            <span class="tb-stat">RAM {topRamPct}%</span>
          {/if}
        {/if}
        {#if topOnAir?.active}
          <span class="tb-onair">
            <Radio size="1.8vmin" />
            {topOnAir.label || 'ON AIR'}
          </span>
        {/if}
      </div>
      {#if !inIframe}
        <div class="tb-actions">
          <button
            class="tb-btn"
            title="Orientation: {orientation}"
            aria-label="Toggle orientation mode"
            onclick={cycleOrientation}
          >
            <Smartphone size="2vmin" />
            <span class="tb-mode">{orientation === 'auto' ? 'Auto' : orientation === 'portrait' ? 'Port' : 'Land'}</span>
          </button>
          <button class="tb-btn" title="Fullscreen" aria-label="Toggle fullscreen" onclick={toggleFullscreen}>
            {#if isFullscreen}
              <Minimize2 size="2vmin" />
            {:else}
              <Maximize2 size="2vmin" />
            {/if}
          </button>
        </div>
      {/if}
    </header>
  {/if}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="pager"
    bind:this={pager}
    onscroll={onScroll}
    ontouchstart={onTouchStart}
    ontouchend={onTouchEnd}
    onpointerdown={onDashPointerDown}
    onpointermove={onDashPointerMove}
    onpointerup={onDashPointerUp}
    onpointercancel={onDashPointerUp}
  >
    {#each conn.config.pages as page, i (page.id)}
      <Page
        {page}
        {theme}
        {themes}
        {orientation}
        hasStatusBar={showStatusBar}
        active={Math.abs(i - current) <= 1}
        visible={i === current}
      />
    {/each}
  </div>
  {#if !inIframe && !editing}
    <button class="edit-fab" aria-label="Edit Dashboard" onclick={() => { buzz(); editing = true; }}>
      <Pencil size="2.4vmin" />
    </button>
  {/if}
  {#if editing}
    <TouchEditor pageIndex={current} onpage={(i) => go(i)} onclose={() => (editing = false)} />
  {/if}
  {#if conn.config.pages.length > 1 && conn.config.dots !== false}
    <div class="dots">
      {#each conn.config.pages as page, i (page.id)}
        <button class="dot" class:on={i === current} aria-label={page.name} onclick={() => go(i)}></button>
      {/each}
    </div>
  {/if}
{/if}

{#if conn.config}
  <Overlay kind={theme.fx.overlay} motion={theme.fx.motion} fixed />
{/if}

{#if night}
  {#if night.red}
    <div class="night red"></div>
  {/if}
  <div class="night" style="background:rgba(0,0,0,{Math.min(0.95, Math.max(0, night.dim ?? 0.5))})"></div>
{/if}

{#if !inIframe}
  <AlertBanner />
{/if}

{#if conn.status !== 'online'}
  <Offline />
{/if}

<style>
  .pager {
    position: relative;
    z-index: 1;
    height: 100%;
    display: flex;
    overflow-x: auto;
    overflow-y: hidden;
    scroll-snap-type: x mandatory;
    scrollbar-width: none;
  }
  .pager::-webkit-scrollbar {
    display: none;
  }
  .dots {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    height: 4.6vmin;
    padding-bottom: env(safe-area-inset-bottom);
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
    z-index: 2;
    background: linear-gradient(180deg, transparent 0%, rgba(0, 0, 0, 0.72) 100%);
  }
  .night {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    pointer-events: none;
    z-index: 5;
  }
  /* Multiplying by red removes the green and blue light. */
  .night.red {
    background: #ff3a1a;
    mix-blend-mode: multiply;
  }
  .dot {
    pointer-events: auto;
    width: 1.15vmin;
    height: 1.15vmin;
    margin: 0 0.65vmin;
    opacity: 0.32;
    border-radius: 99px;
    background: var(--text);
    transition: width 0.25s ease, opacity 0.25s ease;
  }
  .dot.on {
    width: 3.4vmin;
    opacity: 1;
  }
  .nook-topbar {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 3;
    height: 5.8vmin;
    padding: 0 max(2.6vmin, env(safe-area-inset-right)) 0 max(2.6vmin, env(safe-area-inset-left));
    padding-top: env(safe-area-inset-top);
    display: flex;
    align-items: center;
    justify-content: space-between;
    pointer-events: none;
    font-size: calc(2.15vmin * var(--font-scale, 1));
    color: var(--dim);
  }
  .tb-left {
    display: flex;
    align-items: center;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }
  .tb-dot {
    width: 1.35vmin;
    height: 1.35vmin;
    border-radius: 50%;
    background: var(--bad);
    margin-right: 1.1vmin;
    flex: none;
  }
  .tb-dot.ok {
    background: #30d158;
    box-shadow: 0 0 1vmin rgba(48, 209, 88, 0.75);
  }
  .tb-host {
    color: var(--text);
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tb-sep {
    margin: 0 0.9vmin;
    color: var(--mute);
  }
  .tb-stat {
    color: var(--dim);
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }
  .tb-onair {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    margin-left: 1.4vmin;
    padding: 0.25vmin 1.1vmin;
    border-radius: 99px;
    background: rgba(239, 68, 68, 0.2);
    border: 1px solid rgba(239, 68, 68, 0.55);
    color: #f87171;
    font-size: calc(1.75vmin * var(--font-scale, 1));
    font-weight: 800;
    letter-spacing: 0.08em;
    animation: onair-pulse 1.8s ease-in-out infinite;
  }
  @keyframes onair-pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.6; }
  }
  .tb-actions {
    display: flex;
    align-items: center;
    gap: 0.7vmin;
    pointer-events: auto;
  }
  .tb-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    height: 3.8vmin;
    padding: 0 1.2vmin;
    border-radius: 1vmin;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.1);
    color: var(--dim);
    font-size: calc(1.75vmin * var(--font-scale, 1));
    font-weight: 600;
    transition: background 0.18s, color 0.18s;
  }
  .tb-btn:hover,
  .tb-btn:active {
    background: rgba(255, 255, 255, 0.14);
    color: var(--text);
  }
  .tb-mode {
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }
  .edit-fab {
    position: fixed;
    right: 1.4vmin;
    bottom: 0.7vmin;
    z-index: 4;
    width: 4.4vmin;
    height: 4.4vmin;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: rgba(15, 20, 30, 0.55);
    border: 1px solid rgba(255, 255, 255, 0.14);
    color: var(--dim);
    opacity: 0.45;
    transition: opacity 0.2s, transform 0.2s;
  }
  .edit-fab:hover,
  .edit-fab:active {
    opacity: 1;
    color: var(--accent);
    transform: scale(1.08);
  }
</style>
