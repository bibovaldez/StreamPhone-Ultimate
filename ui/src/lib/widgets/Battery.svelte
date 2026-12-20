<script lang="ts">
  import { BatteryCharging, BatteryFull, BatteryLow, BatteryMedium, Plug, Zap } from '@lucide/svelte';
  import { alerts } from '../alerts.svelte';
  import { conn } from '../conn.svelte';
  import type { SystemStats, WidgetDef } from '../types';

  let { def: _def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.stats'));

  const stats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  const bat = $derived(stats?.battery ?? null);

  $effect(() => {
    if (!bat || bat.charging || bat.acConnected) return;
    if (bat.percent <= alerts.prefs.batteryLowThreshold) {
      alerts.push({
        title: `Low Laptop Battery (${bat.percent}%)`,
        body: 'Connect your Windows PC charger soon.',
        level: 'warn',
        source: 'Battery',
        key: 'battery-low',
        cooldownMs: 120_000,
      });
    }
  });

  function formatRemaining(secs?: number | null) {
    if (!secs || secs <= 0) return 'Calculating…';
    const h = Math.floor(secs / 3600);
    const m = Math.floor((secs % 3600) / 60);
    return h > 0 ? `${h}h ${m}m left` : `${m}m left`;
  }

  const barColor = $derived(
    !bat ? 'var(--mute)' : bat.charging ? 'var(--ok)' : bat.percent <= 20 ? 'var(--bad)' : bat.percent <= 45 ? 'var(--warn)' : 'var(--ok)',
  );
</script>

<div class="card bat">
  <div class="label">Battery</div>
  {#if bat}
    <div class="main">
      <div class="ico" style="color:{barColor}">
        {#if bat.charging}
          <BatteryCharging size="7.5vmin" />
        {:else if bat.percent <= 20}
          <BatteryLow size="7.5vmin" />
        {:else if bat.percent <= 65}
          <BatteryMedium size="7.5vmin" />
        {:else}
          <BatteryFull size="7.5vmin" />
        {/if}
      </div>
      <div class="pct">{bat.percent}<small>%</small></div>
    </div>

    <div class="meter">
      <i style="width:{bat.percent}%;background:{barColor}"></i>
    </div>

    <div class="meta">
      <span class="pill" class:charging={bat.charging}>
        {#if bat.charging}
          <Zap size="2.2vmin" /> Charging
        {:else if bat.acConnected}
          <Plug size="2.2vmin" /> AC Power
        {:else}
          On Battery
        {/if}
      </span>
      <span class="rem">
        {#if bat.charging}
          Plugged in
        {:else}
          {formatRemaining(bat.remainingSecs)}
        {/if}
      </span>
    </div>
  {:else if stats}
    <div class="desktop">
      <Plug size="6vmin" />
      <div class="d-title">AC / Desktop Power</div>
      <div class="d-sub">No internal battery detected</div>
    </div>
  {:else}
    <div class="dim">Reading power status…</div>
  {/if}
</div>

<style>
  .bat {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }
  .main {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 1vmin 0;
  }
  .pct {
    font-size: 8.5vmin;
    font-weight: 750;
    letter-spacing: -0.04em;
    line-height: 1;
  }
  .pct small {
    font-size: 0.45em;
    color: var(--dim);
    margin-left: 0.1em;
  }
  .meter {
    height: 1.6vmin;
    border-radius: 99px;
    background: var(--card-hi);
    overflow: hidden;
  }
  .meter i {
    display: block;
    height: 100%;
    border-radius: 99px;
    transition: width 0.5s ease;
  }
  .meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1vmin;
    margin-top: 1.4vmin;
    font-size: 2.3vmin;
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    padding: 0.45vmin 1.2vmin;
    border-radius: 99px;
    background: var(--card-hi);
    font-weight: 700;
    color: var(--dim);
  }
  .pill.charging {
    color: var(--ok);
  }
  .rem {
    color: var(--dim);
    font-weight: 600;
    white-space: nowrap;
  }
  .desktop {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.8vmin;
    color: var(--dim);
    text-align: center;
  }
  .d-title {
    font-size: 3vmin;
    font-weight: 700;
    color: var(--text);
  }
  .d-sub {
    font-size: 2.2vmin;
    color: var(--mute);
  }
</style>
