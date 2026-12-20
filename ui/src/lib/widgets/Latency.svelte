<script lang="ts">
  import { Activity } from '@lucide/svelte';
  import { untrack } from 'svelte';
  import { alerts } from '../alerts.svelte';
  import { conn } from '../conn.svelte';
  import type { LatencyStats, WidgetDef } from '../types';

  let { def: _def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.latency'));

  const lat = $derived(conn.data['system.latency'] as LatencyStats | undefined);
  let history = $state<number[]>([]);

  $effect(() => {
    const ms = lat?.pingMs;
    if (ms === undefined) return;
    untrack(() => {
      history = [...history.slice(-29), ms ?? 250];
    });
    if (ms == null) {
      alerts.push({
        title: 'Internet Ping Lost',
        body: `Target ${lat?.host ?? '1.1.1.1'} unreachable`,
        level: 'bad',
        source: 'Latency',
        key: 'ping-offline',
        cooldownMs: 60_000,
      });
    } else if (ms >= alerts.prefs.pingThreshold) {
      alerts.push({
        title: `High Ping (${Math.round(ms)} ms)`,
        body: `Host ${lat?.host ?? '1.1.1.1'} · Jitter ${lat?.jitterMs ?? 0} ms`,
        level: 'warn',
        source: 'Latency',
        key: 'ping-high',
        cooldownMs: 45_000,
      });
    }
  });

  const maxH = $derived(Math.max(80, ...history, 1));
  const points = $derived(
    history.map((v, i) => `${(i / Math.max(1, history.length - 1)) * 100},${30 - (Math.min(v, maxH) / maxH) * 26}`).join(' '),
  );
  const qualityColor = $derived(
    !lat?.online
      ? 'var(--bad)'
      : lat.quality === 'Excellent'
        ? 'var(--ok)'
        : lat.quality === 'Good'
          ? 'var(--accent)'
          : lat.quality === 'Fair'
            ? 'var(--warn)'
            : 'var(--bad)',
  );
</script>

<div class="card lat">
  <div class="head">
    <span class="label"><Activity size="2.4vmin" /> Latency</span>
    {#if lat}
      <span class="qual" style="color:{qualityColor}">{lat.quality}</span>
    {/if}
  </div>

  {#if lat}
    <div class="big">
      {#if lat.pingMs != null}
        <strong>{Math.round(lat.pingMs)}</strong><small>ms</small>
      {:else}
        <strong class="off">OFFLINE</strong>
      {/if}
    </div>

    <svg class="spark" viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true">
      <polyline {points} fill="none" stroke={qualityColor} stroke-width="1.8" stroke-linejoin="round" vector-effect="non-scaling-stroke" />
    </svg>

    <div class="foot">
      <span>Avg {lat.avgMs != null ? `${Math.round(lat.avgMs)}ms` : '—'}</span>
      <span>Jitter {lat.jitterMs != null ? `${Math.round(lat.jitterMs)}ms` : '—'}</span>
      <span>Loss {lat.lossPct}%</span>
    </div>
  {:else}
    <div class="dim">Measuring ping…</div>
  {/if}
</div>

<style>
  .lat {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .label {
    display: inline-flex;
    align-items: center;
    gap: 0.7vmin;
  }
  .qual {
    font-size: 2.2vmin;
    font-weight: 750;
    padding: 0.3vmin 1.1vmin;
    border-radius: 99px;
    background: var(--card-hi);
  }
  .big {
    margin: 0.8vmin 0;
    line-height: 1;
  }
  .big strong {
    font-size: 7.5vmin;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
  }
  .big strong.off {
    font-size: 4.5vmin;
    color: var(--bad);
  }
  .big small {
    font-size: 3vmin;
    color: var(--dim);
    margin-left: 0.6vmin;
    font-weight: 600;
  }
  .spark {
    flex: 1 1 0;
    min-height: 5vmin;
    width: 100%;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    gap: 1vmin;
    font-size: 2.1vmin;
    color: var(--dim);
    font-weight: 600;
    margin-top: 0.8vmin;
  }
</style>
