<script lang="ts">
  import { Clock3 } from '@lucide/svelte';
  import { conn } from '../conn.svelte';
  import type { SystemStats, WidgetDef } from '../types';

  let { def: _def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.stats'));

  const stats = $derived(conn.data['system.stats'] as SystemStats | undefined);
  const secs = $derived(stats?.uptimeSecs ?? 0);

  const parts = $derived.by(() => {
    const d = Math.floor(secs / 86400);
    const h = Math.floor((secs % 86400) / 3600);
    const m = Math.floor((secs % 3600) / 60);
    const s = Math.floor(secs % 60);
    return { d, h, m, s };
  });

  const startedAt = $derived.by(() => {
    if (!secs) return '';
    const boot = new Date(Date.now() - secs * 1000);
    return boot.toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });
  });

  const two = (n: number) => String(n).padStart(2, '0');
</script>

<div class="card up">
  <div class="label"><Clock3 size="2.4vmin" /> PC Uptime</div>
  {#if stats}
    <div class="grid">
      <div class="unit">
        <strong>{parts.d}</strong>
        <span>DAYS</span>
      </div>
      <div class="unit">
        <strong>{two(parts.h)}</strong>
        <span>HRS</span>
      </div>
      <div class="unit">
        <strong>{two(parts.m)}</strong>
        <span>MIN</span>
      </div>
      <div class="unit sec">
        <strong>{two(parts.s)}</strong>
        <span>SEC</span>
      </div>
    </div>
    <div class="foot">Booted {startedAt}</div>
  {:else}
    <div class="dim">Reading uptime…</div>
  {/if}
</div>

<style>
  .up {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }
  .label {
    display: inline-flex;
    align-items: center;
    gap: 0.8vmin;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 1vmin;
    margin: 1.4vmin 0;
  }
  .unit {
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 1.8vmin;
    padding: 1.4vmin 0.6vmin;
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .unit strong {
    font-size: 5vmin;
    font-weight: 750;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }
  .unit.sec strong {
    color: var(--accent);
  }
  .unit span {
    margin-top: 0.6vmin;
    font-size: 1.8vmin;
    font-weight: 700;
    color: var(--mute);
    letter-spacing: 0.08em;
  }
  .foot {
    font-size: 2.3vmin;
    color: var(--dim);
    font-weight: 600;
  }
</style>
