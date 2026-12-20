<script lang="ts">
  import { Bell, BellOff, Trash2, Volume2 } from '@lucide/svelte';
  import { alerts, type ToneKind } from '../alerts.svelte';
  import { buzz } from '../conn.svelte';
  import type { WidgetDef } from '../types';

  let { def: _def }: { def: WidgetDef } = $props();

  const TONES: { id: ToneKind; label: string }[] = [
    { id: 'chime', label: 'Chime' },
    { id: 'cyber', label: 'Cyber' },
    { id: 'bell', label: 'Bell' },
    { id: 'alert', label: 'Alert' },
    { id: 'alarm', label: 'Alarm' },
  ];

  function testAlert() {
    buzz();
    alerts.push({
      title: 'Phone Sound Notificator Ready',
      body: `Tone: ${alerts.prefs.tone} · Volume ${Math.round(alerts.prefs.volume * 100)}%`,
      level: 'ok',
      source: 'Notificator',
    });
  }

  function fmtTime(ts: number) {
    return new Date(ts).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit', second: '2-digit' });
  }
</script>

<div class="card notif">
  <div class="head">
    <span class="label"><Bell size="2.4vmin" /> Sound Notificator</span>
    <div class="h-acts">
      <button
        class="chip"
        class:on={alerts.prefs.soundEnabled}
        onclick={() => {
          buzz();
          alerts.updatePrefs({ soundEnabled: !alerts.prefs.soundEnabled });
        }}
      >
        {#if alerts.prefs.soundEnabled}<Bell size="2.2vmin" /> Sound ON{:else}<BellOff size="2.2vmin" /> Muted{/if}
      </button>
      <button class="chip test" onclick={testAlert}><Volume2 size="2.2vmin" /> Test</button>
    </div>
  </div>

  <div class="tones">
    {#each TONES as t (t.id)}
      <button
        class="tone"
        class:active={alerts.prefs.tone === t.id}
        onclick={() => {
          alerts.updatePrefs({ tone: t.id });
          alerts.playTone(t.id);
        }}
      >
        {t.label}
      </button>
    {/each}
  </div>

  <div class="vol-row">
    <span>Sound Vol {Math.round(alerts.prefs.volume * 100)}%</span>
    <input
      type="range"
      min="0.1"
      max="1"
      step="0.05"
      value={alerts.prefs.volume}
      oninput={(e) => alerts.updatePrefs({ volume: Number((e.currentTarget as HTMLInputElement).value) })}
    />
    {#if alerts.history.length > 0}
      <button class="clr" aria-label="Clear history" onclick={() => alerts.clearHistory()}>
        <Trash2 size="2.2vmin" />
      </button>
    {/if}
  </div>

  <div class="feed">
    {#each alerts.history.slice(0, 8) as item (item.id)}
      <div class="entry {item.level}">
        <div class="e-top">
          <strong>{item.title}</strong>
          <span>{fmtTime(item.ts)}</span>
        </div>
        {#if item.body}<div class="e-body">{item.body}</div>{/if}
      </div>
    {:else}
      <div class="empty">No alerts yet. Threshold & PC notifications will pop up and chime here.</div>
    {/each}
  </div>
</div>

<style>
  .notif {
    display: flex;
    flex-direction: column;
    gap: 1vmin;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1vmin;
  }
  .label {
    display: inline-flex;
    align-items: center;
    gap: 0.7vmin;
  }
  .h-acts {
    display: flex;
    gap: 0.7vmin;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    padding: 0.5vmin 1.2vmin;
    border-radius: 99px;
    background: var(--card-hi);
    color: var(--dim);
    font-size: 2vmin;
    font-weight: 700;
  }
  .chip.on {
    color: var(--ok);
  }
  .chip.test {
    background: var(--accent);
    color: #000;
  }
  .tones {
    display: flex;
    gap: 0.6vmin;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tones::-webkit-scrollbar {
    display: none;
  }
  .tone {
    padding: 0.45vmin 1.2vmin;
    border-radius: 1.2vmin;
    background: var(--card-hi);
    color: var(--dim);
    font-size: 2vmin;
    font-weight: 650;
    white-space: nowrap;
  }
  .tone.active {
    background: var(--accent);
    color: #000;
  }
  .vol-row {
    display: flex;
    align-items: center;
    gap: 1vmin;
    font-size: 2vmin;
    color: var(--dim);
  }
  .vol-row input {
    flex: 1;
    accent-color: var(--accent);
  }
  .clr {
    width: 4.4vmin;
    height: 4.4vmin;
    border-radius: 50%;
    background: var(--card-hi);
    color: var(--dim);
    display: grid;
    place-items: center;
  }
  .feed {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.8vmin;
  }
  .entry {
    padding: 1vmin 1.3vmin;
    border-radius: 1.5vmin;
    background: var(--card-hi);
    border-left: 0.5vmin solid var(--accent);
  }
  .entry.warn {
    border-left-color: var(--warn);
  }
  .entry.bad {
    border-left-color: var(--bad);
  }
  .entry.ok {
    border-left-color: var(--ok);
  }
  .e-top {
    display: flex;
    justify-content: space-between;
    gap: 1vmin;
    font-size: 2.2vmin;
  }
  .e-top span {
    color: var(--mute);
    font-size: 1.9vmin;
    flex: none;
  }
  .e-body {
    font-size: 2vmin;
    color: var(--dim);
    margin-top: 0.3vmin;
  }
  .empty {
    font-size: 2.2vmin;
    color: var(--mute);
    text-align: center;
    margin: auto 0;
    padding: 1.2vmin;
  }
</style>
