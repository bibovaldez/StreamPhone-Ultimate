<script lang="ts">
  import { Maximize2, Mic, MicOff, Radio, Video, X } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import type { OnAirState, Volume, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.onair'));
  $effect(() => conn.subscribe('audio.volume'));

  const onair = $derived(conn.data['system.onair'] as OnAirState | undefined);
  const volume = $derived(conn.data['audio.volume'] as Volume | undefined);

  let fullscreenSign = $state(false);

  const active = $derived(onair?.active ?? false);
  const label = $derived((def.config?.label as string) || onair?.label || 'ON AIR');

  function toggleOnAir() {
    buzz(active ? 15 : 30);
    conn.action({ do: 'onair.toggle' });
  }

  function toggleMic(e: Event) {
    e.stopPropagation();
    buzz();
    conn.action({ do: 'audio.mic_mute_toggle' });
  }

  function openSign(e: Event) {
    e.stopPropagation();
    buzz();
    fullscreenSign = true;
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
<div class="card onair" class:live={active} onclick={toggleOnAir}>
  <div class="oa-top">
    <span class="oa-badge" class:live={active}>
      <i class="oa-dot"></i>
      {active ? 'LIVE' : 'STANDBY'}
    </span>
    <div class="oa-tools">
      {#if volume?.micMuted != null}
        <button class="oa-icon-btn" class:muted={volume.micMuted} onclick={toggleMic} aria-label="Toggle microphone mute">
          {#if volume.micMuted}
            <MicOff size="2.2vmin" />
          {:else}
            <Mic size="2.2vmin" />
          {/if}
        </button>
      {/if}
      <button class="oa-icon-btn" onclick={openSign} aria-label="Full-screen On Air sign" title="Full-screen sign">
        <Maximize2 size="2.1vmin" />
      </button>
    </div>
  </div>

  <div class="oa-center">
    <div class="oa-title">{label}</div>
    <div class="oa-sub">
      {#if onair?.micInUse || onair?.camInUse}
        {#if onair.micInUse}<span class="oa-pill"><Mic size="1.7vmin" /> Mic</span>{/if}
        {#if onair.camInUse}<span class="oa-pill"><Video size="1.7vmin" /> Cam</span>{/if}
      {:else if active}
        <span>Manual override active</span>
      {:else}
        <span>Tap to go live</span>
      {/if}
    </div>
  </div>
</div>

{#if fullscreenSign}
  <!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
  <div class="sign-overlay" class:live={active} onclick={toggleOnAir}>
    <button class="sign-close" onclick={(e) => { e.stopPropagation(); fullscreenSign = false; }} aria-label="Close sign">
      <X size="3.6vmin" />
    </button>
    <div class="sign-frame">
      <Radio size="8vmin" />
      <div class="sign-text">{label}</div>
      <div class="sign-hint">{active ? 'LIVE — TAP TO TURN OFF' : 'OFF AIR — TAP TO TURN ON'}</div>
    </div>
  </div>
{/if}

<style>
  .onair {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: 2.4vmin 2.8vmin;
    cursor: pointer;
    transition: background 0.25s, border-color 0.25s, box-shadow 0.25s;
  }
  .onair.live {
    background: linear-gradient(155deg, rgba(220, 38, 38, 0.34) 0%, rgba(127, 29, 29, 0.22) 55%, #160c0e 100%);
    border-color: rgba(248, 113, 113, 0.55);
    box-shadow: 0 0 3.5vmin rgba(239, 68, 68, 0.24);
  }
  .oa-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .oa-badge {
    display: inline-flex;
    align-items: center;
    gap: 0.7vmin;
    font-size: calc(1.9vmin * var(--font-scale, 1));
    font-weight: 800;
    letter-spacing: 0.1em;
    color: var(--mute);
  }
  .oa-badge.live {
    color: #fca5a5;
  }
  .oa-dot {
    width: 1.2vmin;
    height: 1.2vmin;
    border-radius: 50%;
    background: var(--mute);
  }
  .oa-badge.live .oa-dot {
    background: #ef4444;
    box-shadow: 0 0 1.2vmin #ef4444;
    animation: oa-blink 1.4s ease-in-out infinite;
  }
  @keyframes oa-blink {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.35; }
  }
  .oa-tools {
    display: flex;
    align-items: center;
    gap: 0.7vmin;
  }
  .oa-icon-btn {
    width: 4.4vmin;
    height: 4.4vmin;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.08);
    color: var(--dim);
    display: grid;
    place-items: center;
  }
  .oa-icon-btn.muted {
    color: #f87171;
    background: rgba(239, 68, 68, 0.18);
  }
  .oa-center {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    margin-top: 1vmin;
  }
  .oa-title {
    font-size: calc(5.2vmin * var(--font-scale, 1));
    font-weight: 850;
    letter-spacing: 0.06em;
    line-height: 1;
    color: var(--mute);
  }
  .onair.live .oa-title {
    color: #ffffff;
    text-shadow: 0 0 2.2vmin rgba(239, 68, 68, 0.8);
  }
  .oa-sub {
    margin-top: 1vmin;
    display: flex;
    align-items: center;
    gap: 0.8vmin;
    font-size: calc(2vmin * var(--font-scale, 1));
    color: var(--dim);
  }
  .oa-pill {
    display: inline-flex;
    align-items: center;
    gap: 0.45vmin;
    padding: 0.25vmin 0.9vmin;
    border-radius: 99px;
    background: rgba(239, 68, 68, 0.22);
    color: #fecaca;
    font-weight: 700;
  }
  .sign-overlay {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: #09090b;
    display: grid;
    place-items: center;
    cursor: pointer;
    transition: background 0.3s;
  }
  .sign-overlay.live {
    background: radial-gradient(circle at 50% 50%, #5c0b0b 0%, #140304 75%);
  }
  .sign-close {
    position: absolute;
    top: 3vmin;
    right: 3vmin;
    width: 7vmin;
    height: 7vmin;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
    display: grid;
    place-items: center;
  }
  .sign-frame {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2.5vmin;
    padding: 6vmin 10vmin;
    border-radius: 4vmin;
    border: 0.5vmin solid rgba(255, 255, 255, 0.14);
    color: var(--mute);
  }
  .sign-overlay.live .sign-frame {
    border-color: #ef4444;
    color: #ffffff;
    box-shadow: 0 0 8vmin rgba(239, 68, 68, 0.55), inset 0 0 4vmin rgba(239, 68, 68, 0.25);
  }
  .sign-text {
    font-size: 16vmin;
    font-weight: 900;
    letter-spacing: 0.1em;
    line-height: 1;
  }
  .sign-hint {
    font-size: 2.4vmin;
    letter-spacing: 0.12em;
    opacity: 0.7;
  }
</style>
