<script lang="ts">
  import { BatteryCharging, Battery, Zap } from '@lucide/svelte';
  import { conn } from '../conn.svelte';
  import { date as formatDate } from '../i18n.svelte';
  import { t } from '../strings';
  import type { AiSessions, SystemStats, WeatherStats, WidgetDef } from '../types';

  let { def, grid = { cols: 12, rows: 6 } }: { def: WidgetDef; grid?: { cols: number; rows: number } } = $props();
  // Sizes in 12 × 6 units, whatever grid the page uses.
  const w = $derived((def.w * 12) / grid.cols);
  const h = $derived((def.h * 6) / grid.rows);

  const showStrip = $derived(def.config?.statusStrip === true);
  const showWeather = $derived(def.config?.weather === true);
  const frameless = $derived(def.config?.frameless === true);
  const isNook = $derived(def.config?.variant === 'nookdeck');
  const phoneboxMode = $derived(!isNook && (showStrip || showWeather));
  const useF = $derived(def.config?.unit === 'f');
  const timezone = $derived((def.config?.timezone as string | undefined) || undefined);
  const clockLabel = $derived((def.config?.label as string | undefined) || (timezone ? timezone.split('/').pop()?.replace(/_/g, ' ').toUpperCase() : 'CLOCK'));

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

  const big = $derived(!phoneboxMode && !isNook && h >= 5);
  const two = (n: number) => String(n).padStart(2, '0');
  const half = $derived(def.config?.format === '12h');
  const zoned = $derived.by(() => {
    if (!timezone) {
      return { h: now.getHours(), m: now.getMinutes(), s: now.getSeconds() };
    }
    try {
      const parts = new Intl.DateTimeFormat('en-GB', {
        timeZone: timezone,
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        hour12: false,
      }).formatToParts(now);
      const get = (type: string) => Number(parts.find((p) => p.type === type)?.value ?? 0);
      return { h: get('hour') % 24, m: get('minute'), s: get('second') };
    } catch {
      return { h: now.getHours(), m: now.getMinutes(), s: now.getSeconds() };
    }
  });
  const hours = $derived(half ? String(zoned.h % 12 || 12) : two(zoned.h));
  const minutes = $derived(two(zoned.m));
  const showDate = $derived(!isNook && def.config?.date !== false);
  const secProgress = $derived(((zoned.s + 1) / 60) * 100);

  const look = $derived.by(() => {
    const c = def.config ?? {};
    const css: string[] = [];
    const defaultSize = isNook
      ? Math.min(13.5, h * 5.2, w * 2.8)
      : phoneboxMode
        ? Math.min(18.5, h * 4.2, w * 3.2)
        : Math.min(40, w * 4.2, h * 7.5);
    css.push(`--clock-size:${c.size ?? defaultSize}vmin`);
    if (c.weight) css.push(`--clock-weight:${c.weight}`);
    else if (isNook) css.push('--clock-weight:250');
    else if (phoneboxMode) css.push('--clock-weight:350');
    if (c.color) css.push(`--clock-color:${c.color}`);
    if (c.font) css.push(`--clock-font:${c.font}`);
    if (c.align) css.push(`--clock-align:${c.align === 'center' ? 'center' : c.align === 'right' ? 'flex-end' : 'flex-start'}`);
    return css.join(';');
  });

  const secs = $derived(two(zoned.s));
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
    const val = useF ? (c * 9) / 5 + 32 : c;
    return String(Math.round(val));
  }
</script>

<div class="card clock" class:big class:frameless class:phonebox={phoneboxMode} class:nook={isNook} style={look}>
  {#if showStrip}
    <div class="strip">
      <span class="s-dot" aria-hidden="true"></span>
      <span class="s-host">{hostLabel} · {connKind}</span>

      {#if stats?.battery}
        <span class="s-sep" aria-hidden="true">·</span>
        <span class="s-bat">
          {#if stats.battery.charging}
            <BatteryCharging size="2vmin" />
          {:else}
            <Battery size="2vmin" />
          {/if}
          <span>{stats.battery.percent}%</span>
          {#if stats.battery.charging || stats.battery.acConnected}
            <span class="s-bolt" aria-hidden="true"><Zap size="1.8vmin" fill="currentColor" /></span>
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
  {/if}

  <div class="clock-main">
    <div class="time">
      {hours}<span class="colon">:</span>{minutes}{#if def.config?.seconds !== false}<span class="secs" class:super={phoneboxMode || isNook}>{secs}</span>{/if}{#if half}<span
          class="secs"
          class:super={phoneboxMode || isNook}>{zoned.h < 12 ? 'AM' : 'PM'}</span
        >{/if}
    </div>
    {#if isNook}
      <div class="nook-label">{clockLabel}</div>
    {/if}
    {#if showDate}
      <div class="date dim">{dateStr}</div>
    {/if}
    {#if !big && !isNook && def.config?.seconds !== false}
      <div class="sec-track" aria-hidden="true"><i style="width:{secProgress}%"></i></div>
    {/if}
  </div>

  {#if showWeather}
    <div class="weather-row">
      {#if weather?.available && weather.tempC != null}
        <div class="w-ico" aria-hidden="true">
          {#if weather.icon === 'sun'}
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
          {:else if weather.icon === 'partly-cloudy'}
            <svg viewBox="0 0 36 36">
              <circle cx="14" cy="14" r="7" fill="#fbbf24" />
              <path
                d="M12 27h14.5a5.5 5.5 0 0 0 .7-10.95A7.5 7.5 0 0 0 12.6 14.5a5.8 5.8 0 0 0-.6 12.5z"
                fill="#e2e8f0"
              />
            </svg>
          {:else if weather.icon === 'rain'}
            <svg viewBox="0 0 36 36">
              <path
                d="M10 23h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 11.4a5.5 5.5 0 0 0-3 11.6z"
                fill="#cbd5e1"
              />
              <line x1="13" y1="26" x2="11.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
              <line x1="19" y1="26" x2="17.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
              <line x1="25" y1="26" x2="23.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
            </svg>
          {:else if weather.icon === 'storm'}
            <svg viewBox="0 0 36 36">
              <path
                d="M10 22h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 10.4a5.5 5.5 0 0 0-3 11.6z"
                fill="#94a3b8"
              />
              <polygon points="19,21 15,27 18.5,27 16.5,33 23,25.5 19.5,25.5" fill="#fbbf24" />
            </svg>
          {:else if weather.icon === 'snow'}
            <svg viewBox="0 0 36 36">
              <path
                d="M10 23h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 11.4a5.5 5.5 0 0 0-3 11.6z"
                fill="#cbd5e1"
              />
              <circle cx="13" cy="28" r="1.6" fill="#bae6fd" />
              <circle cx="19" cy="29.5" r="1.6" fill="#bae6fd" />
              <circle cx="25" cy="28" r="1.6" fill="#bae6fd" />
            </svg>
          {:else if weather.icon === 'fog'}
            <svg viewBox="0 0 36 36">
              <path
                d="M10 20h16a4.5 4.5 0 0 0 .5-8.97A6.5 6.5 0 0 0 13.5 9.8a5 5 0 0 0-3.5 10.2z"
                fill="#cbd5e1"
              />
              <line x1="8" y1="24.5" x2="28" y2="24.5" stroke="#94a3b8" stroke-width="2" stroke-linecap="round" />
              <line x1="11" y1="29" x2="25" y2="29" stroke="#94a3b8" stroke-width="2" stroke-linecap="round" />
            </svg>
          {:else}
            <svg viewBox="0 0 36 36">
              <path
                d="M10 25h16a5.5 5.5 0 0 0 .7-10.95A7.5 7.5 0 0 0 12.6 12.5a5.8 5.8 0 0 0-.6 12.5z"
                fill="#cbd5e1"
              />
            </svg>
          {/if}
        </div>
        <div class="w-temp">{fmtTemp(weather.tempC)}°</div>
        <div class="w-info">
          <div class="w-cond">
            {weather.condition}{#if weather.city} · {weather.city}{/if}
          </div>
          <div class="w-sub">
            {#if weather.highC != null && weather.lowC != null}
              ↑{fmtTemp(weather.highC)}° ↓{fmtTemp(weather.lowC)}°
            {/if}
            {#if weather.feelsLikeC != null}
              {#if weather.highC != null && weather.lowC != null} · {/if}{t('Pocitově {temp}°', { temp: fmtTemp(weather.feelsLikeC) })}
            {/if}
          </div>
        </div>
      {:else if weather}
        <div class="w-na">{t('Počasí nedostupné')}</div>
      {:else}
        <div class="w-na">{t('Načítám počasí…')}</div>
      {/if}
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
  .clock.phonebox {
    justify-content: space-between;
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
  .strip {
    display: flex;
    align-items: center;
    flex-wrap: nowrap;
    max-width: 100%;
    overflow: hidden;
    font-size: calc(2.35vmin * var(--font-scale, 1));
    font-weight: 550;
    letter-spacing: -0.005em;
    color: var(--dim);
    white-space: nowrap;
  }
  .s-dot {
    width: 1.3vmin;
    height: 1.3vmin;
    border-radius: 50%;
    background: var(--ok);
    box-shadow: 0 0 0.8vmin var(--ok);
    flex: none;
    margin-right: 0.9vmin;
  }
  .s-host {
    color: var(--text);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .s-sep {
    margin: 0 0.7vmin;
    color: var(--mute);
    flex: none;
  }
  .s-bat {
    display: inline-flex;
    align-items: center;
    flex: none;
  }
  .s-bat span {
    margin-left: 0.45vmin;
  }
  .s-bolt {
    color: var(--warn);
    display: inline-flex;
    align-items: center;
    margin-left: 0.25vmin;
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
  .clock-main {
    display: flex;
    flex-direction: column;
    align-items: var(--clock-align, flex-start);
    min-width: 0;
    width: 100%;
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
    line-height: 0.92;
    letter-spacing: -0.04em;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .secs {
    font-size: 0.3em;
    color: var(--mute);
    margin-left: 0.28em;
    letter-spacing: 0;
    font-weight: 600;
  }
  .secs.super {
    vertical-align: super;
    font-size: 0.26em;
    font-weight: 400;
    color: var(--dim);
    margin-left: 0.16em;
  }
  .date {
    margin-top: calc(var(--clock-size, 17vmin) * 0.12);
    font-size: calc(var(--clock-size, 17vmin) * 0.2 * var(--font-scale, 1));
    letter-spacing: -0.015em;
    white-space: nowrap;
    font-weight: 600;
  }
  .phonebox .date {
    margin-top: 1.1vmin;
    font-size: calc(3.45vmin * var(--font-scale, 1));
    font-weight: 500;
    color: var(--text);
    opacity: 0.84;
    letter-spacing: -0.015em;
  }
  .date::first-letter {
    text-transform: uppercase;
  }
  .weather-row {
    display: flex;
    align-items: center;
    min-width: 0;
    max-width: 100%;
  }
  .w-ico {
    width: 6.6vmin;
    height: 6.6vmin;
    flex: none;
    margin-right: 1.4vmin;
  }
  .w-ico svg {
    width: 100%;
    height: 100%;
    display: block;
  }
  .w-temp {
    font-size: calc(6.2vmin * var(--font-scale, 1));
    font-weight: 350;
    letter-spacing: -0.03em;
    line-height: 1;
    margin-right: 1.6vmin;
    flex: none;
    font-variant-numeric: tabular-nums;
  }
  .w-info {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .w-cond {
    font-size: calc(2.65vmin * var(--font-scale, 1));
    font-weight: 600;
    letter-spacing: -0.01em;
    line-height: 1.2;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .w-sub {
    font-size: calc(2.25vmin * var(--font-scale, 1));
    color: var(--dim);
    line-height: 1.25;
    margin-top: 0.25vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .w-na {
    font-size: calc(2.25vmin * var(--font-scale, 1));
    color: var(--mute);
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
