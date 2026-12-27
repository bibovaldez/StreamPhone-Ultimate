<script lang="ts">
  import { BatteryCharging, Battery, Globe, Zap } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import { date as formatDate } from '../i18n.svelte';
  import { t } from '../strings';
  import type { AiSessions, SystemStats, WeatherStats, WidgetDef } from '../types';

  export interface WorldClockEntry {
    label: string;
    tz: string;
  }

  const DEFAULT_WORLD_CLOCKS: WorldClockEntry[] = [
    { label: 'NYC', tz: 'America/New_York' },
    { label: 'LDN', tz: 'Europe/London' },
    { label: 'TYO', tz: 'Asia/Tokyo' },
  ];

  let { def, grid = { cols: 12, rows: 6 } }: { def: WidgetDef; grid?: { cols: number; rows: number } } = $props();
  // Sizes in 12 × 6 units, whatever grid the page uses.
  const w = $derived((def.w * 12) / grid.cols);
  const h = $derived((def.h * 6) / grid.rows);

  const showStrip = $derived(def.config?.statusStrip === true);
  const showWeather = $derived(def.config?.weather === true);
  const showHourly = $derived(showWeather && def.config?.hourlyWeather !== false);
  const showWorldClocks = $derived(def.config?.showWorldClocks === true);
  const frameless = $derived(def.config?.frameless === true);
  const isNook = $derived(def.config?.variant === 'nookdeck');
  const unifiedMode = $derived(!isNook && (showStrip || showWeather || showWorldClocks));

  let unit = $state<'c' | 'f'>('c');
  $effect(() => {
    unit = def.config?.unit === 'f' ? 'f' : 'c';
  });

  function toggleUnit() {
    buzz();
    unit = unit === 'c' ? 'f' : 'c';
  }

  const timezone = $derived((def.config?.timezone as string | undefined) || undefined);
  const clockLabel = $derived(
    (def.config?.label as string | undefined) ||
      (timezone ? timezone.split('/').pop()?.replace(/_/g, ' ').toUpperCase() : 'CLOCK'),
  );

  const worldClocks = $derived.by<WorldClockEntry[]>(() => {
    const raw = def.config?.worldClocks;
    if (Array.isArray(raw) && raw.length > 0) {
      return raw
        .filter((x) => x && typeof x.tz === 'string' && x.tz.trim())
        .map((x) => ({
          label: typeof x.label === 'string' && x.label.trim() ? x.label.trim() : x.tz.split('/').pop()?.replace(/_/g, ' ') || x.tz,
          tz: x.tz.trim(),
        }))
        .slice(0, 5);
    }
    return DEFAULT_WORLD_CLOCKS;
  });

  $effect(() => {
    if (!showStrip) return;
    const u1 = conn.subscribe('system.stats');
    const u2 = conn.subscribe('ai.sessions');
    return () => {
      u1();
      u2();
    };
  });

  $effect(() => {
    if (!showWeather) return;
    return conn.subscribe('system.weather');
  });

  const stats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  const aiData = $derived(conn.data['ai.sessions'] as AiSessions | undefined);
  const weather = $derived(conn.data['system.weather'] as WeatherStats | undefined);

  let now = $state(new Date());
  $effect(() => {
    const timer = setInterval(() => (now = new Date()), 1000);
    return () => clearInterval(timer);
  });

  const big = $derived(!unifiedMode && !isNook && h >= 5);
  const two = (n: number) => String(n).padStart(2, '0');
  const half = $derived(def.config?.format === '12h');

  function timePartsFor(date: Date, tz?: string): { h: number; m: number; s: number } {
    if (!tz) return { h: date.getHours(), m: date.getMinutes(), s: date.getSeconds() };
    try {
      const parts = new Intl.DateTimeFormat('en-GB', {
        timeZone: tz,
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        hour12: false,
      }).formatToParts(date);
      const get = (type: string) => Number(parts.find((p) => p.type === type)?.value ?? 0);
      return { h: get('hour') % 24, m: get('minute'), s: get('second') };
    } catch {
      return { h: date.getHours(), m: date.getMinutes(), s: date.getSeconds() };
    }
  }

  const zoned = $derived(timePartsFor(now, timezone));
  const hours = $derived(half ? String(zoned.h % 12 || 12) : two(zoned.h));
  const minutes = $derived(two(zoned.m));
  const secs = $derived(two(zoned.s));
  const showDate = $derived(!isNook && def.config?.date !== false);
  const secProgress = $derived(((zoned.s + 1) / 60) * 100);

  const worldReadings = $derived.by(() => {
    if (!showWorldClocks) return [];
    return worldClocks.map((wc) => {
      const p = timePartsFor(now, wc.tz);
      const hh = half ? String(p.h % 12 || 12) : two(p.h);
      const suffix = half ? (p.h < 12 ? 'a' : 'p') : '';
      const isDay = p.h >= 6 && p.h < 18;
      return {
        label: wc.label,
        time: `${hh}:${two(p.m)}${suffix}`,
        isDay,
      };
    });
  });

  const look = $derived.by(() => {
    const c = def.config ?? {};
    const css: string[] = [];
    const defaultSize = isNook
      ? Math.min(13.5, h * 5.2, w * 2.8)
      : unifiedMode
        ? Math.min(14.5, h * 3.8, w * 2.5)
        : Math.min(40, w * 4.2, h * 7.5);
    css.push(`--clock-size:${c.size ?? defaultSize}vmin`);
    if (c.weight) css.push(`--clock-weight:${c.weight}`);
    else if (isNook) css.push('--clock-weight:250');
    else if (unifiedMode) css.push('--clock-weight:380');
    if (c.color) css.push(`--clock-color:${c.color}`);
    if (c.font) css.push(`--clock-font:${c.font}`);
    if (c.align)
      css.push(
        `--clock-align:${c.align === 'center' ? 'center' : c.align === 'right' ? 'flex-end' : 'flex-start'}`,
      );
    return css.join(';');
  });

  const dateStr = $derived(formatDate(now, { weekday: 'long', day: 'numeric', month: 'long' }));

  const connKind = $derived.by(() => {
    if (typeof location === 'undefined') return 'Wi-Fi';
    const host = location.hostname;
    return host === 'localhost' || host === '127.0.0.1' || host === '[::1]' ? 'USB' : 'Wi-Fi';
  });

  const hostLabel = $derived(stats?.hostname || 'PC');

  const aiSummary = $derived.by(() => {
    const list = aiData?.sessions ?? [];
    if (list.length === 0) return { tags: [] as string[], waiting: 0 };
    const counts = new Map<string, number>();
    let waiting = 0;
    const labels: Record<string, string> = {
      claude: 'Claude',
      codex: 'Codex',
      gemini: 'Gemini',
      cursor: 'Cursor',
      copilot: 'Copilot',
      aider: 'Aider',
      opencode: 'opencode',
    };
    for (const s of list) {
      if (s.status === 'waiting' || !!s.request) waiting++;
      if (s.status === 'working' || s.status === 'waiting' || s.status === 'idle') {
        const key = labels[s.source] ?? s.source;
        counts.set(key, (counts.get(key) ?? 0) + 1);
      }
    }
    const tags = [...counts.entries()].slice(0, 2).map(([name, n]) => `${name} ${n}`);
    return { tags, waiting };
  });

  function fmtTemp(c?: number | null): string {
    if (c == null || !Number.isFinite(c)) return '—';
    const val = unit === 'f' ? (c * 9) / 5 + 32 : c;
    return String(Math.round(val));
  }
</script>

{#snippet weatherSvg(icon: string)}
  {#if icon === 'sun'}
    <svg viewBox="0 0 36 36">
      <circle cx="18" cy="18" r="8" fill="#fbbf24" />
      <g stroke="#fbbf24" stroke-width="2.2" stroke-linecap="round">
        <line x1="18" y1="3" x2="18" y2="6.5" />
        <line x1="18" y1="29.5" x2="18" y2="33" />
        <line x1="3" y1="18" x2="6.5" y2="18" />
        <line x1="29.5" y1="18" x2="33" y2="18" />
        <line x1="7.4" y1="7.4" x2="9.9" y2="9.9" />
        <line x1="26.1" y1="26.1" x2="28.6" y2="28.6" />
        <line x1="28.6" y1="7.4" x2="26.1" y2="9.9" />
        <line x1="9.9" y1="26.1" x2="7.4" y2="28.6" />
      </g>
    </svg>
  {:else if icon === 'partly-cloudy'}
    <svg viewBox="0 0 36 36">
      <circle cx="14" cy="14" r="7" fill="#fbbf24" />
      <path d="M12 27h14.5a5.5 5.5 0 0 0 .7-10.95A7.5 7.5 0 0 0 12.6 14.5a5.8 5.8 0 0 0-.6 12.5z" fill="#e2e8f0" />
    </svg>
  {:else if icon === 'rain'}
    <svg viewBox="0 0 36 36">
      <path d="M10 23h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 11.4a5.5 5.5 0 0 0-3 11.6z" fill="#cbd5e1" />
      <line x1="13" y1="26" x2="11.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
      <line x1="19" y1="26" x2="17.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
      <line x1="25" y1="26" x2="23.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
    </svg>
  {:else if icon === 'storm'}
    <svg viewBox="0 0 36 36">
      <path d="M10 22h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 10.4a5.5 5.5 0 0 0-3 11.6z" fill="#94a3b8" />
      <polygon points="19,21 15,27 18.5,27 16.5,33 23,25.5 19.5,25.5" fill="#fbbf24" />
    </svg>
  {:else if icon === 'snow'}
    <svg viewBox="0 0 36 36">
      <path d="M10 23h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 11.4a5.5 5.5 0 0 0-3 11.6z" fill="#cbd5e1" />
      <circle cx="13" cy="28" r="1.6" fill="#bae6fd" />
      <circle cx="19" cy="29.5" r="1.6" fill="#bae6fd" />
      <circle cx="25" cy="28" r="1.6" fill="#bae6fd" />
    </svg>
  {:else if icon === 'fog'}
    <svg viewBox="0 0 36 36">
      <path d="M10 20h16a4.5 4.5 0 0 0 .5-8.97A6.5 6.5 0 0 0 13.5 9.8a5 5 0 0 0-3.5 10.2z" fill="#cbd5e1" />
      <line x1="8" y1="24.5" x2="28" y2="24.5" stroke="#94a3b8" stroke-width="2" stroke-linecap="round" />
      <line x1="11" y1="29" x2="25" y2="29" stroke="#94a3b8" stroke-width="2" stroke-linecap="round" />
    </svg>
  {:else}
    <svg viewBox="0 0 36 36">
      <path d="M10 25h16a5.5 5.5 0 0 0 .7-10.95A7.5 7.5 0 0 0 12.6 12.5a5.8 5.8 0 0 0-.6 12.5z" fill="#cbd5e1" />
    </svg>
  {/if}
{/snippet}

<div
  class="card clock"
  class:big
  class:frameless
  class:unified={unifiedMode}
  class:nook={isNook}
  style={look}
>
  {#if showStrip}
    <div class="strip-row">
      <div class="strip">
        <span class="s-dot" aria-hidden="true"></span>
        <span class="s-host">{hostLabel} · {connKind}</span>

        {#if stats?.battery}
          <span class="s-sep" aria-hidden="true">·</span>
          <span class="s-bat">
            {#if stats.battery.charging}
              <BatteryCharging size="1.9vmin" />
            {:else}
              <Battery size="1.9vmin" />
            {/if}
            <span>{stats.battery.percent}%</span>
            {#if stats.battery.charging || stats.battery.acConnected}
              <span class="s-bolt" aria-hidden="true"><Zap size="1.7vmin" fill="currentColor" /></span>
            {/if}
          </span>
        {/if}

        {#each aiSummary.tags as tag}
          <span class="s-sep" aria-hidden="true">·</span>
          <span class="s-ai">{tag}</span>
        {/each}

        {#if aiSummary.waiting > 0}
          <span class="s-sep" aria-hidden="true">·</span>
          <span class="s-wait">{aiSummary.waiting} {t('čeká')}</span>
        {/if}
      </div>

      {#if showWeather}
        <button class="unit-pill" onclick={toggleUnit} title="Toggle °C / °F">°{unit.toUpperCase()}</button>
      {/if}
    </div>
  {/if}

  <div class="hero-row" class:split={unifiedMode && showWeather}>
    <div class="clock-main">
      <div class="time">
        {hours}<span class="colon">:</span>{minutes}{#if def.config?.seconds !== false}<span
            class="secs"
            class:super={unifiedMode || isNook}>{secs}</span
          >{/if}{#if half}<span class="secs" class:super={unifiedMode || isNook}
            >{zoned.h < 12 ? 'AM' : 'PM'}</span
          >{/if}
      </div>
      {#if isNook}
        <div class="nook-label">{clockLabel}</div>
      {/if}
      {#if showDate}
        <div class="date dim">{dateStr}</div>
      {/if}
      {#if !big && !isNook && !unifiedMode && def.config?.seconds !== false}
        <div class="sec-track" aria-hidden="true"><i style="width:{secProgress}%"></i></div>
      {/if}
    </div>

    {#if showWeather}
      <button type="button" class="weather-pill" onclick={toggleUnit} title="Tap to switch °C / °F">
        {#if weather?.available && weather.tempC != null}
          <div class="wp-top">
            <span class="w-ico" aria-hidden="true">{@render weatherSvg(weather.icon)}</span>
            <span class="w-temp">{fmtTemp(weather.tempC)}°</span>
          </div>
          <div class="wp-cond">{weather.condition}</div>
          <div class="wp-sub">
            {#if weather.city}{weather.city}{/if}
            {#if weather.highC != null && weather.lowC != null}
              {#if weather.city} · {/if}↑{fmtTemp(weather.highC)}° ↓{fmtTemp(weather.lowC)}°
            {/if}
          </div>
        {:else if weather}
          <div class="w-na">{t('Počasí nedostupné')}</div>
        {:else}
          <div class="w-na">{t('Načítám počasí…')}</div>
        {/if}
      </button>
    {/if}
  </div>

  {#if showHourly && weather?.available && weather.hourly?.length}
    <div class="hourly-strip">
      {#each weather.hourly.slice(0, 4) as slot}
        <div class="h-item">
          <span class="h-time">{slot.time}</span>
          <span class="h-ico">{@render weatherSvg(slot.icon)}</span>
          <span class="h-temp">{fmtTemp(slot.tempC)}°</span>
        </div>
      {/each}
    </div>
  {/if}

  {#if showWorldClocks && worldReadings.length > 0}
    <div class="world-bar">
      <span class="wc-globe" aria-hidden="true"><Globe size="2vmin" /></span>
      <div class="wc-list">
        {#each worldReadings as wc (wc.label)}
          <div class="wc-chip">
            <i class="wc-phase" class:day={wc.isDay}></i>
            <span class="wc-city">{wc.label}</span>
            <span class="wc-time">{wc.time}</span>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .clock {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: var(--clock-align, flex-start);
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .clock.frameless {
    background: none;
    border-color: transparent;
    box-shadow: none;
    -webkit-backdrop-filter: none;
    backdrop-filter: none;
    padding: 1vmin 1.4vmin;
  }
  .clock.unified {
    justify-content: space-between;
    align-items: stretch;
    gap: 1.2vmin;
    padding: 2.4vmin 2.8vmin;
  }
  .clock.nook {
    justify-content: center;
    padding: 2.6vmin 3.4vmin;
  }
  .nook-label {
    margin-top: 1.2vmin;
    font-size: calc(2.1vmin * var(--font-scale, 1));
    font-weight: 600;
    letter-spacing: 0.08em;
    color: var(--mute);
    text-transform: uppercase;
  }
  .strip-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1vmin;
    min-width: 0;
  }
  .strip {
    display: flex;
    align-items: center;
    flex-wrap: nowrap;
    min-width: 0;
    overflow: hidden;
    font-size: calc(2.1vmin * var(--font-scale, 1));
    font-weight: 550;
    color: var(--dim);
    white-space: nowrap;
  }
  .s-dot {
    width: 1.2vmin;
    height: 1.2vmin;
    border-radius: 50%;
    background: var(--ok);
    box-shadow: 0 0 0.8vmin var(--ok);
    flex: none;
    margin-right: 0.85vmin;
  }
  .s-host {
    color: var(--text);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .s-sep {
    margin: 0 0.65vmin;
    color: var(--mute);
    flex: none;
  }
  .s-bat {
    display: inline-flex;
    align-items: center;
    flex: none;
  }
  .s-bat span {
    margin-left: 0.4vmin;
  }
  .s-bolt {
    color: var(--warn);
    display: inline-flex;
    align-items: center;
    margin-left: 0.2vmin;
  }
  .s-ai {
    flex: none;
    color: var(--dim);
  }
  .s-wait {
    flex: none;
    color: var(--bad);
    font-weight: 700;
  }
  .unit-pill {
    flex: none;
    padding: 0.3vmin 0.9vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.07);
    border: 1px solid rgba(255, 255, 255, 0.1);
    font-size: calc(1.75vmin * var(--font-scale, 1));
    font-weight: 700;
    color: var(--dim);
  }
  .hero-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1.8vmin;
    min-width: 0;
  }
  .clock-main {
    display: flex;
    flex-direction: column;
    align-items: var(--clock-align, flex-start);
    min-width: 0;
    flex: 1;
  }
  .colon {
    display: inline-block;
    margin: 0 0.02em;
    opacity: 0.78;
  }
  .sec-track {
    width: min(100%, 22vmin);
    height: 0.35vmin;
    margin-top: 1vmin;
    border-radius: 99px;
    background: var(--line);
    overflow: hidden;
  }
  .sec-track i {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: var(--accent);
    opacity: 0.75;
    transition: width 0.35s linear;
  }
  .time {
    font-size: calc(var(--clock-size, 17vmin) * var(--font-scale, 1));
    font-weight: var(--clock-weight, 500);
    color: var(--clock-color, inherit);
    font-family: var(--clock-font, inherit);
    line-height: 0.94;
    letter-spacing: -0.04em;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .secs {
    font-size: 0.3em;
    color: var(--mute);
    margin-left: 0.24em;
    letter-spacing: 0;
    font-weight: 600;
  }
  .secs.super {
    vertical-align: super;
    font-size: 0.26em;
    font-weight: 450;
    color: var(--dim);
    margin-left: 0.14em;
  }
  .date {
    margin-top: 0.9vmin;
    font-size: calc(2.65vmin * var(--font-scale, 1));
    letter-spacing: -0.015em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
    font-weight: 550;
    color: var(--dim);
  }
  .date::first-letter {
    text-transform: uppercase;
  }

  /* Unified Weather Sub-Card */
  .weather-pill {
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    text-align: right;
    padding: 1.3vmin 1.8vmin;
    border-radius: 2.2vmin;
    background: linear-gradient(145deg, rgba(56, 189, 248, 0.1) 0%, rgba(255, 255, 255, 0.04) 100%);
    border: 1px solid rgba(255, 255, 255, 0.09);
    min-width: 18vmin;
    max-width: 46%;
  }
  .wp-top {
    display: flex;
    align-items: center;
    gap: 0.9vmin;
  }
  .w-ico {
    width: 4.8vmin;
    height: 4.8vmin;
    flex: none;
    display: block;
  }
  .w-ico svg,
  .h-ico svg {
    width: 100%;
    height: 100%;
    display: block;
  }
  .w-temp {
    font-size: calc(5.2vmin * var(--font-scale, 1));
    font-weight: 400;
    letter-spacing: -0.03em;
    line-height: 1;
    color: var(--text);
  }
  .wp-cond {
    margin-top: 0.45vmin;
    font-size: calc(2.05vmin * var(--font-scale, 1));
    font-weight: 600;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }
  .wp-sub {
    margin-top: 0.25vmin;
    font-size: calc(1.75vmin * var(--font-scale, 1));
    color: var(--dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }
  .w-na {
    font-size: calc(1.9vmin * var(--font-scale, 1));
    color: var(--mute);
  }

  /* Compact 4-slot Hourly Forecast Strip */
  .hourly-strip {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0.8vmin;
    padding: 1vmin 1.2vmin;
    border-radius: 1.8vmin;
    background: rgba(255, 255, 255, 0.035);
    border: 1px solid rgba(255, 255, 255, 0.06);
  }
  .h-item {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.65vmin;
    min-width: 0;
  }
  .h-time {
    font-size: calc(1.7vmin * var(--font-scale, 1));
    color: var(--dim);
    white-space: nowrap;
  }
  .h-ico {
    width: 2.5vmin;
    height: 2.5vmin;
    flex: none;
    display: block;
  }
  .h-temp {
    font-size: calc(1.95vmin * var(--font-scale, 1));
    font-weight: 650;
    color: var(--text);
  }

  /* World Clocks Bar */
  .world-bar {
    display: flex;
    align-items: center;
    gap: 1vmin;
    min-width: 0;
    padding-top: 0.8vmin;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
  }
  .wc-globe {
    color: var(--accent);
    display: grid;
    place-items: center;
    flex: none;
    opacity: 0.85;
  }
  .wc-list {
    display: flex;
    align-items: center;
    gap: 0.8vmin;
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .wc-list::-webkit-scrollbar {
    display: none;
  }
  .wc-chip {
    display: inline-flex;
    align-items: center;
    gap: 0.6vmin;
    padding: 0.45vmin 1.15vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.055);
    border: 1px solid rgba(255, 255, 255, 0.08);
    font-size: calc(1.85vmin * var(--font-scale, 1));
    white-space: nowrap;
    flex: none;
  }
  .wc-phase {
    width: 0.85vmin;
    height: 0.85vmin;
    border-radius: 50%;
    background: #818cf8;
    flex: none;
  }
  .wc-phase.day {
    background: #fbbf24;
    box-shadow: 0 0 0.6vmin rgba(251, 191, 36, 0.6);
  }
  .wc-city {
    color: var(--dim);
    font-weight: 700;
    letter-spacing: 0.03em;
  }
  .wc-time {
    color: var(--text);
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .big {
    align-items: var(--clock-align, center);
    background: none;
    border-color: transparent;
  }
  .big .time {
    font-size: calc(var(--clock-size, 40vmin) * var(--font-scale, 1));
  }
  .big .date {
    font-size: calc(5vmin * var(--font-scale, 1));
    margin-top: 4vmin;
  }
</style>
