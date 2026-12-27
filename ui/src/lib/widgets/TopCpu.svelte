<script lang="ts">
  import { Cpu, Loader2 } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import { number } from '../i18n.svelte';
  import type { ProcessRow, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.processes'));

  const canKill = $derived(def.config?.kill !== false);
  const rows = $derived.by(() => {
    const list = [...((conn.data['system.processes'] as ProcessRow[] | undefined) ?? [])];
    list.sort((a, b) => b.cpu - a.cpu || b.mem - a.mem);
    return list.slice(0, 8);
  });

  const clean = (name: string) => name.replace(/\.exe$/i, '');
  let armed = $state<string | null>(null);
  let busy = $state<string | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function selectRow(row: ProcessRow) {
    buzz();
    armed = armed === row.name ? null : row.name;
    clearTimeout(timer);
    timer = setTimeout(() => (armed = null), 4000);
  }

  async function runRowAction(e: Event, kind: 'switch' | 'kill', name: string) {
    e.stopPropagation();
    if (busy) return;
    buzz(kind === 'kill' ? 30 : 10);
    busy = `${kind}:${name}`;
    await conn.action(kind === 'kill' ? { do: 'process.kill', name } : { do: 'process.switch', name });
    busy = null;
    armed = null;
  }
</script>

<div class="card top-app">
  <div class="head">
    <span class="label"><Cpu size="2.4vmin" /> Top CPU Apps</span>
    <span class="label">CPU %</span>
  </div>
  <div class="list">
    {#each rows as row (row.name)}
      <div class="row" role="button" tabindex="0" onclick={() => selectRow(row)} onkeydown={(e) => e.key === 'Enter' && selectRow(row)}>
        <span class="name">{clean(row.name)}{#if row.count > 1}<small>{row.count}</small>{/if}</span>
        {#if armed === row.name}
          <div class="acts">
            <button class="sw" disabled={busy !== null} onclick={(e) => runRowAction(e, 'switch', row.name)}>
              {#if busy === `switch:${row.name}`}<Loader2 size="2vmin" class="spin" />{:else}Switch{/if}
            </button>
            {#if canKill && row.killable}
              <button class="kill" disabled={busy !== null} onclick={(e) => runRowAction(e, 'kill', row.name)}>
                {#if busy === `kill:${row.name}`}<Loader2 size="2vmin" class="spin" />{:else}Close{/if}
              </button>
            {/if}
          </div>
        {:else}
          <span class="val">{number(row.cpu, 1)}%</span>
        {/if}
        <i class="bar" style="width:{Math.min(100, row.cpu)}%;background:{row.cpu > 70 ? 'var(--bad)' : row.cpu > 35 ? 'var(--warn)' : 'var(--accent)'}"></i>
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
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0.5vmin 1.4vmin;
    border-radius: 99px;
    font-size: 2.2vmin;
    font-weight: 700;
  }
  .acts :global(.spin) {
    animation: spin 0.75s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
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
