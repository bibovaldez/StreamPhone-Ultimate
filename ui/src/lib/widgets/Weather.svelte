<script lang="ts">
  import { CloudOff, MapPin } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import { t } from '../strings';
  import type { WeatherStats, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.weather'));

  const weather = $derived(conn.data['system.weather'] as WeatherStats | undefined);
  let unit = $state<'c' | 'f'>('c');

  $effect(() => {
    unit = def.config?.unit === 'f' ? 'f' : 'c';
  });

  function fmtTemp(c?: number | null): string {
    if (c == null || !Number.isFinite(c)) return '—';
    const val = unit === 'f' ? (c * 9) / 5 + 32 : c;
    return String(Math.round(val));
  }

  function toggleUnit() {
    buzz();
    unit = unit === 'c' ? 'f' : 'c';
  }
</script>

<div class="card weather">
  <div class="head">
    <span class="label">{t('Počasí')}</span>
    <div class="right">
      {#if weather?.city}
        <span class="city"><MapPin size="2vmin" /> <span>{weather.city}</span></span>
      {/if}
      <button class="unit-btn" onclick={toggleUnit}>°{unit.toUpperCase()}</button>
    </div>
  </div>

  {#if weather?.available && weather.tempC != null}
    <div class="main">
      <div class="ico" aria-hidden="true">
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
            <path d="M10 23h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 11.4a5.5 5.5 0 0 0-3 11.6z" fill="#cbd5e1" />
            <line x1="13" y1="26" x2="11.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
            <line x1="19" y1="26" x2="17.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
            <line x1="25" y1="26" x2="23.5" y2="30.5" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" />
          </svg>
        {:else if weather.icon === 'storm'}
          <svg viewBox="0 0 36 36">
            <path d="M10 22h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 10.4a5.5 5.5 0 0 0-3 11.6z" fill="#94a3b8" />
            <polygon points="19,21 15,27 18.5,27 16.5,33 23,25.5 19.5,25.5" fill="#fbbf24" />
          </svg>
        {:else if weather.icon === 'snow'}
          <svg viewBox="0 0 36 36">
            <path d="M10 23h16a5 5 0 0 0 .6-9.96A7 7 0 0 0 13 11.4a5.5 5.5 0 0 0-3 11.6z" fill="#cbd5e1" />
            <circle cx="13" cy="28" r="1.6" fill="#bae6fd" />
            <circle cx="19" cy="29.5" r="1.6" fill="#bae6fd" />
            <circle cx="25" cy="28" r="1.6" fill="#bae6fd" />
          </svg>
        {:else if weather.icon === 'fog'}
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
      </div>

      <div class="temp">{fmtTemp(weather.tempC)}°<small>{unit.toUpperCase()}</small></div>
    </div>

    <div class="cond">{weather.condition}</div>

    <div class="foot">
      <span>
        {#if weather.highC != null && weather.lowC != null}
          ↑ {fmtTemp(weather.highC)}° · ↓ {fmtTemp(weather.lowC)}°
        {/if}
      </span>
      <span>
        {#if weather.feelsLikeC != null}
          {t('Pocitově {temp}°', { temp: fmtTemp(weather.feelsLikeC) })}
        {/if}
      </span>
    </div>
  {:else if weather}
    <div class="empty">
      <CloudOff size="5.2vmin" />
      <div class="e-title">{t('Počasí nedostupné')}</div>
    </div>
  {:else}
    <div class="empty">
      <div class="dim">{t('Načítám počasí…')}</div>
    </div>
  {/if}
</div>

<style>
  .weather {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex: none;
  }
  .right {
    display: flex;
    align-items: center;
    min-width: 0;
  }
  .city {
    display: inline-flex;
    align-items: center;
    font-size: 2.1vmin;
    color: var(--dim);
    margin-right: 0.9vmin;
    min-width: 0;
  }
  .city span {
    margin-left: 0.4vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .unit-btn {
    padding: 0.35vmin 1vmin;
    border-radius: 99px;
    background: var(--card-hi);
    color: var(--dim);
    font-size: 1.9vmin;
    font-weight: 700;
    flex: none;
  }
  .main {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 0.8vmin 0;
  }
  .ico {
    width: 9.5vmin;
    height: 9.5vmin;
    flex: none;
  }
  .ico svg {
    width: 100%;
    height: 100%;
    display: block;
  }
  .temp {
    font-size: 8.5vmin;
    font-weight: 350;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }
  .temp small {
    font-size: 0.36em;
    color: var(--dim);
    font-weight: 600;
    margin-left: 0.12em;
  }
  .cond {
    font-size: 3vmin;
    font-weight: 650;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 2.15vmin;
    color: var(--dim);
    margin-top: 0.6vmin;
    white-space: nowrap;
    overflow: hidden;
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    color: var(--mute);
    text-align: center;
  }
  .e-title {
    margin-top: 0.8vmin;
    font-size: 2.4vmin;
    font-weight: 600;
  }
</style>
