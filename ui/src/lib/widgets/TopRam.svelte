<script lang="ts">
  import { MemoryStick } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import { number } from '../i18n.svelte';
  import type { ProcessRow, SystemStats, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.processes'));
  $effect(() => conn.subscribe('system.stats'));

  const canKill = $derived(def.config?.kill !== false);
  const stats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  const totalMem = $derived(stats?.memTotal ?? 0);

  const rows = $derived.by(() => {
    const list = [...((conn.data['system.processes'] as ProcessRow[] | undefined) ?? [])];
    list.sort((a, b) => b.mem - a.mem || b.cpu - a.cpu);
    return list.slice(0, 8);
  });

  const clean = (name: string) => name.replace(/\.exe$/i, '');
  function fmtMem(bytes: number) {
    const mb = bytes / 1048576;
    return mb < 1024 ? `${Math.round(mb)} MB` : `${number(mb / 1024, 1)} GB`;
  }
  const pctOf = (bytes: number) => (totalMem > 0 ? Math.min(100, (bytes / totalMem) * 100) : 0);

  let armed = $state<string | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function selectRow(row: ProcessRow) {
    buzz();
    armed = armed === row.name ? null : row.name;
    clearTimeout(timer);
    timer = setTimeout(() => (armed = null), 4000);
  }
</script>

<div class="card top-app">
  <div class="head">
    <span class="label"><MemoryStick size="2.4vmin" /> Top RAM Apps</span>
    <span class="label">Memory</span>
  </div>
  <div class="list">
    {#each rows as row (row.name)}
      {@const pct = pctOf(row.mem)}
      <div class="row" role="button" tabindex="0" onclick={() => selectRow(row)} onkeydown={(e) => e.key === 'Enter' && selectRow(row)}>
        <span class="name">{clean(row.name)}{#if row.count > 1}<small>{row.count}</small>{/if}</span>
        {#if armed === row.name}
          <div class="acts">
            <button class="sw" onclick={(e) => { e.stopPropagation(); buzz(); armed = null; conn.action({ do: 'process.switch', name: row.name }); }}>Switch</button>
            {#if canKill && row.killable}
              <button class="kill" onclick={(e) => { e.stopPropagation(); buzz(30); armed = null; conn.action({ do: 'process.kill', name: row.name }); }}>Close</button>
            {/if}
          </div>
        {:else}
          <span class="val">{fmtMem(row.mem)}</span>
        {/if}
        <i class="bar" style="width:{pct}%;background:{pct > 30 ? 'var(--warn)' : 'var(--accent)'}"></i>
      </div>
    {:else}
      <div class="dim">Loading processes…</div>
    {/each}
  </div>
</div>

<style>
  .top-app {
    display: flex;
    flex-direction: column;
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
  .list {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    margin-top: 1vmin;
  }
  .row {
    position: relative;
    display: flex;
    align-items: center;
    height: 6.2vmin;
    border-bottom: 1px solid var(--line);
    font-size: 2.8vmin;
    cursor: pointer;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  .name small {
    margin-left: 0.8vmin;
    padding: 0 0.9vmin;
    border-radius: 99px;
    background: var(--card-hi);
    color: var(--dim);
    font-size: 0.72em;
  }
  .val {
    font-weight: 750;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  .acts {
    display: inline-flex;
    gap: 0.8vmin;
  }
  .sw,
  .kill {
    padding: 0.5vmin 1.4vmin;
    border-radius: 99px;
    font-size: 2.2vmin;
    font-weight: 700;
  }
  .sw {
    background: var(--accent);
    color: #000;
  }
  .kill {
    background: var(--bad);
    color: #fff;
  }
  .bar {
    position: absolute;
    left: 0;
    bottom: -1px;
    height: 0.45vmin;
    border-radius: 1vmin;
    transition: width 0.6s ease;
  }
</style>
