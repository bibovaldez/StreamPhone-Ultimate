<script lang="ts">
  import { Bell, BellOff, X } from '@lucide/svelte';
  import { alerts } from '../alerts.svelte';
  import { buzz, conn } from '../conn.svelte';
  import { number } from '../i18n.svelte';
  import Sparkline from '../Sparkline.svelte';
  import type { ProcessRow, SystemStats, WidgetDef } from '../types';

  let { def, grid = { cols: 12, rows: 6 } }: { def: WidgetDef; grid?: { cols: number; rows: number } } = $props();

  $effect(() => conn.subscribe('system.stats'));

  const stats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  const isNook = $derived(def.config?.variant === 'nookdeck');
  // Persisted globally in alerts.prefs (localStorage) so muting stays active across page switches and sibling widgets.
  const alertsOn = $derived(def.config?.alerts !== false && alerts.prefs.metricsAlertsEnabled);

  // Tap CPU card to inspect live top processes (NookDeck-style drill-down modal).
  let showProcesses = $state(false);
  $effect(() => {
    if (!showProcesses) return;
    return conn.subscribe('system.processes');
  });
  const procRows = $derived((conn.data['system.processes'] as ProcessRow[] | undefined) ?? []);

  function openProcesses() {
    buzz();
    showProcesses = true;
  }

  function seriesDelta(arr: number[]): number | null {
    if (arr.length < 4) return null;
    const prev = arr[Math.max(0, arr.length - 6)];
    const curr = arr[arr.length - 1];
    if (!Number.isFinite(prev) || !Number.isFinite(curr)) return null;
    return curr - prev;
  }

  const cpuDelta = $derived(seriesDelta(stats?.history?.cpu ?? []));
  const ramDeltaGb = $derived.by(() => {
    if (!stats || stats.memTotal <= 0) return null;
    const dPct = seriesDelta(stats.history?.ram ?? []);
    if (dPct == null) return null;
    return (dPct / 100) * (stats.memTotal / 1073741824);
  });
  const gpuDelta = $derived(seriesDelta(stats?.history?.gpu ?? []));

  function toggleAlerts() {
    buzz();
    alerts.updatePrefs({ metricsAlertsEnabled: !alerts.prefs.metricsAlertsEnabled });
  }

  const w = $derived((def.w * 12) / grid.cols);
  const h = $derived((def.h * 6) / grid.rows);

  const layout = $derived.by<'row' | 'quad'>(() => {
    const cfg = def.config?.layout;
    if (cfg === 'row' || cfg === 'quad') return cfg;
    return w >= 8 && h <= 3 ? 'row' : 'quad';
  });

  const showSparklines = $derived(def.config?.sparklines !== false);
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

  const gb = (bytes: number, digits = 1) => number(bytes / 1073741824, digits);

  function rateParts(bytesPerSec: number): { val: string; unit: string } {
    const kb = Math.max(0, bytesPerSec) / 1024;
    if (kb < 1000) return { val: String(Math.round(kb)), unit: 'KB/s' };
    const mb = kb / 1024;
    if (mb < 1000) return { val: number(mb, 1), unit: 'MB/s' };
    return { val: number(mb / 1024, 2), unit: 'GB/s' };
  }

  function loadColor(pct: number, base: string): string {
    if (pct >= 90) return 'var(--bad)';
    if (pct >= 75) return 'var(--warn)';
    return base;
  }

  function rate(bytesPerSec: number): string {
    const p = rateParts(bytesPerSec);
    return `${p.val} ${p.unit}`;
  }

  const cpuSeries = $derived(stats?.history?.cpu?.length ? stats.history.cpu : stats ? [stats.cpu] : []);
  const gpuSeries = $derived(
    stats?.history?.gpu?.length
      ? stats.history.gpu
      : stats?.gpu?.usagePct != null
        ? [stats.gpu.usagePct]
        : [],
  );
  const ramSeries = $derived(stats?.history?.ram?.length ? stats.history.ram : stats ? [memPct] : []);
  const netSeries = $derived(stats?.history?.netRx?.length ? stats.history.netRx : stats ? [stats.netRx] : []);

  const gpuSub = $derived.by(() => {
    const g = stats?.gpu;
    if (!g) return 'Sensor unavailable';
    const parts: string[] = [];
    if (g.tempC != null) parts.push(`${Math.round(g.tempC)}°C`);
    if (g.powerW != null) parts.push(`${Math.round(g.powerW)} W`);
    if (parts.length === 0 && g.memUsedMb != null && g.memTotalMb != null) {
      parts.push(`${number(g.memUsedMb / 1024, 1)}/${number(g.memTotalMb / 1024, 1)} GB`);
    }
    return parts.length > 0 ? parts.join(' · ') : g.name || 'Active';
  });

  const netPrimary = $derived(stats ? rateParts(stats.netRx) : { val: '0', unit: 'KB/s' });
  const netSub = $derived.by(() => {
    if (!stats) return '';
    if (stats.netConnected === false) return 'Offline';
    const up = `↑ ${rate(stats.netTx)}`;
    return stats.netLatencyMs != null ? `${up} · ${Math.round(stats.netLatencyMs)} ms` : up;
  });
</script>

{#if layout === 'row'}
  <div class="metrics row" class:nook={isNook}>
    {#if !isNook}
      <button
        class="bell row-bell"
        class:muted={!alertsOn}
        aria-label={alertsOn ? 'Mute metric alerts' : 'Unmute metric alerts'}
        title={alertsOn ? 'Metric alerts ON (tap to mute)' : 'Metric alerts muted (tap to enable)'}
        onclick={toggleAlerts}
      >
        {#if alertsOn}<Bell size="2vmin" />{:else}<BellOff size="2vmin" />{/if}
      </button>
    {/if}

    {#if stats}
      <!-- CPU (tap for process list) -->
      <button type="button" class="box row-box cpu-tap" onclick={openProcesses}>
        <div class="b-top">
          <div class="b-head" style="color:#2dd4bf">CPU</div>
          <div class="b-val-row">
            <div class="b-val" style="color:{loadColor(stats.cpu, 'var(--text)')}">{Math.round(stats.cpu)}<small>%</small></div>
            {#if isNook && cpuDelta != null && Math.abs(Math.round(cpuDelta)) >= 1}
              <span class="delta-pill">{cpuDelta >= 0 ? '↑' : '↓'} {cpuDelta >= 0 ? '+' : ''}{Math.round(cpuDelta)}%</span>
            {/if}
          </div>
          {#if !isNook}
            <div class="b-sub">{stats.cpuTempC != null ? `${Math.round(stats.cpuTempC)}°C` : 'Temp N/A'}</div>
          {/if}
        </div>
        {#if showSparklines}
          <div class="spark-wrap">
            <Sparkline data={cpuSeries} color={loadColor(stats.cpu, '#2dd4bf')} max={100} showGrid={!isNook} showDot={true} id="{def.id}-cpu" />
          </div>
        {/if}
      </button>

      <!-- RAM -->
      {#if isNook}
        <div class="box row-box">
          <div class="b-top">
            <div class="b-head" style="color:#60a5fa">RAM</div>
            <div class="b-val-row">
              <div class="b-val" style="color:{loadColor(memPct, 'var(--text)')}">{gb(stats.memUsed)}<small>GB</small></div>
              {#if ramDeltaGb != null && Math.abs(ramDeltaGb) >= 0.05}
                <span class="delta-pill">{ramDeltaGb >= 0 ? '↑' : '↓'} {ramDeltaGb >= 0 ? '+' : ''}{number(ramDeltaGb, 1)} GB</span>
              {/if}
            </div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap">
              <Sparkline data={ramSeries} color={loadColor(memPct, '#60a5fa')} max={100} showGrid={false} id="{def.id}-ram" />
            </div>
          {/if}
        </div>

        <!-- NETWORK -->
        <div class="box row-box">
          <div class="b-top">
            <div class="b-head" style="color:#f59e0b">NETWORK</div>
            <div class="b-val-row">
              <div class="b-val">{netPrimary.val}<small>{netPrimary.unit}</small></div>
            </div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap">
              <Sparkline data={netSeries} color="#f59e0b" showGrid={false} id="{def.id}-net" />
            </div>
          {/if}
        </div>

        <!-- GPU / SYSTEM LOAD (bar chart sparkline like NookDeck) -->
        <div class="box row-box">
          <div class="b-top">
            <div class="b-head" style="color:#34d399">{stats.gpu ? 'GPU LOAD' : 'SYSTEM LOAD'}</div>
            <div class="b-val-row">
              {#if stats.gpu && stats.gpu.usagePct != null}
                <div class="b-val">{Math.round(stats.gpu.usagePct)}<small>%</small></div>
                {#if gpuDelta != null && Math.abs(Math.round(gpuDelta)) >= 1}
                  <span class="delta-pill">{gpuDelta >= 0 ? '↑' : '↓'} {gpuDelta >= 0 ? '+' : ''}{Math.round(gpuDelta)}%</span>
                {/if}
              {:else}
                <div class="b-val">{number(stats.cpu / 25, 2)}</div>
                {#if cpuDelta != null}
                  <span class="delta-pill">{cpuDelta >= 0 ? '↑' : '↓'} {cpuDelta >= 0 ? '+' : ''}{number(cpuDelta / 25, 2)}</span>
                {/if}
              {/if}
            </div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap">
              <Sparkline
                data={gpuSeries.length > 1 ? gpuSeries : cpuSeries}
                color="#34d399"
                max={100}
                mode="bars"
                id="{def.id}-load"
              />
            </div>
          {/if}
        </div>
      {:else}
        <!-- GPU -->
        <div class="box row-box">
          <div class="b-top">
            <div class="b-head" style="color:#84cc16">GPU</div>
            {#if stats.gpu}
              <div class="b-val" style="color:{loadColor(stats.gpu.usagePct ?? 0, 'var(--text)')}">
                {stats.gpu.usagePct != null ? Math.round(stats.gpu.usagePct) : '—'}<small>%</small>
              </div>
            {:else}
              <div class="b-val na">N/A</div>
            {/if}
            <div class="b-sub">{gpuSub}</div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap">
              <Sparkline data={gpuSeries} color="#84cc16" max={100} showGrid id="{def.id}-gpu" />
            </div>
          {/if}
        </div>

        <!-- RAM -->
        <div class="box row-box">
          <div class="b-top">
            <div class="b-head" style="color:#818cf8">RAM</div>
            <div class="b-val" style="color:{loadColor(memPct, 'var(--text)')}">{gb(stats.memUsed)}<small>GB</small></div>
            <div class="b-sub">{Math.round(memPct)}% · / {gb(stats.memTotal, 0)} GB</div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap">
              <Sparkline data={ramSeries} color={loadColor(memPct, '#818cf8')} max={100} showGrid id="{def.id}-ram" />
            </div>
          {/if}
        </div>

        <!-- NETWORK -->
        <div class="box row-box">
          <div class="b-top">
            <div class="b-head" style="color:#f59e0b">NETWORK</div>
            <div class="b-val">{netPrimary.val}<small>{netPrimary.unit}</small></div>
            <div class="b-sub">{netSub}</div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap">
              <Sparkline data={netSeries} color="#f59e0b" showGrid id="{def.id}-net" />
            </div>
          {/if}
        </div>
      {/if}
    {:else}
      {#each ['CPU', 'RAM', 'NETWORK', 'SYSTEM LOAD'] as title}
        <div class="box row-box">
          <div class="b-head">{title}</div>
          <div class="dim loading-txt">…</div>
        </div>
      {/each}
    {/if}
  </div>
{:else}
  <div class="card metrics quad-wrap">
    <div class="head">
      <span class="label">CPU · GPU · RAM · NETWORK</span>
      <button
        class="bell"
        class:muted={!alertsOn}
        aria-label={alertsOn ? 'Mute metric alerts' : 'Unmute metric alerts'}
        title={alertsOn ? 'Metric alerts ON (tap to mute)' : 'Metric alerts muted (tap to enable)'}
        onclick={toggleAlerts}
      >
        {#if alertsOn}<Bell size="2.2vmin" />{:else}<BellOff size="2.2vmin" />{/if}
      </button>
    </div>

    {#if stats}
      <div class="quad">
        <!-- CPU -->
        <div class="box quad-box">
          <div class="b-top">
            <div class="b-head" style="color:#2dd4bf">CPU</div>
            <div class="b-val" style="color:{loadColor(stats.cpu, 'var(--text)')}">{Math.round(stats.cpu)}<small>%</small></div>
            <div class="b-sub">{stats.cpuTempC != null ? `${Math.round(stats.cpuTempC)}°C` : 'Temp N/A'}</div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap quad-spark">
              <Sparkline data={cpuSeries} color={loadColor(stats.cpu, '#2dd4bf')} max={100} showGrid id="{def.id}-q-cpu" />
            </div>
          {/if}
        </div>

        <!-- GPU -->
        <div class="box quad-box">
          <div class="b-top">
            <div class="b-head" style="color:#84cc16">GPU</div>
            {#if stats.gpu}
              <div class="b-val" style="color:{loadColor(stats.gpu.usagePct ?? 0, 'var(--text)')}">
                {stats.gpu.usagePct != null ? Math.round(stats.gpu.usagePct) : '—'}<small>%</small>
              </div>
            {:else}
              <div class="b-val na">N/A</div>
            {/if}
            <div class="b-sub">{gpuSub}</div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap quad-spark">
              <Sparkline data={gpuSeries} color="#84cc16" max={100} showGrid id="{def.id}-q-gpu" />
            </div>
          {/if}
        </div>

        <!-- RAM -->
        <div class="box quad-box">
          <div class="b-top">
            <div class="b-head" style="color:#818cf8">RAM</div>
            <div class="b-val" style="color:{loadColor(memPct, 'var(--text)')}">{gb(stats.memUsed)}<small>GB</small></div>
            <div class="b-sub">{Math.round(memPct)}% · / {gb(stats.memTotal, 0)} GB</div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap quad-spark">
              <Sparkline data={ramSeries} color={loadColor(memPct, '#818cf8')} max={100} showGrid id="{def.id}-q-ram" />
            </div>
          {/if}
        </div>

        <!-- NETWORK -->
        <div class="box quad-box">
          <div class="b-top">
            <div class="b-head" style="color:#f59e0b">NETWORK</div>
            <div class="b-val">{netPrimary.val}<small>{netPrimary.unit}</small></div>
            <div class="b-sub">{netSub}</div>
          </div>
          {#if showSparklines}
            <div class="spark-wrap quad-spark">
              <Sparkline data={netSeries} color="#f59e0b" showGrid id="{def.id}-q-net" />
            </div>
          {/if}
        </div>
      </div>
    {:else}
      <div class="dim">Loading metrics…</div>
    {/if}
  </div>
{/if}

{#if showProcesses}
  <!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
  <div class="proc-backdrop" onclick={() => (showProcesses = false)}>
    <!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
    <div class="proc-modal" onclick={(e) => e.stopPropagation()}>
      <div class="pm-head">
        <span>Top Processes</span>
        <button class="pm-close" onclick={() => (showProcesses = false)} aria-label="Close">
          <X size="2.8vmin" />
        </button>
      </div>
      <div class="pm-list">
        {#if procRows.length === 0}
          <div class="dim pm-empty">Loading processes…</div>
        {:else}
          {#each procRows.slice(0, 12) as p (p.name)}
            <div class="pm-row">
              <span class="pm-name">{p.name}</span>
              <span class="pm-cpu">{Math.round(p.cpu)}%</span>
              <span class="pm-mem">{number(p.mem / 1048576, 0)} MB</span>
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .metrics {
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .metrics.row {
    background: none;
    border: 0;
    padding: 0;
    box-shadow: none;
    -webkit-backdrop-filter: none;
    backdrop-filter: none;
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    grid-template-rows: minmax(0, 1fr);
    grid-gap: var(--gap);
    height: 100%;
  }
  @media (orientation: portrait) {
    .metrics.row {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      grid-template-rows: repeat(2, minmax(22vmin, 1fr));
    }
    .quad {
      grid-template-rows: repeat(2, minmax(21vmin, 1fr));
    }
    .spark-wrap,
    .quad-spark {
      height: 7.5vmin;
      min-height: 24px;
    }
  }
  .cpu-tap {
    text-align: left;
    cursor: pointer;
  }
  .b-val-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.8vmin;
    margin-top: 0.5vmin;
  }
  .b-val-row .b-val {
    margin-top: 0;
  }
  .delta-pill {
    padding: 0.35vmin 0.9vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.06);
    color: var(--dim);
    font-size: calc(1.75vmin * var(--font-scale, 1));
    font-weight: 600;
    white-space: nowrap;
    flex: none;
  }
  .proc-backdrop {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: rgba(0, 0, 0, 0.72);
    display: grid;
    place-items: center;
    padding: 4vmin;
  }
  .proc-modal {
    width: min(86vmin, 92vw);
    max-height: 78vh;
    background: #141418;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 3vmin;
    padding: 2.6vmin 3vmin;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .pm-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 3vmin;
    font-weight: 700;
    margin-bottom: 1.8vmin;
  }
  .pm-close {
    width: 4.8vmin;
    height: 4.8vmin;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.08);
    display: grid;
    place-items: center;
  }
  .pm-list {
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.8vmin;
  }
  .pm-row {
    display: grid;
    grid-template-columns: 1fr auto auto;
    gap: 2vmin;
    align-items: center;
    padding: 1.1vmin 1.4vmin;
    border-radius: 1.4vmin;
    background: rgba(255, 255, 255, 0.04);
    font-size: 2.3vmin;
  }
  .pm-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  .pm-cpu {
    color: #2dd4bf;
    font-weight: 700;
  }
  .pm-mem {
    color: var(--dim);
    min-width: 9vmin;
    text-align: right;
  }
  .pm-empty {
    padding: 3vmin;
    text-align: center;
  }
  .metrics.quad-wrap {
    display: flex;
    flex-direction: column;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1vmin;
    flex: none;
  }
  .bell {
    width: 4.4vmin;
    height: 4.4vmin;
    border-radius: 50%;
    background: var(--card-hi);
    color: var(--accent);
    display: grid;
    place-items: center;
    flex: none;
  }
  .bell.muted {
    color: var(--mute);
  }
  .row-bell {
    position: absolute;
    top: 0.9vmin;
    right: 0.9vmin;
    z-index: 3;
    width: 3.6vmin;
    height: 3.6vmin;
    opacity: 0.45;
    transition: opacity 0.2s;
  }
  .row-bell:hover,
  .row-bell:active {
    opacity: 1;
  }
  .quad {
    flex: 1 1 0;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: repeat(2, minmax(0, 1fr));
    grid-gap: 1.2vmin;
  }
  .box {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .row-box {
    padding: 1.6vmin 1.8vmin 1.1vmin;
    border-radius: var(--radius);
    background: var(--edges, none), var(--sheen), var(--card);
    border: var(--line-w, 1px) solid var(--line);
    box-shadow: var(--shadow);
    -webkit-backdrop-filter: var(--card-blur);
    backdrop-filter: var(--card-blur);
  }
  .quad-box {
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 2vmin;
    padding: 1.2vmin 1.5vmin 0.8vmin;
  }
  .b-top {
    min-width: 0;
    flex: 0 0 auto;
  }
  .b-head {
    font-size: calc(2.25vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: 0.07em;
    line-height: 1.1;
    color: var(--dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .b-val {
    font-size: calc(5.5vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: -0.03em;
    line-height: 1.04;
    margin-top: 0.5vmin;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .quad-box .b-val {
    font-size: calc(4.7vmin * var(--font-scale, 1));
  }
  .b-val.na {
    font-size: calc(3.8vmin * var(--font-scale, 1));
    color: var(--mute);
  }
  .b-val small {
    font-size: 0.46em;
    font-weight: 600;
    letter-spacing: 0;
    color: var(--dim);
    margin-left: 0.18em;
  }
  .b-sub {
    font-size: calc(2.3vmin * var(--font-scale, 1));
    font-weight: 500;
    color: var(--dim);
    line-height: 1.2;
    margin-top: 0.35vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .spark-wrap {
    width: 100%;
    height: 36%;
    min-height: 18px;
    flex: 0 0 auto;
    margin-top: 0.4vmin;
  }
  .quad-spark {
    height: 32%;
    min-height: 16px;
  }
  .loading-txt {
    margin: auto 0;
    font-size: 3vmin;
  }
</style>
