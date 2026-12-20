<script lang="ts">
  import { Fan } from '@lucide/svelte';
  import { conn } from '../conn.svelte';
  import type { FanReading, WidgetDef } from '../types';

  let { def: _def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.fans'));

  const fans = $derived(conn.data['system.fans'] as FanReading[] | undefined);

  function spinSec(f: FanReading): number {
    if (f.pct != null) {
      if (f.pct <= 0) return 0;
      return Math.max(0.35, 3.2 - (f.pct / 100) * 2.7);
    }
    if (f.rpm != null) {
      if (f.rpm <= 0) return 0;
      return Math.max(0.3, 3.2 - Math.min(1, f.rpm / 3500) * 2.8);
    }
    return 0;
  }
</script>

<div class="card fans">
  <div class="label"><Fan size="2.4vmin" /> Fan Speeds</div>

  {#if fans && fans.length > 0}
    <div class="list">
      {#each fans as f, i (f.name + i)}
        {@const speed = spinSec(f)}
        <div class="row">
          <span class="spinner" style={speed > 0 ? `animation:spin ${speed}s linear infinite` : ''}>
            <Fan size="4.2vmin" />
          </span>
          <div class="info">
            <div class="name">{f.name}</div>
            <div class="src">{f.source}</div>
          </div>
          <div class="val">
            {#if f.rpm != null}
              <strong>{f.rpm}</strong><small>RPM</small>
            {:else if f.pct != null}
              <strong>{f.pct}</strong><small>%</small>
            {:else}
              <strong>—</strong>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {:else if fans}
    <div class="empty">
      <Fan size="5.5vmin" />
      <div class="e-title">No Fan Sensors Exposed</div>
      <div class="e-sub">Windows BIOS/driver did not report fan RPM. NVIDIA GPU or LibreHardwareMonitor is auto-detected.</div>
    </div>
  {:else}
    <div class="dim">Probing fan sensors…</div>
  {/if}
</div>

<style>
  .fans {
    display: flex;
    flex-direction: column;
  }
  .label {
    display: inline-flex;
    align-items: center;
    gap: 0.8vmin;
  }
  .list {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1.2vmin;
    margin-top: 1.4vmin;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 1.5vmin;
    padding: 1.2vmin 1.6vmin;
    border-radius: 1.8vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
  }
  .spinner {
    color: var(--accent);
    display: grid;
    place-items: center;
    flex: none;
  }
  .info {
    flex: 1;
    min-width: 0;
  }
  .name {
    font-size: 2.6vmin;
    font-weight: 700;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .src {
    font-size: 2vmin;
    color: var(--mute);
  }
  .val {
    font-size: 3.4vmin;
    font-weight: 750;
    white-space: nowrap;
  }
  .val small {
    font-size: 0.55em;
    color: var(--dim);
    margin-left: 0.3vmin;
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 0.8vmin;
    color: var(--mute);
    padding: 1vmin;
  }
  .e-title {
    font-size: 2.7vmin;
    font-weight: 700;
    color: var(--dim);
  }
  .e-sub {
    font-size: 2.1vmin;
    line-height: 1.3;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
