<script lang="ts">
  import { ArrowDown, ArrowUp, Bell, BellOff, Cpu, Gauge, MemoryStick, Network } from '@lucide/svelte';
  import { alerts } from '../alerts.svelte';
  import { buzz, conn } from '../conn.svelte';
  import { number } from '../i18n.svelte';
  import type { SystemStats, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.stats'));

  const stats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  let alertsOn = $state(true);

  $effect(() => {
    if (def.config?.alerts === false) alertsOn = false;
  });

  const memPct = $derived(stats && stats.memTotal > 0 ? (stats.memUsed / stats.memTotal) * 100 : 0);

  // Trigger real-time pop-up notifications + phone sound when live metrics cross thresholds.
  $effect(() => {
    if (!stats || !alertsOn) return;
    if (stats.cpu >= alerts.prefs.cpuThreshold) {
      alerts.push({
        title: `High CPU Load (${Math.round(stats.cpu)}%)`,
        body: stats.cpuTempC != null ? `CPU temp: ${Math.round(stats.cpuTempC)}°C` : 'Check Top CPU Applications',
        level: 'bad',
        source: 'CPU/GPU/RAM/Net',
        key: 'metrics-cpu',
        tone: 'alert',
      });
    }
    if (memPct >= alerts.prefs.ramThreshold) {
      alerts.push({
        title: `High RAM Usage (${Math.round(memPct)}%)`,
        body: `${gb(stats.memUsed)} / ${gb(stats.memTotal)} GB in use`,
        level: 'warn',
        source: 'CPU/GPU/RAM/Net',
        key: 'metrics-ram',
        tone: 'alert',
      });
    }
    if (stats.gpu?.tempC != null && stats.gpu.tempC >= alerts.prefs.gpuTempThreshold) {
      alerts.push({
        title: `High GPU Temp (${Math.round(stats.gpu.tempC)}°C)`,
        body: stats.gpu.name,
        level: 'bad',
        source: 'CPU/GPU/RAM/Net',
        key: 'metrics-gpu-temp',
        tone: 'alarm',
      });
    }
    if (stats.netConnected === false) {
      alerts.push({
        title: 'PC Network Disconnected',
        body: 'No active non-loopback network adapter detected.',
        level: 'warn',
        source: 'CPU/GPU/RAM/Net',
        key: 'metrics-net-down',
        cooldownMs: 60_000,
      });
    }
  });

  const gb = (bytes: number) => number(bytes / 1073741824, 1);
  function rate(bytesPerSec: number) {
    const kb = bytesPerSec / 1024;
    if (kb < 1000) return `${Math.round(kb)} kB/s`;
    return `${number(kb / 1024, 1)} MB/s`;
  }
  const colorOf = (pct: number) => (pct > 90 ? 'var(--bad)' : pct > 70 ? 'var(--warn)' : 'var(--accent)');
</script>

<div class="card metrics">
  <div class="head">
    <span class="label">CPU · GPU · RAM · NET</span>
    <button
      class="bell"
      class:muted={!alertsOn}
      aria-label="Toggle metric alerts"
      onclick={() => {
        buzz();
        alertsOn = !alertsOn;
      }}
    >
      {#if alertsOn}<Bell size="2.4vmin" />{:else}<BellOff size="2.4vmin" />{/if}
    </button>
  </div>

  {#if stats}
    <div class="quad">
      <!-- CPU -->
      <div class="box">
        <div class="b-head"><Cpu size="2.4vmin" /> CPU</div>
        <div class="b-val">{Math.round(stats.cpu)}<small>%</small></div>
        <div class="bar"><i style="width:{Math.min(100, stats.cpu)}%;background:{colorOf(stats.cpu)}"></i></div>
        <div class="b-sub">{stats.cpuTempC != null ? `${Math.round(stats.cpuTempC)}°C` : 'Temp N/A'}</div>
      </div>

      <!-- GPU -->
      <div class="box">
        <div class="b-head"><Gauge size="2.4vmin" /> GPU</div>
        {#if stats.gpu}
          <div class="b-val">{stats.gpu.usagePct != null ? Math.round(stats.gpu.usagePct) : '—'}<small>%</small></div>
          <div class="bar"><i style="width:{Math.min(100, stats.gpu.usagePct ?? 0)}%;background:{colorOf(stats.gpu.usagePct ?? 0)}"></i></div>
          <div class="b-sub">
            {stats.gpu.tempC != null ? `${Math.round(stats.gpu.tempC)}°C` : 'Temp N/A'}
            {#if stats.gpu.memUsedMb != null && stats.gpu.memTotalMb != null}
              · {number(stats.gpu.memUsedMb / 1024, 1)}G
            {/if}
          </div>
        {:else}
          <div class="b-val na">N/A</div>
          <div class="bar"><i style="width:0%"></i></div>
          <div class="b-sub">Sensor unavailable</div>
        {/if}
      </div>

      <!-- RAM -->
      <div class="box">
        <div class="b-head"><MemoryStick size="2.4vmin" /> RAM</div>
        <div class="b-val">{Math.round(memPct)}<small>%</small></div>
        <div class="bar"><i style="width:{Math.min(100, memPct)}%;background:{colorOf(memPct)}"></i></div>
        <div class="b-sub">{gb(stats.memUsed)} / {gb(stats.memTotal)} GB</div>
      </div>

      <!-- NETWORK -->
      <div class="box">
        <div class="b-head"><Network size="2.4vmin" /> NET</div>
        <div class="net-lines">
          <span><ArrowDown size="2.4vmin" /> {rate(stats.netRx)}</span>
          <span><ArrowUp size="2.4vmin" /> {rate(stats.netTx)}</span>
        </div>
        <div class="b-sub">{stats.netConnected ? (stats.netName ?? 'Online') : 'Offline'}</div>
      </div>
    </div>
  {:else}
    <div class="dim">Loading metrics…</div>
  {/if}
</div>

<style>
  .metrics {
    display: flex;
    flex-direction: column;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1.2vmin;
  }
  .bell {
    width: 4.8vmin;
    height: 4.8vmin;
    border-radius: 50%;
    background: var(--card-hi);
    color: var(--accent);
    display: grid;
    place-items: center;
  }
  .bell.muted {
    color: var(--mute);
  }
  .quad {
    flex: 1 1 0;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: repeat(2, minmax(0, 1fr));
    gap: 1.2vmin;
  }
  .box {
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 2vmin;
    padding: 1.4vmin 1.6vmin;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    min-width: 0;
  }
  .b-head {
    display: inline-flex;
    align-items: center;
    gap: 0.6vmin;
    font-size: 2.1vmin;
    font-weight: 750;
    color: var(--dim);
    letter-spacing: 0.06em;
  }
  .b-val {
    font-size: 4.6vmin;
    font-weight: 800;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }
  .b-val.na {
    font-size: 3.4vmin;
    color: var(--mute);
  }
  .b-val small {
    font-size: 0.48em;
    color: var(--dim);
    margin-left: 0.15em;
  }
  .bar {
    height: 0.9vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.1);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    border-radius: 99px;
    transition: width 0.5s ease;
  }
  .b-sub {
    font-size: 2vmin;
    color: var(--dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .net-lines {
    display: flex;
    flex-direction: column;
    gap: 0.4vmin;
    font-size: 2.5vmin;
    font-weight: 700;
  }
  .net-lines span {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    white-space: nowrap;
  }
</style>
