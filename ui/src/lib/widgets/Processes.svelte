<script lang="ts">
  import { Loader2 } from '@lucide/svelte';
  import { number } from '../i18n.svelte';
  import { t } from '../strings';
  import { buzz, conn } from '../conn.svelte';
  import Sparkline from '../Sparkline.svelte';
  import type { ProcessRow, SystemStats, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.processes'));
  $effect(() => conn.subscribe('system.stats'));

  let sortMode = $state<'cpu' | 'mem'>('cpu');
  $effect(() => {
    const key = `streamphone.proc.sort.${def.id}`;
    try {
      const saved = localStorage.getItem(key);
      if (saved === 'cpu' || saved === 'mem') {
        sortMode = saved;
        return;
      }
    } catch {
      /* ignore */
    }
    sortMode = def.config?.sort === 'mem' ? 'mem' : 'cpu';
  });

  function setSort(next: 'cpu' | 'mem') {
    buzz();
    sortMode = next;
    try {
      localStorage.setItem(`streamphone.proc.sort.${def.id}`, next);
    } catch {
      /* ignore */
    }
  }

  const byMemory = $derived(sortMode === 'mem');
  const canKill = $derived(def.config?.kill !== false);
  const stats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  const totalMem = $derived(stats?.memTotal ?? 0);
  const memPct = $derived(stats && stats.memTotal > 0 ? (stats.memUsed / stats.memTotal) * 100 : 0);

  const chartData = $derived.by(() => {
    if (byMemory) {
      return stats?.history?.ram?.length ? stats.history.ram : stats ? [memPct] : [];
    }
    return stats?.history?.cpu?.length ? stats.history.cpu : stats ? [stats.cpu] : [];
  });
  const chartColor = $derived(byMemory ? '#818cf8' : '#2dd4bf');

  const rows = $derived.by(() => {
    const list = [...((conn.data['system.processes'] as ProcessRow[] | undefined) ?? [])];
    list.sort((a, b) => (byMemory ? b.mem - a.mem || b.cpu - a.cpu : b.cpu - a.cpu || b.mem - a.mem));
    return list.slice(0, 12);
  });

  const title = (name: string) => name.replace(/\.exe$/i, '');

  function size(bytes: number) {
    const mb = bytes / 1048576;
    return mb < 1000 ? `${Math.round(mb)} MB` : `${number(mb / 1024, 1)} GB`;
  }

  function barPct(row: ProcessRow): number {
    if (byMemory) {
      if (totalMem > 0) return Math.min(100, (row.mem / totalMem) * 100);
      const maxMem = rows[0]?.mem || 1;
      return Math.min(100, (row.mem / maxMem) * 100);
    }
    return Math.min(100, Math.max(0, row.cpu));
  }

  function barColor(pct: number): string {
    if (byMemory) return pct > 25 ? 'var(--bad)' : pct > 12 ? 'var(--warn)' : '#818cf8';
    return pct > 65 ? 'var(--bad)' : pct > 30 ? 'var(--warn)' : '#2dd4bf';
  }

  // Ending a program takes two taps: the first one only arms the row.
  let armed = $state<string | null>(null);
  let failed = $state<string | null>(null);
  let busy = $state<string | null>(null);
  let disarm: ReturnType<typeof setTimeout> | undefined;

  $effect(() => () => clearTimeout(disarm));

  function arm(row: ProcessRow) {
    buzz();
    armed = armed === row.name ? null : row.name;
    clearTimeout(disarm);
    disarm = setTimeout(() => (armed = null), 4500);
  }

  async function end(e: Event, name: string) {
    e.stopPropagation();
    if (busy) return;
    buzz(30);
    busy = `kill:${name}`;
    const res = await conn.action({ do: 'process.kill', name });
    busy = null;
    armed = null;
    if (!res.ok) {
      failed = name;
      setTimeout(() => failed === name && (failed = null), 1200);
    }
  }

  async function focusApp(e: Event, name: string) {
    e.stopPropagation();
    if (busy) return;
    buzz();
    busy = `sw:${name}`;
    const res = await conn.action({ do: 'process.switch', name });
    busy = null;
    armed = null;
    if (!res.ok) {
      failed = name;
      setTimeout(() => failed === name && (failed = null), 1200);
    }
  }
</script>

<div class="card procs">
  <div class="head">
    <div class="head-left">
      <span class="label">{t('Procesy')}</span>
      {#if stats}
        <span class="summary" style="color:{chartColor}">
          {#if byMemory}
            {Math.round(memPct)}% · {number(stats.memUsed / 1073741824, 1)}G
          {:else}
            {number(stats.cpu, 1)}% CPU
          {/if}
        </span>
      {/if}
    </div>
    <div class="sort-seg" role="group" aria-label="Sort processes">
      <button class:on={!byMemory} onclick={() => setSort('cpu')}>CPU</button>
      <button class:on={byMemory} onclick={() => setSort('mem')}>{t('Paměť')}</button>
    </div>
  </div>

  {#if chartData.length > 1}
    <div class="mini-chart">
      <Sparkline data={chartData} color={chartColor} max={100} showGrid id="{def.id}-proc-{sortMode}" />
    </div>
  {/if}

  <div class="list">
    {#each rows as row (row.name)}
      {@const pct = barPct(row)}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="row" class:armed={armed === row.name} class:failed={failed === row.name} onclick={() => arm(row)}>
        <span class="name">
          {title(row.name)}{#if row.count > 1}<small>{row.count}</small>{/if}
        </span>
        {#if armed === row.name}
          <div class="row-acts">
            <button class="sw" disabled={busy !== null} onclick={(e) => focusApp(e, row.name)}>
              {#if busy === `sw:${row.name}`}
                <Loader2 size="2.2vmin" class="spin" />
              {:else}
                Switch
              {/if}
            </button>
            {#if canKill && row.killable}
              <button class="end" disabled={busy !== null} onclick={(e) => end(e, row.name)}>
                {#if busy === `kill:${row.name}`}
                  <Loader2 size="2.2vmin" class="spin" />
                {:else}
                  {t('Ukončit')}
                {/if}
              </button>
            {/if}
          </div>
        {:else}
          <span class="mem" class:primary={byMemory}>{size(row.mem)}</span>
          <span class="cpu" class:primary={!byMemory}>{number(row.cpu, 1)}%</span>
        {/if}
        <i style="width:{pct}%;background:{barColor(pct)}"></i>
      </div>
    {:else}
      <div class="dim">{t('Načítám…')}</div>
    {/each}
  </div>
</div>

<style>
  .procs {
    display: flex;
    flex-direction: column;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1vmin;
    flex: none;
  }
  .head-left {
    display: inline-flex;
    align-items: center;
    gap: 1vmin;
    min-width: 0;
  }
  .summary {
    font-size: calc(2.1vmin * var(--font-scale, 1));
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .sort-seg {
    display: inline-flex;
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 99px;
    padding: 0.25vmin;
    flex: none;
  }
  .sort-seg button {
    padding: 0.35vmin 1.15vmin;
    border-radius: 99px;
    font-size: calc(1.85vmin * var(--font-scale, 1));
    font-weight: 700;
    color: var(--dim);
    transition: background 0.16s, color 0.16s;
  }
  .sort-seg button.on {
    background: var(--accent);
    color: #000;
  }
  .mini-chart {
    height: 4.8vmin;
    min-height: 22px;
    margin-top: 0.8vmin;
    margin-bottom: 0.4vmin;
    flex: none;
    border-radius: 1vmin;
    background: rgba(255, 255, 255, 0.025);
    padding: 0.3vmin 0.4vmin 0;
    overflow: hidden;
  }
  .list {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    margin-top: 0.6vmin;
    scrollbar-width: none;
  }
  .list::-webkit-scrollbar {
    display: none;
  }
  .row {
    position: relative;
    display: flex;
    align-items: center;
    height: 6vmin;
    border-bottom: 1px solid var(--line);
    font-size: calc(2.85vmin * var(--font-scale, 1));
    white-space: nowrap;
    cursor: pointer;
  }
  .row i {
    position: absolute;
    left: 0;
    bottom: -1px;
    height: 0.45vmin;
    border-radius: 1vmin;
    transition: width 0.65s ease, background 0.4s ease;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    font-weight: 600;
  }
  .name small {
    margin-left: 0.9vmin;
    padding: 0 1vmin;
    border-radius: 2vmin;
    background: var(--line);
    color: var(--dim);
    font-size: 0.72em;
    font-weight: 700;
  }
  .mem,
  .cpu {
    flex: none;
    text-align: right;
    color: var(--dim);
    font-variant-numeric: tabular-nums;
  }
  .mem {
    width: 12.5vmin;
  }
  .cpu {
    min-width: 10vmin;
    padding-left: 1.4vmin;
  }
  .mem.primary,
  .cpu.primary {
    color: var(--text);
    font-weight: 700;
  }
  .armed {
    color: var(--accent);
  }
  .failed {
    animation: shake 0.3s;
  }
  .row-acts {
    display: inline-flex;
    gap: 0.9vmin;
    flex: none;
  }
  .sw,
  .end {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    height: 4.6vmin;
    border-radius: 99px;
    font-weight: 700;
    font-size: 2.35vmin;
  }
  .sw {
    padding: 0 1.8vmin;
    background: var(--accent);
    color: #000;
  }
  .end {
    padding: 0 2vmin;
    background: var(--bad);
    color: #fff;
  }
  .row-acts :global(.spin) {
    animation: spin 0.75s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes shake {
    25% {
      transform: translateX(-0.8vmin);
    }
    75% {
      transform: translateX(0.8vmin);
    }
  }
</style>
