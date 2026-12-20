<script lang="ts">
  import { number } from '../i18n.svelte';
  import { t } from '../strings';
  import { untrack } from 'svelte';
  import { ArrowDown, ArrowUp, BatteryCharging, Battery, Cpu, HardDrive, Maximize2, X, Wifi, WifiOff } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import type { SystemStats, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.stats'));

  const stats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  let expanded = $state(false);

  // CPU history for the sparkline graph.
  let history = $state<number[]>([]);
  let gpuHistory = $state<number[]>([]);
  $effect(() => {
    const cpu = stats?.cpu;
    if (cpu === undefined) return;
    untrack(() => {
      history = [...history.slice(-59), cpu];
      if (stats?.gpu?.usagePct != null) {
        gpuHistory = [...gpuHistory.slice(-59), stats.gpu.usagePct];
      }
    });
  });

  const line = $derived(
    history.map((v, i) => `${(i / 59) * 100},${30 - (Math.min(v, 100) / 100) * 27}`).join(' '),
  );
  const area = $derived(history.length > 1 ? `0,30 ${line} ${((history.length - 1) / 59) * 100},30` : '');

  const gb = (bytes: number) => number(bytes / 1073741824, 1);

  function rate(bytesPerSec: number) {
    const kb = bytesPerSec / 1024;
    if (kb < 1000) return `${Math.round(kb)} kB/s`;
    return `${number(kb / 1024, 1)} MB/s`;
  }

  function formatUptime(secs?: number) {
    if (!secs) return '—';
    const d = Math.floor(secs / 86400);
    const h = Math.floor((secs % 86400) / 3600);
    const m = Math.floor((secs % 3600) / 60);
    return d > 0 ? `${d}d ${h}h ${m}m` : `${h}h ${m}m`;
  }

  const level = (pct: number) => (pct > 90 ? 'var(--bad)' : pct > 70 ? 'var(--warn)' : 'var(--ok)');
  const memPct = $derived(stats && stats.memTotal > 0 ? (stats.memUsed / stats.memTotal) * 100 : 0);

  // Ring geometry: radius 42 in a 100×100 box.
  const LEN = 2 * Math.PI * 42;
  const dash = (pct: number) => `${(Math.min(100, Math.max(0, pct)) / 100) * LEN} ${LEN}`;
  const graph = $derived(def.config?.graph !== false);
  const currentInterval = $derived(conn.config?.statsIntervalMs ?? 1000);

  function setIntervalMs(ms: number) {
    if (!conn.config) return;
    buzz();
    conn.saveConfig({ ...conn.config, statsIntervalMs: ms });
  }
</script>

<div class="card sys" role="button" tabindex="0" onclick={() => { buzz(); expanded = true; }} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') expanded = true; }}>
  <div class="head">
    <div class="label">{t('Počítač')}</div>
    <div class="badges">
      {#if stats?.battery}
        <span class="pill" class:charging={stats.battery.charging}>
          {#if stats.battery.charging}
            <BatteryCharging size="2.4vmin" />
          {:else}
            <Battery size="2.4vmin" />
          {/if}
          {stats.battery.percent}%
        </span>
      {/if}
      <span class="expand-ico" aria-hidden="true"><Maximize2 size="2.2vmin" /></span>
    </div>
  </div>

  {#if stats}
    <div class="rings">
      <div class="ring">
        <div class="dial">
          <svg viewBox="0 0 100 100" aria-hidden="true">
            <circle class="track" cx="50" cy="50" r="42" />
            <circle class="value" cx="50" cy="50" r="42" style="stroke:{level(stats.cpu)};stroke-dasharray:{dash(stats.cpu)}" />
          </svg>
          <div class="pct">
            <span>{Math.round(stats.cpu)}<small>%</small></span>
            {#if stats.cpuTempC != null}
              <em class="sub">{Math.round(stats.cpuTempC)}°C</em>
            {/if}
          </div>
        </div>
        <div class="name">CPU</div>
      </div>

      <div class="ring">
        <div class="dial">
          <svg viewBox="0 0 100 100" aria-hidden="true">
            <circle class="track" cx="50" cy="50" r="42" />
            <circle class="value" cx="50" cy="50" r="42" style="stroke:{level(memPct)};stroke-dasharray:{dash(memPct)}" />
          </svg>
          <div class="pct"><span>{Math.round(memPct)}<small>%</small></span></div>
        </div>
        <div class="name">RAM</div>
      </div>
    </div>

    {#if stats.gpu}
      <div class="gpu-strip">
        <span class="gpu-tag">GPU</span>
        <span class="gpu-val">
          {#if stats.gpu.usagePct != null}{Math.round(stats.gpu.usagePct)}%{/if}
          {#if stats.gpu.tempC != null} · {Math.round(stats.gpu.tempC)}°C{/if}
          {#if stats.gpu.memUsedMb != null && stats.gpu.memTotalMb != null}
            · {number(stats.gpu.memUsedMb / 1024, 1)}/{number(stats.gpu.memTotalMb / 1024, 1)}G
          {/if}
        </span>
      </div>
    {/if}

    {#if graph}
      <svg class="spark" viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true">
        <defs>
          <linearGradient id="sys-fade-{def.id}" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="var(--accent)" stop-opacity="0.45" />
            <stop offset="1" stop-color="var(--accent)" stop-opacity="0" />
          </linearGradient>
        </defs>
        <polygon points={area} fill="url(#sys-fade-{def.id})" />
        <polyline points={line} fill="none" stroke="var(--accent)" stroke-width="1.6" stroke-linejoin="round" vector-effect="non-scaling-stroke" />
      </svg>
    {/if}

    <div class="foot">
      <span class="mem">{gb(stats.memUsed)} / {gb(stats.memTotal)} GB</span>
      <span class="net"><ArrowDown size="2.6vmin" strokeWidth={2.5} />{rate(stats.netRx)}</span>
      <span class="net"><ArrowUp size="2.6vmin" strokeWidth={2.5} />{rate(stats.netTx)}</span>
    </div>
  {:else}
    <div class="dim">{t('Načítám…')}</div>
  {/if}
</div>

{#if expanded && stats}
  <div class="modal-backdrop" role="presentation" onclick={() => (expanded = false)}>
    <div class="modal" role="dialog" aria-modal="true" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && (expanded = false)}>
      <div class="modal-head">
        <div class="modal-title"><Cpu size="3.8vmin" /> System Monitor</div>
        <div class="intervals">
          {#each [500, 1000, 2000, 5000] as ms}
            <button class:active={currentInterval === ms} onclick={() => setIntervalMs(ms)}>
              {ms < 1000 ? `${ms}ms` : `${ms / 1000}s`}
            </button>
          {/each}
        </div>
        <button class="close-btn" aria-label="Close" onclick={() => (expanded = false)}>
          <X size="4vmin" />
        </button>
      </div>

      <div class="modal-grid">
        <div class="tile">
          <div class="tile-k">CPU</div>
          <div class="tile-v">{Math.round(stats.cpu)}%</div>
          <div class="tile-s">Temp: {stats.cpuTempC != null ? `${stats.cpuTempC}°C` : 'N/A'}</div>
          <div class="tile-s">Uptime: {formatUptime(stats.uptimeSecs)}</div>
        </div>

        <div class="tile">
          <div class="tile-k">Memory (RAM)</div>
          <div class="tile-v">{gb(stats.memUsed)} / {gb(stats.memTotal)} GB</div>
          <div class="tile-s">Available: {stats.memAvailable != null ? `${gb(stats.memAvailable)} GB` : '—'} ({Math.round(memPct)}%)</div>
        </div>

        <div class="tile">
          <div class="tile-k">GPU</div>
          {#if stats.gpu}
            <div class="tile-v">{stats.gpu.usagePct != null ? `${Math.round(stats.gpu.usagePct)}%` : 'Active'}</div>
            <div class="tile-s">{stats.gpu.name}</div>
            <div class="tile-s">
              Temp: {stats.gpu.tempC != null ? `${Math.round(stats.gpu.tempC)}°C` : 'N/A'}
              {#if stats.gpu.memUsedMb != null && stats.gpu.memTotalMb != null}
                · VRAM: {number(stats.gpu.memUsedMb / 1024, 1)} / {number(stats.gpu.memTotalMb / 1024, 1)} GB
              {/if}
            </div>
          {:else}
            <div class="tile-v">N/A</div>
            <div class="tile-s">Sensor not exposed by GPU driver</div>
          {/if}
        </div>

        <div class="tile">
          <div class="tile-k">Network</div>
          <div class="tile-v net-row">
            {#if stats.netConnected}
              <Wifi size="3.2vmin" /> {stats.netName ?? 'Connected'}
            {:else}
              <WifiOff size="3.2vmin" /> Disconnected
            {/if}
          </div>
          <div class="tile-s">Down: {rate(stats.netRx)} · Up: {rate(stats.netTx)}</div>
          {#if stats.battery}
            <div class="tile-s">Battery: {stats.battery.percent}% {stats.battery.charging ? '(Charging)' : stats.battery.acConnected ? '(AC)' : '(On Battery)'}</div>
          {/if}
        </div>
      </div>

      {#if stats.disks && stats.disks.length > 0}
        <div class="disks">
          <div class="tile-k"><HardDrive size="2.6vmin" /> Storage</div>
          <div class="disk-list">
            {#each stats.disks as d (d.mount)}
              {@const dpct = d.total > 0 ? Math.round((d.used / d.total) * 100) : 0}
              <div class="disk-row">
                <span class="disk-name">{d.mount} {d.name ? `(${d.name})` : ''}</span>
                <div class="disk-bar"><i style="width:{dpct}%;background:{level(dpct)}"></i></div>
                <span class="disk-stat">{gb(d.used)} / {gb(d.total)} GB ({dpct}%)</span>
              </div>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .sys {
    display: flex;
    flex-direction: column;
    cursor: pointer;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .badges {
    display: flex;
    align-items: center;
    gap: 1vmin;
    color: var(--mute);
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 0.4vmin;
    font-size: 2.1vmin;
    font-weight: 700;
    color: var(--dim);
    background: var(--card-hi);
    padding: 0.3vmin 0.9vmin;
    border-radius: 99px;
  }
  .pill.charging {
    color: var(--ok);
  }
  .expand-ico {
    opacity: 0.55;
    display: grid;
    place-items: center;
  }
  .rings {
    display: flex;
    justify-content: space-around;
    margin-top: 1.4vmin;
    flex: none;
  }
  .ring {
    display: flex;
    flex-direction: column;
    align-items: center;
    min-width: 0;
  }
  .dial {
    position: relative;
    width: 15.5vmin;
    height: 15.5vmin;
  }
  .dial svg {
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke-width: 11;
    stroke-linecap: round;
  }
  .track {
    stroke: var(--line);
  }
  .value {
    transition: stroke-dasharray 0.7s ease, stroke 0.6s;
  }
  .pct {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    font-size: 4.4vmin;
    font-weight: 700;
    letter-spacing: -0.03em;
  }
  .pct small {
    font-size: 0.5em;
    font-weight: 600;
    color: var(--dim);
    margin-left: 0.08em;
  }
  .pct .sub {
    font-style: normal;
    font-size: 1.9vmin;
    font-weight: 600;
    color: var(--accent);
    margin-top: -0.4vmin;
  }
  .name {
    margin-top: 0.6vmin;
    font-size: 2.3vmin;
    font-weight: 700;
    color: var(--dim);
    letter-spacing: 0.06em;
  }
  .gpu-strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 1vmin;
    padding: 0.5vmin 1.2vmin;
    border-radius: 1.4vmin;
    background: var(--card-hi);
    font-size: 2.2vmin;
    font-weight: 600;
  }
  .gpu-tag {
    color: var(--accent);
    font-weight: 800;
    letter-spacing: 0.06em;
  }
  .gpu-val {
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .spark {
    flex: 1 1 0;
    min-height: 0;
    width: 100%;
    margin-top: 1vmin;
  }
  .foot {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    margin-top: auto;
    padding-top: 1vmin;
    font-size: 2.4vmin;
    font-weight: 600;
    color: var(--dim);
    white-space: nowrap;
  }
  .mem {
    flex: 0 0 100%;
    margin-bottom: 0.4vmin;
  }
  .net {
    display: inline-flex;
    align-items: center;
  }
  .net :global(svg) {
    margin-right: 0.4vmin;
    color: var(--accent);
  }

  /* Detailed modal */
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgba(0, 0, 0, 0.78);
    backdrop-filter: blur(10px);
    display: grid;
    place-items: center;
    padding: 3vmin;
  }
  .modal {
    width: min(92vw, 1100px);
    max-height: 88vh;
    overflow-y: auto;
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 3vmin;
    color: var(--text);
    box-shadow: 0 2vmin 6vmin rgba(0, 0, 0, 0.65);
  }
  .modal-head {
    display: flex;
    align-items: center;
    gap: 2vmin;
    margin-bottom: 2.4vmin;
  }
  .modal-title {
    display: inline-flex;
    align-items: center;
    gap: 1.2vmin;
    font-size: 3.6vmin;
    font-weight: 700;
    margin-right: auto;
  }
  .intervals {
    display: flex;
    gap: 0.8vmin;
  }
  .intervals button {
    padding: 0.8vmin 1.6vmin;
    border-radius: 1.4vmin;
    background: var(--card-hi);
    color: var(--dim);
    font-size: 2.3vmin;
    font-weight: 600;
  }
  .intervals button.active {
    background: var(--accent);
    color: #000;
  }
  .close-btn {
    width: 6.5vmin;
    height: 6.5vmin;
    border-radius: 50%;
    background: var(--card-hi);
    display: grid;
    place-items: center;
  }
  .modal-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 2vmin;
  }
  .tile {
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 2.4vmin;
    padding: 2.2vmin;
  }
  .tile-k {
    display: inline-flex;
    align-items: center;
    gap: 0.8vmin;
    font-size: 2.3vmin;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--accent);
    margin-bottom: 0.8vmin;
  }
  .tile-v {
    font-size: 4vmin;
    font-weight: 750;
    margin-bottom: 0.6vmin;
  }
  .net-row {
    display: flex;
    align-items: center;
    gap: 1vmin;
    font-size: 3.1vmin;
  }
  .tile-s {
    font-size: 2.4vmin;
    color: var(--dim);
    margin-top: 0.4vmin;
  }
  .disks {
    margin-top: 2.2vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 2.4vmin;
    padding: 2.2vmin;
  }
  .disk-list {
    display: flex;
    flex-direction: column;
    gap: 1.4vmin;
    margin-top: 1vmin;
  }
  .disk-row {
    display: grid;
    grid-template-columns: minmax(14vmin, 1fr) 2fr auto;
    align-items: center;
    gap: 1.6vmin;
    font-size: 2.4vmin;
  }
  .disk-name {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .disk-bar {
    height: 1.3vmin;
    border-radius: 1vmin;
    background: rgba(255, 255, 255, 0.1);
    overflow: hidden;
  }
  .disk-bar i {
    display: block;
    height: 100%;
    border-radius: 1vmin;
  }
  .disk-stat {
    color: var(--dim);
    white-space: nowrap;
  }
</style>
