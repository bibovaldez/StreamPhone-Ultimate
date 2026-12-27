<script lang="ts">
  import {
    BellOff,
    Bluetooth,
    BluetoothOff,
    Loader2,
    Lock,
    Mic,
    MicOff,
    Moon,
    SunMedium,
    Volume2,
    VolumeX,
    Wifi,
    WifiOff,
  } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import { t } from '../strings';
  import type { Action, SystemControlsState, WidgetDef } from '../types';

  let { def, grid = { cols: 12, rows: 6 } }: { def: WidgetDef; grid?: { cols: number; rows: number } } = $props();

  $effect(() => conn.subscribe('system.controls'));

  const controls = $derived(conn.data['system.controls'] as SystemControlsState | undefined);
  const h = $derived((def.h * 6) / grid.rows);
  const compact = $derived(h <= 3.5);

  let confirmSleep = $state(false);
  let loadingDo = $state<string | null>(null);
  let errorMsg = $state<string | null>(null);
  let errorTimer: ReturnType<typeof setTimeout> | undefined;

  async function runAction(action: Action) {
    if (loadingDo === action.do) return;
    buzz();
    loadingDo = action.do;
    const minSpin = new Promise((r) => setTimeout(r, 240));
    const [res] = await Promise.all([conn.action(action), minSpin]);
    if (loadingDo === action.do) loadingDo = null;
    if (!res.ok && res.error) {
      errorMsg = res.error;
      clearTimeout(errorTimer);
      errorTimer = setTimeout(() => (errorMsg = null), 3500);
    }
  }

  // Smooth slider drag state for Brightness
  let dragBright = $state<number | null>(null);
  let lastBrightSent = 0;
  function onBrightnessInput(e: Event) {
    const level = Math.round(Number((e.currentTarget as HTMLInputElement).value));
    dragBright = level;
    const now = Date.now();
    if (now - lastBrightSent > 80) {
      lastBrightSent = now;
      conn.action({ do: 'display.set_brightness', level });
    }
  }
  function onBrightnessEnd() {
    if (dragBright !== null) {
      conn.action({ do: 'display.set_brightness', level: dragBright });
    }
    setTimeout(() => (dragBright = null), 600);
  }

  // Smooth slider drag state for Volume
  let dragVol = $state<number | null>(null);
  let lastVolSent = 0;
  function onVolumeInput(e: Event) {
    const pct = Math.round(Number((e.currentTarget as HTMLInputElement).value));
    dragVol = pct;
    const now = Date.now();
    if (now - lastVolSent > 80) {
      lastVolSent = now;
      conn.action({ do: 'audio.set_volume', level: pct / 100 });
    }
  }
  function onVolumeEnd() {
    if (dragVol !== null) {
      conn.action({ do: 'audio.set_volume', level: dragVol / 100 });
    }
    setTimeout(() => (dragVol = null), 600);
  }

  const brightVal = $derived(dragBright ?? controls?.brightnessPct ?? 0);
  const brightAvailable = $derived(controls?.brightnessPct != null);
  const volVal = $derived(dragVol ?? controls?.audioVolumePct ?? 0);
</script>

<div class="card qctrl" class:compact>
  <div class="head">
    <span class="label">{t('Rychlé ovládání')}</span>
    {#if errorMsg}
      <span class="err">{errorMsg}</span>
    {/if}
  </div>

  <div class="tiles">
    <!-- Wi-Fi -->
    <button
      class="tile"
      class:on={controls?.wifiEnabled === true}
      disabled={controls ? !controls.wifiAvailable : false}
      onclick={() => runAction({ do: 'system.wifi_toggle' })}
    >
      <div class="t-ico">
        {#if loadingDo === 'system.wifi_toggle'}
          <Loader2 size="3.1vmin" class="spin" />
        {:else if controls?.wifiEnabled === false}
          <WifiOff size="3.1vmin" />
        {:else}
          <Wifi size="3.1vmin" />
        {/if}
      </div>
      <div class="t-name">{t('Wi-Fi')}</div>
      <div class="t-state">
        {#if controls && !controls.wifiAvailable}
          {t('Nedostupné')}
        {:else if controls?.wifiEnabled === true}
          {t('Zapnuto')}
        {:else if controls?.wifiEnabled === false}
          {t('Vypnuto')}
        {:else}
          —
        {/if}
      </div>
    </button>

    <!-- Bluetooth -->
    <button
      class="tile"
      class:on={controls?.bluetoothEnabled === true}
      disabled={controls ? !controls.bluetoothAvailable : false}
      onclick={() => runAction({ do: 'system.bluetooth_toggle' })}
    >
      <div class="t-ico">
        {#if loadingDo === 'system.bluetooth_toggle'}
          <Loader2 size="3.1vmin" class="spin" />
        {:else if controls?.bluetoothEnabled === false}
          <BluetoothOff size="3.1vmin" />
        {:else}
          <Bluetooth size="3.1vmin" />
        {/if}
      </div>
      <div class="t-name">{t('Bluetooth')}</div>
      <div class="t-state">
        {#if controls && !controls.bluetoothAvailable}
          {t('Nedostupné')}
        {:else if controls?.bluetoothEnabled === true}
          {t('Zapnuto')}
        {:else if controls?.bluetoothEnabled === false}
          {t('Vypnuto')}
        {:else}
          —
        {/if}
      </div>
    </button>

    <!-- Do Not Disturb -->
    <button
      class="tile"
      class:warn-on={controls?.dndEnabled === true}
      onclick={() => runAction({ do: 'system.dnd_toggle' })}
    >
      <div class="t-ico">
        {#if loadingDo === 'system.dnd_toggle'}
          <Loader2 size="3.1vmin" class="spin" />
        {:else}
          <BellOff size="3.1vmin" />
        {/if}
      </div>
      <div class="t-name">{t('Nerušit')}</div>
      <div class="t-state">
        {#if controls?.dndEnabled === true}
          {t('Zapnuto')}
        {:else if controls?.dndEnabled === false}
          {t('Vypnuto')}
        {:else}
          —
        {/if}
      </div>
    </button>

    <!-- Audio Mute -->
    <button
      class="tile"
      class:bad-on={controls?.audioMuted === true}
      class:on={controls?.audioMuted === false}
      onclick={() => runAction({ do: 'audio.mute_toggle' })}
    >
      <div class="t-ico">
        {#if loadingDo === 'audio.mute_toggle'}
          <Loader2 size="3.1vmin" class="spin" />
        {:else if controls?.audioMuted}
          <VolumeX size="3.1vmin" />
        {:else}
          <Volume2 size="3.1vmin" />
        {/if}
      </div>
      <div class="t-name">{t('Zvuk')}</div>
      <div class="t-state">
        {#if controls?.audioMuted === true}
          {t('Ztlumeno')}
        {:else if controls?.audioMuted === false}
          {t('Aktivní')}
        {:else}
          —
        {/if}
      </div>
    </button>

    <!-- Mic Mute -->
    <button
      class="tile"
      class:bad-on={controls?.micMuted === true}
      class:on={controls?.micMuted === false}
      disabled={controls ? controls.micMuted == null : false}
      onclick={() => runAction({ do: 'audio.mic_mute_toggle' })}
    >
      <div class="t-ico">
        {#if loadingDo === 'audio.mic_mute_toggle'}
          <Loader2 size="3.1vmin" class="spin" />
        {:else if controls?.micMuted}
          <MicOff size="3.1vmin" />
        {:else}
          <Mic size="3.1vmin" />
        {/if}
      </div>
      <div class="t-name">{t('Mikrofon')}</div>
      <div class="t-state">
        {#if controls && controls.micMuted == null}
          {t('Nedostupné')}
        {:else if controls?.micMuted === true}
          {t('Ztlumeno')}
        {:else if controls?.micMuted === false}
          {t('Aktivní')}
        {:else}
          —
        {/if}
      </div>
    </button>

    <!-- Lock PC -->
    <button class="tile action" onclick={() => runAction({ do: 'system.lock' })}>
      <div class="t-ico">
        {#if loadingDo === 'system.lock'}
          <Loader2 size="3.1vmin" class="spin" />
        {:else}
          <Lock size="3.1vmin" />
        {/if}
      </div>
      <div class="t-name">{t('Zamknout PC')}</div>
      <div class="t-state">Win+L</div>
    </button>

    <!-- Sleep PC (with confirmation modal) -->
    <button
      class="tile action"
      onclick={() => {
        buzz();
        confirmSleep = true;
      }}
    >
      <div class="t-ico">
        <Moon size="3.1vmin" />
      </div>
      <div class="t-name">{t('Uspat PC')}</div>
      <div class="t-state">S3 / Modern</div>
    </button>
  </div>

  <div class="sliders">
    <!-- Brightness -->
    <div class="slider-row" class:disabled={!brightAvailable}>
      <span class="s-ico" title={t('Jas displeje')}><SunMedium size="2.8vmin" /></span>
      {#if brightAvailable}
        <input
          type="range"
          min="0"
          max="100"
          value={brightVal}
          aria-label={t('Jas displeje')}
          oninput={onBrightnessInput}
          onchange={onBrightnessEnd}
          style="--fill:{brightVal}%"
        />
        <span class="s-val">{brightVal}%</span>
      {:else}
        <div class="s-na">{t('Externí displej / N/A')}</div>
      {/if}
    </div>

    <!-- Volume -->
    <div class="slider-row">
      <button
        class="s-ico"
        class:muted={controls?.audioMuted === true}
        aria-label={t('Ztlumit')}
        onclick={() => runAction({ do: 'audio.mute_toggle' })}
      >
        {#if controls?.audioMuted}
          <VolumeX size="2.8vmin" />
        {:else}
          <Volume2 size="2.8vmin" />
        {/if}
      </button>
      <input
        type="range"
        min="0"
        max="100"
        value={volVal}
        aria-label={t('Hlasitost')}
        oninput={onVolumeInput}
        onchange={onVolumeEnd}
        style="--fill:{volVal}%"
      />
      <span class="s-val">{controls?.audioMuted ? 0 : volVal}%</span>
    </div>
  </div>
</div>

{#if confirmSleep}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="modal-bg" role="presentation" onclick={() => (confirmSleep = false)}>
    <div
      class="modal"
      role="dialog"
      aria-modal="true"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.key === 'Escape' && (confirmSleep = false)}
    >
      <div class="m-ico"><Moon size="5.2vmin" /></div>
      <div class="m-title">{t('Opravdu uspat počítač?')}</div>
      <div class="m-acts">
        <button class="m-cancel" onclick={() => (confirmSleep = false)}>{t('Zrušit')}</button>
        <button
          class="m-confirm"
          onclick={() => {
            confirmSleep = false;
            runAction({ do: 'system.sleep' });
          }}
        >
          {t('Uspat')}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .qctrl {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .qctrl.compact {
    padding: 1.8vmin 2.2vmin;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1vmin;
    flex: none;
  }
  .compact .head {
    margin-bottom: 0.6vmin;
  }
  .err {
    font-size: 1.9vmin;
    color: var(--bad);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-left: 1vmin;
  }
  .tiles {
    flex: 1 1 0;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    grid-auto-rows: minmax(0, 1fr);
    grid-gap: 1vmin;
  }
  .compact .tiles {
    grid-gap: 0.7vmin;
  }
  .tile {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: flex-start;
    padding: 1.1vmin 1.3vmin;
    border-radius: 2vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    text-align: left;
    transition: transform 0.2s var(--spring), background 0.2s, border-color 0.2s;
  }
  .compact .tile {
    padding: 0.7vmin 1vmin;
    border-radius: 1.5vmin;
  }
  .tile:active:not(:disabled) {
    transform: scale(0.95);
  }
  .tile:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .tile.on {
    background: rgba(10, 132, 255, 0.2);
    border-color: rgba(10, 132, 255, 0.55);
  }
  .tile.on .t-ico,
  .tile.on .t-state {
    color: var(--accent);
  }
  .tile.warn-on {
    background: rgba(255, 159, 10, 0.2);
    border-color: rgba(255, 159, 10, 0.55);
  }
  .tile.warn-on .t-ico,
  .tile.warn-on .t-state {
    color: var(--warn);
  }
  .tile.bad-on {
    background: rgba(255, 69, 58, 0.2);
    border-color: rgba(255, 69, 58, 0.55);
  }
  .tile.bad-on .t-ico,
  .tile.bad-on .t-state {
    color: var(--bad);
  }
  .t-ico {
    color: var(--dim);
    margin-bottom: 0.45vmin;
    flex: none;
  }
  .t-ico :global(.spin) {
    animation: spin 0.72s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .compact .t-ico {
    margin-bottom: 0.2vmin;
  }
  .t-name {
    font-size: 2.15vmin;
    font-weight: 700;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }
  .compact .t-name {
    font-size: 1.85vmin;
  }
  .t-state {
    font-size: 1.85vmin;
    font-weight: 600;
    color: var(--mute);
    margin-top: 0.15vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }
  .compact .t-state {
    font-size: 1.65vmin;
  }
  .sliders {
    margin-top: 1.1vmin;
    flex: none;
    display: flex;
    flex-direction: column;
  }
  .compact .sliders {
    margin-top: 0.65vmin;
  }
  .slider-row {
    display: flex;
    align-items: center;
    height: 4.8vmin;
  }
  .compact .slider-row {
    height: 4vmin;
  }
  .slider-row.disabled {
    opacity: 0.6;
  }
  .s-ico {
    width: 4.4vmin;
    height: 4.4vmin;
    display: grid;
    place-items: center;
    color: var(--dim);
    flex: none;
  }
  .s-ico.muted {
    color: var(--bad);
  }
  .s-na {
    flex: 1;
    margin-left: 0.9vmin;
    font-size: 2.05vmin;
    color: var(--mute);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .s-val {
    width: 5.5vmin;
    text-align: right;
    font-size: 2.15vmin;
    font-weight: 700;
    color: var(--dim);
    flex: none;
    font-variant-numeric: tabular-nums;
  }
  input[type='range'] {
    flex: 1;
    min-width: 0;
    height: 4.4vmin;
    margin: 0 0.8vmin;
    background: none;
    -webkit-appearance: none;
    appearance: none;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 0.9vmin;
    border-radius: 99px;
    background: linear-gradient(to right, var(--accent) var(--fill), rgba(255, 255, 255, 0.14) var(--fill));
  }
  input[type='range']::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 3vmin;
    height: 3vmin;
    margin-top: -1.05vmin;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0.3vmin 1vmin rgba(0, 0, 0, 0.45);
  }

  /* Confirmation modal */
  .modal-bg {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    z-index: 50;
    background: rgba(0, 0, 0, 0.72);
    -webkit-backdrop-filter: blur(8px);
    backdrop-filter: blur(8px);
    display: grid;
    place-items: center;
    padding: 4vmin;
  }
  .modal {
    width: 72%;
    max-width: 420px;
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 3.4vmin 3vmin;
    text-align: center;
    box-shadow: 0 2vmin 6vmin rgba(0, 0, 0, 0.65);
  }
  .m-ico {
    color: var(--warn);
    display: grid;
    place-items: center;
    margin-bottom: 1.4vmin;
  }
  .m-title {
    font-size: 3.2vmin;
    font-weight: 700;
    margin-bottom: 2.4vmin;
  }
  .m-acts {
    display: flex;
  }
  .m-acts button {
    flex: 1;
    height: 7.2vmin;
    border-radius: 1.8vmin;
    font-size: 2.5vmin;
    font-weight: 700;
  }
  .m-cancel {
    background: var(--card-hi);
    color: var(--dim);
    margin-right: 1.4vmin;
  }
  .m-confirm {
    background: var(--warn);
    color: #000;
  }
</style>
