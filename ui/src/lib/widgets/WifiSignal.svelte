<script lang="ts">
  import { Wifi, WifiOff } from '@lucide/svelte';
  import { conn } from '../conn.svelte';
  import type { WifiStats, WidgetDef } from '../types';

  let { def: _def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.wifi'));

  const wifi = $derived(conn.data['system.wifi'] as WifiStats | undefined);
  const sig = $derived(wifi?.signalPct ?? 0);
  const barsActive = $derived(sig >= 80 ? 4 : sig >= 55 ? 3 : sig >= 30 ? 2 : sig > 0 ? 1 : 0);
  const sigColor = $derived(sig >= 65 ? 'var(--ok)' : sig >= 35 ? 'var(--warn)' : 'var(--bad)');
</script>

<div class="card wf">
  <div class="head">
    <span class="label">
      {#if wifi?.connected}<Wifi size="2.4vmin" />{:else}<WifiOff size="2.4vmin" />{/if}
      Wi-Fi Signal
    </span>
    {#if wifi}
      <span class="st" class:ok={wifi.connected}>{wifi.connected ? 'Connected' : wifi.state}</span>
    {/if}
  </div>

  {#if wifi?.connected}
    <div class="mid">
      <div class="ssid-col">
        <div class="ssid">{wifi.ssid || 'Wi-Fi'}</div>
        <div class="sub">{wifi.radio ?? 'Wireless'}{#if wifi.channel} · Ch {wifi.channel}{/if}</div>
      </div>
      <div class="sig-col">
        <div class="bars" aria-hidden="true">
          {#each [1, 2, 3, 4] as b}
            <i style="height:{b * 25}%;background:{b <= barsActive ? sigColor : 'var(--line)'}"></i>
          {/each}
        </div>
        <div class="pct" style="color:{sigColor}">{sig}%</div>
      </div>
    </div>

    <div class="foot">
      <span>Rx {wifi.rxMbps != null ? `${Math.round(wifi.rxMbps)} Mbps` : '—'}</span>
      <span>Tx {wifi.txMbps != null ? `${Math.round(wifi.txMbps)} Mbps` : '—'}</span>
    </div>
  {:else if wifi}
    <div class="empty">
      <WifiOff size="5.5vmin" />
      <div class="e-t">Wi-Fi Not Connected</div>
      <div class="e-s">PC may be on Ethernet or Wi-Fi adapter is disabled.</div>
    </div>
  {:else}
    <div class="dim">Checking Wi-Fi interface…</div>
  {/if}
</div>

<style>
  .wf {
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
  .st {
    font-size: 2vmin;
    font-weight: 700;
    padding: 0.3vmin 1.1vmin;
    border-radius: 99px;
    background: var(--card-hi);
    color: var(--mute);
    text-transform: capitalize;
  }
  .st.ok {
    color: var(--ok);
  }
  .mid {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1.5vmin;
    margin: 1vmin 0;
  }
  .ssid-col {
    min-width: 0;
  }
  .ssid {
    font-size: 3.8vmin;
    font-weight: 750;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sub {
    font-size: 2.2vmin;
    color: var(--dim);
    margin-top: 0.4vmin;
  }
  .sig-col {
    display: flex;
    align-items: flex-end;
    gap: 1vmin;
    flex: none;
  }
  .bars {
    display: flex;
    align-items: flex-end;
    gap: 0.45vmin;
    height: 5.5vmin;
  }
  .bars i {
    display: block;
    width: 1vmin;
    border-radius: 0.4vmin;
  }
  .pct {
    font-size: 4vmin;
    font-weight: 800;
    line-height: 1;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    font-size: 2.3vmin;
    font-weight: 600;
    color: var(--dim);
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
  }
  .e-t {
    font-size: 2.8vmin;
    font-weight: 700;
    color: var(--dim);
  }
  .e-s {
    font-size: 2.1vmin;
  }
</style>
