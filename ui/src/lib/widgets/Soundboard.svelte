<script lang="ts">
  import { Download, Globe, Loader2, Play, Plus, Search, Square, Trash2, Volume2, X } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import {
    DEFAULT_SOUND_PADS,
    playLocalPad,
    playLocalUrl,
    stopLocalPad,
    stopLocalSounds,
    type MyInstantItem,
    type SoundOutput,
    type SoundPad,
  } from '../soundboard';
  import type { Config, WidgetDef } from '../types';

  let { def, grid = { cols: 12, rows: 6 } }: { def: WidgetDef; grid?: { cols: number; rows: number } } = $props();

  const w = $derived((def.w * 12) / grid.cols);
  const cols = $derived(
    typeof def.config?.columns === 'number' && def.config.columns > 0
      ? def.config.columns
      : w >= 9
        ? 4
        : w >= 6
          ? 3
          : 2,
  );

  const pads = $derived<SoundPad[]>(
    Array.isArray(def.config?.pads) && def.config.pads.length > 0 ? def.config.pads : DEFAULT_SOUND_PADS,
  );

  let output = $state<SoundOutput>('both');
  let volume = $state(0.85);
  let playingIds = $state<string[]>([]);
  const pcTimers = new Map<string, ReturnType<typeof setTimeout>>();

  const hasPlaying = $derived(playingIds.length > 0);
  const isPlaying = (id: string) => playingIds.includes(id);

  function markPlaying(id: string) {
    if (!playingIds.includes(id)) playingIds = [...playingIds, id];
  }

  function clearPlaying(id: string) {
    const t = pcTimers.get(id);
    if (t) {
      clearTimeout(t);
      pcTimers.delete(id);
    }
    if (playingIds.includes(id)) playingIds = playingIds.filter((x) => x !== id);
  }

  function saveSbPrefs() {
    try {
      localStorage.setItem(`streamphone.sb.${def.id}`, JSON.stringify({ output, volume }));
    } catch {
      /* ignore */
    }
  }

  $effect(() => {
    try {
      const raw = localStorage.getItem(`streamphone.sb.${def.id}`);
      if (raw) {
        const p = JSON.parse(raw);
        if (p.output === 'pc' || p.output === 'phone' || p.output === 'both') output = p.output;
        if (typeof p.volume === 'number') volume = Math.max(0.1, Math.min(1, p.volume));
        return;
      }
    } catch {
      /* ignore */
    }
    const cfgOut = def.config?.output;
    if (cfgOut === 'pc' || cfgOut === 'phone' || cfgOut === 'both') output = cfgOut;
    if (typeof def.config?.volume === 'number') volume = Math.max(0.1, Math.min(1, def.config.volume));
  });

  $effect(() => () => {
    for (const t of pcTimers.values()) clearTimeout(t);
    pcTimers.clear();
  });

  function triggerPad(pad: SoundPad) {
    buzz();
    // Clicking a currently playing pad stops it and restores its normal icon.
    if (isPlaying(pad.id)) {
      stopLocalPad(pad.id);
      clearPlaying(pad.id);
      if (output === 'pc' || output === 'both') {
        conn.action({ do: 'sound.stop' });
      }
      return;
    }

    markPlaying(pad.id);

    if (output === 'phone' || output === 'both') {
      playLocalPad(pad, volume, () => clearPlaying(pad.id));
    }
    if (output === 'pc' || output === 'both') {
      conn.action({
        do: 'sound.play',
        ...(pad.file ? { file: pad.file } : { preset: pad.preset || 'ding' }),
        volume,
      });
      if (output === 'pc') {
        const existing = pcTimers.get(pad.id);
        if (existing) clearTimeout(existing);
        pcTimers.set(
          pad.id,
          setTimeout(() => clearPlaying(pad.id), 3200),
        );
      }
    }
  }

  function stopAll() {
    buzz(20);
    for (const t of pcTimers.values()) clearTimeout(t);
    pcTimers.clear();
    playingIds = [];
    stopLocalSounds();
    conn.action({ do: 'sound.stop' });
  }

  // ---- MyInstants Browser & 1-Click MP3 Importer ---------------------------
  let browserOpen = $state(false);
  let searchQuery = $state('');
  let region = $state<'tr' | 'us' | 'en'>('tr');
  let customUrl = $state('');
  let loadingList = $state(false);
  let listError = $state('');
  let items = $state<MyInstantItem[]>([]);
  let importingUrl = $state<string | null>(null);
  let statusMsg = $state('');

  async function loadMyInstants() {
    loadingList = true;
    listError = '';
    try {
      const params = new URLSearchParams();
      if (searchQuery.trim()) params.set('q', searchQuery.trim());
      else params.set('region', region);
      const res = await fetch(`/api/sounds/myinstants?${params.toString()}`);
      const data = await res.json();
      if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
      items = Array.isArray(data.items) ? data.items : [];
      if (items.length === 0) listError = 'No sounds found. Try another search or paste a MyInstants link below.';
    } catch (e) {
      listError = e instanceof Error ? e.message : 'Could not load MyInstants';
    } finally {
      loadingList = false;
    }
  }

  function openBrowser() {
    buzz();
    browserOpen = true;
    if (items.length === 0 && !loadingList) {
      loadMyInstants();
    }
  }

  async function importAndAdd(url: string, title?: string, color?: string) {
    if (!url.trim() || importingUrl) return;
    importingUrl = url;
    statusMsg = '';
    listError = '';
    try {
      const res = await fetch('/api/sounds/import', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ url: url.trim(), name: title?.trim() || undefined }),
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);

      const newPad: SoundPad = {
        id: `mi-${Date.now().toString(36)}`,
        label: (data.name || title || 'Sound').slice(0, 22),
        color: color || '#0a84ff',
        emoji: '🔊',
        file: data.file,
      };
      await persistPads([...pads, newPad]);
      statusMsg = `Added "${newPad.label}"`;
      customUrl = '';
    } catch (e) {
      listError = e instanceof Error ? e.message : 'Import failed';
    } finally {
      importingUrl = null;
    }
  }

  async function removePad(padId: string, e: MouseEvent) {
    e.stopPropagation();
    if (pads.length <= 1) return;
    buzz();
    await persistPads(pads.filter((p) => p.id !== padId));
  }

  async function persistPads(nextPads: SoundPad[]) {
    if (!conn.config) return;
    const next: Config = JSON.parse(JSON.stringify(conn.config));
    for (const page of next.pages) {
      const w = page.widgets.find((item) => item.id === def.id);
      if (w) {
        w.config = { ...(w.config ?? {}), pads: nextPads };
      }
    }
    if (next.profiles) {
      for (const prof of next.profiles) {
        for (const page of prof.pages) {
          const w = page.widgets.find((item) => item.id === def.id);
          if (w) {
            w.config = { ...(w.config ?? {}), pads: nextPads };
          }
        }
      }
    }
    await conn.saveConfig(next);
  }

  let editPads = $state(false);
</script>

<div class="card sb">
  <div class="sb-head">
    <span class="label">Soundboard</span>
    <div class="sb-tools">
      <div class="seg" role="group" aria-label="Sound output">
        <button class:on={output === 'pc'} onclick={() => { output = 'pc'; saveSbPrefs(); }}>PC</button>
        <button class:on={output === 'phone'} onclick={() => { output = 'phone'; saveSbPrefs(); }}>Phone</button>
        <button class:on={output === 'both'} onclick={() => { output = 'both'; saveSbPrefs(); }}>Both</button>
      </div>
      <button class="tool-btn add" onclick={openBrowser} title="Browse & download from MyInstants">
        <Plus size="2.2vmin" /> MyInstants
      </button>
      <button class="tool-btn" class:on={editPads} onclick={() => (editPads = !editPads)} title="Remove pads">
        <Trash2 size="2.1vmin" />
      </button>
    </div>
  </div>

  <div class="pad-grid" style="grid-template-columns:repeat({cols},minmax(0,1fr))">
    {#each pads as pad (pad.id)}
      {@const playing = isPlaying(pad.id)}
      <div
        class="pad"
        class:playing
        style="--pad:{pad.color}"
        role="button"
        tabindex="0"
        onclick={() => triggerPad(pad)}
        onkeydown={(e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            triggerPad(pad);
          }
        }}
      >
        {#if editPads}
          <button class="pad-del" aria-label="Remove {pad.label}" onclick={(e) => removePad(pad.id, e)}>
            <X size="2vmin" />
          </button>
        {/if}
        <span class="pad-ico" aria-hidden="true">
          {#if playing}
            <span class="pad-stop-ico">
              <Square size="3.1vmin" fill="currentColor" />
            </span>
          {:else}
            {pad.emoji || '🔊'}
          {/if}
        </span>
        <span class="pad-lbl">{playing ? 'Tap to Stop' : pad.label}</span>
        {#if playing}
          <span class="eq-bars" aria-hidden="true"><i></i><i></i><i></i></span>
        {:else if pad.file}
          <span class="pad-tag">MP3</span>
        {/if}
      </div>
    {/each}
  </div>

  <div class="sb-bottom">
    <button class="stop-bar" class:active={hasPlaying} onclick={stopAll} title="Stop all sounds">
      <Square size="2.2vmin" fill="currentColor" />
      <span>{hasPlaying ? 'Stop Playing' : 'Stop All'}</span>
    </button>

    <div class="sb-foot">
      <Volume2 size="2.5vmin" />
      <input
        type="range"
        min="10"
        max="100"
        value={Math.round(volume * 100)}
        aria-label="Soundboard volume"
        oninput={(e) => {
          volume = Number((e.currentTarget as HTMLInputElement).value) / 100;
          saveSbPrefs();
        }}
      />
      <span class="vol-pct">{Math.round(volume * 100)}%</span>
    </div>
  </div>
</div>

{#if browserOpen}
  <div class="mi-bg" role="presentation" onclick={() => (browserOpen = false)}>
    <div
      class="mi-modal"
      role="dialog"
      aria-modal="true"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.key === 'Escape' && (browserOpen = false)}
    >
      <div class="mi-head">
        <span class="mi-title"><Globe size="3vmin" /> MyInstants Sound Effects</span>
        <button class="mi-x" aria-label="Close" onclick={() => (browserOpen = false)}>
          <X size="3vmin" />
        </button>
      </div>

      <div class="mi-bar">
        <div class="mi-search">
          <Search size="2.4vmin" />
          <input
            type="text"
            placeholder="Search MyInstants (e.g. vine boom, bruh, meme)..."
            bind:value={searchQuery}
            onkeydown={(e) => e.key === 'Enter' && loadMyInstants()}
          />
          <button class="mi-go" onclick={loadMyInstants}>Search</button>
        </div>
        <div class="mi-regions">
          <button
            class:on={region === 'tr' && !searchQuery.trim()}
            onclick={() => {
              searchQuery = '';
              region = 'tr';
              loadMyInstants();
            }}>TR SFX</button
          >
          <button
            class:on={region === 'us' && !searchQuery.trim()}
            onclick={() => {
              searchQuery = '';
              region = 'us';
              loadMyInstants();
            }}>US SFX</button
          >
          <button
            class:on={region === 'en' && !searchQuery.trim()}
            onclick={() => {
              searchQuery = '';
              region = 'en';
              loadMyInstants();
            }}>Global</button
          >
        </div>
      </div>

      <div class="mi-paste">
        <input
          type="text"
          placeholder="Or paste any MyInstants URL or direct .mp3 link..."
          bind:value={customUrl}
          onkeydown={(e) => e.key === 'Enter' && importAndAdd(customUrl)}
        />
        <button class="mi-go" disabled={!customUrl.trim() || !!importingUrl} onclick={() => importAndAdd(customUrl)}>
          <Download size="2.2vmin" /> Import
        </button>
      </div>

      {#if statusMsg}
        <div class="mi-ok">{statusMsg}</div>
      {/if}
      {#if listError}
        <div class="mi-err">{listError}</div>
      {/if}

      <div class="mi-list">
        {#if loadingList}
          <div class="mi-empty">Loading sound effects from MyInstants…</div>
        {:else}
          {#each items as item (item.mp3Url)}
            <div class="mi-row">
              <span class="mi-dot" style="background:{item.color}"></span>
              <span class="mi-name">{item.title}</span>
              <button
                class="mi-btn"
                title="Preview"
                onclick={() => {
                  buzz();
                  playLocalUrl(item.mp3Url, volume);
                }}
              >
                <Play size="2.2vmin" fill="currentColor" />
              </button>
              <button
                class="mi-btn add"
                disabled={importingUrl === item.mp3Url}
                title="Download to PC & add pad"
                onclick={() => importAndAdd(item.mp3Url, item.title, item.color)}
              >
                {#if importingUrl === item.mp3Url}
                  <Loader2 size="2vmin" class="spin" />
                {:else}
                  + Add
                {/if}
              </button>
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .sb {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    padding: 2vmin 2.4vmin;
  }
  .sb-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1vmin;
    margin-bottom: 1.4vmin;
    flex: none;
    flex-wrap: wrap;
  }
  .sb-tools {
    display: flex;
    align-items: center;
    gap: 0.8vmin;
  }
  .seg {
    display: inline-flex;
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 99px;
    padding: 0.25vmin;
  }
  .seg button {
    padding: 0.45vmin 1.2vmin;
    border-radius: 99px;
    font-size: calc(1.9vmin * var(--font-scale, 1));
    font-weight: 700;
    color: var(--dim);
    transition: background 0.18s, color 0.18s;
  }
  .seg button.on {
    background: var(--accent);
    color: #000;
  }
  .tool-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    padding: 0.6vmin 1.2vmin;
    border-radius: 99px;
    background: var(--card-hi);
    border: 1px solid var(--line);
    color: var(--text);
    font-size: calc(1.95vmin * var(--font-scale, 1));
    font-weight: 700;
    white-space: nowrap;
  }
  .tool-btn.add {
    background: color-mix(in srgb, var(--accent) 22%, var(--card-hi));
    border-color: color-mix(in srgb, var(--accent) 55%, transparent);
    color: var(--text);
  }
  .tool-btn.on {
    background: var(--warn);
    color: #000;
  }
  .pad-grid {
    flex: 1 1 0;
    min-height: 0;
    display: grid;
    grid-auto-rows: minmax(9.5vmin, 1fr);
    gap: 1.2vmin;
    overflow-y: auto;
    padding-right: 0.2vmin;
  }
  .pad {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.55vmin;
    padding: 1.1vmin 1vmin;
    border-radius: 2.2vmin;
    cursor: pointer;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.2) 0%, rgba(255, 255, 255, 0.03) 55%),
      color-mix(in srgb, var(--pad) 26%, var(--card-hi));
    border: 1px solid color-mix(in srgb, var(--pad) 58%, transparent);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 0.6vmin 1.6vmin rgba(0, 0, 0, 0.35);
    transition: transform 0.16s var(--spring), box-shadow 0.2s, filter 0.15s;
    overflow: hidden;
    min-width: 0;
  }
  .pad:active {
    transform: scale(0.93);
    filter: brightness(1.22);
  }
  .pad.playing {
    box-shadow: 0 0 0 0.35vmin var(--pad), 0 0 2.4vmin color-mix(in srgb, var(--pad) 65%, transparent);
    filter: brightness(1.18);
  }
  .pad-ico {
    font-size: calc(3.8vmin * var(--font-scale, 1));
    line-height: 1;
    display: grid;
    place-items: center;
    min-height: 4.2vmin;
  }
  .pad-stop-ico {
    width: 4.8vmin;
    height: 4.8vmin;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.35);
    color: #fff;
    display: grid;
    place-items: center;
    box-shadow: 0 0 1.4vmin rgba(255, 255, 255, 0.25);
  }
  .eq-bars {
    position: absolute;
    top: 0.75vmin;
    right: 0.85vmin;
    display: inline-flex;
    align-items: flex-end;
    gap: 0.3vmin;
    height: 1.9vmin;
  }
  .eq-bars i {
    display: block;
    width: 0.38vmin;
    height: 100%;
    border-radius: 99px;
    background: #fff;
    animation: eq-bounce 0.6s ease-in-out infinite alternate;
  }
  .eq-bars i:nth-child(2) {
    animation-delay: 0.18s;
  }
  .eq-bars i:nth-child(3) {
    animation-delay: 0.34s;
  }
  .pad-lbl {
    font-size: calc(2.25vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: -0.01em;
    color: var(--text);
    text-align: center;
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pad-tag {
    position: absolute;
    top: 0.65vmin;
    right: 0.75vmin;
    font-size: 1.35vmin;
    font-weight: 800;
    letter-spacing: 0.05em;
    padding: 0.1vmin 0.55vmin;
    border-radius: 99px;
    background: rgba(0, 0, 0, 0.45);
    color: rgba(255, 255, 255, 0.86);
  }
  .pad-del {
    position: absolute;
    top: 0.6vmin;
    left: 0.6vmin;
    width: 3.4vmin;
    height: 3.4vmin;
    border-radius: 50%;
    background: var(--bad);
    color: #fff;
    display: grid;
    place-items: center;
    z-index: 2;
  }
  .sb-bottom {
    flex: none;
    display: flex;
    align-items: center;
    gap: 1.4vmin;
    margin-top: 1.2vmin;
    padding-top: 1vmin;
    border-top: 1px solid var(--line);
  }
  .stop-bar {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.7vmin;
    padding: 1vmin 2vmin;
    border-radius: 1.6vmin;
    background: rgba(255, 69, 58, 0.18);
    border: 1px solid rgba(255, 69, 58, 0.45);
    color: var(--bad);
    font-size: calc(2.1vmin * var(--font-scale, 1));
    font-weight: 750;
    white-space: nowrap;
    transition: transform 0.15s, background 0.2s, box-shadow 0.2s, color 0.2s;
  }
  .stop-bar.active {
    background: var(--bad);
    border-color: transparent;
    color: #fff;
    box-shadow: 0 0 1.8vmin rgba(255, 69, 58, 0.5);
  }
  .stop-bar:active {
    transform: scale(0.95);
  }
  .sb-foot {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 1vmin;
    color: var(--dim);
  }
  .mi-btn :global(.spin) {
    animation: spin 0.75s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes eq-bounce {
    from {
      transform: scaleY(0.28);
    }
    to {
      transform: scaleY(1);
    }
  }
  .sb-foot input[type='range'] {
    flex: 1;
    accent-color: var(--accent);
    height: 3vmin;
  }
  .vol-pct {
    min-width: 5.2vmin;
    text-align: right;
    font-size: calc(2.1vmin * var(--font-scale, 1));
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  /* MyInstants Browser Modal */
  .mi-bg {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: rgba(0, 0, 0, 0.76);
    backdrop-filter: blur(10px);
    display: grid;
    place-items: center;
    padding: 3vmin;
  }
  .mi-modal {
    width: min(92vw, 760px);
    max-height: 88vh;
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 2.6vmin;
    display: flex;
    flex-direction: column;
    gap: 1.4vmin;
    box-shadow: 0 2vmin 6vmin rgba(0, 0, 0, 0.7);
    color: var(--text);
  }
  .mi-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .mi-title {
    display: inline-flex;
    align-items: center;
    gap: 1vmin;
    font-size: calc(3vmin * var(--font-scale, 1));
    font-weight: 700;
  }
  .mi-x {
    width: 5vmin;
    height: 5vmin;
    border-radius: 50%;
    background: var(--card-hi);
    display: grid;
    place-items: center;
  }
  .mi-bar {
    display: flex;
    gap: 1vmin;
    flex-wrap: wrap;
  }
  .mi-search,
  .mi-paste {
    display: flex;
    align-items: center;
    gap: 0.8vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 1.6vmin;
    padding: 0.7vmin 1.2vmin;
  }
  .mi-search {
    flex: 1;
    min-width: 240px;
  }
  .mi-search input,
  .mi-paste input {
    flex: 1;
    background: none;
    border: 0;
    outline: 0;
    color: var(--text);
    font: inherit;
    font-size: calc(2.2vmin * var(--font-scale, 1));
    min-width: 0;
  }
  .mi-regions {
    display: flex;
    gap: 0.6vmin;
  }
  .mi-regions button,
  .mi-go {
    display: inline-flex;
    align-items: center;
    gap: 0.5vmin;
    padding: 0.7vmin 1.4vmin;
    border-radius: 1.4vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
    color: var(--dim);
    font-size: calc(2.05vmin * var(--font-scale, 1));
    font-weight: 700;
  }
  .mi-regions button.on,
  .mi-go {
    background: var(--accent);
    color: #000;
    border-color: transparent;
  }
  .mi-go:disabled {
    opacity: 0.45;
  }
  .mi-ok {
    font-size: calc(2.1vmin * var(--font-scale, 1));
    color: var(--ok);
    font-weight: 600;
  }
  .mi-err {
    font-size: calc(2.1vmin * var(--font-scale, 1));
    color: var(--bad);
    font-weight: 600;
  }
  .mi-list {
    flex: 1 1 0;
    min-height: 22vmin;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.8vmin;
  }
  .mi-row {
    display: flex;
    align-items: center;
    gap: 1.2vmin;
    padding: 1vmin 1.4vmin;
    border-radius: 1.6vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
  }
  .mi-dot {
    width: 2vmin;
    height: 2vmin;
    border-radius: 50%;
    flex: none;
  }
  .mi-name {
    flex: 1;
    min-width: 0;
    font-size: calc(2.25vmin * var(--font-scale, 1));
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .mi-btn {
    padding: 0.65vmin 1.3vmin;
    border-radius: 1.2vmin;
    background: rgba(255, 255, 255, 0.1);
    color: var(--text);
    font-size: calc(2vmin * var(--font-scale, 1));
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .mi-btn.add {
    background: var(--accent);
    color: #000;
  }
  .mi-empty {
    margin: auto;
    color: var(--dim);
    font-size: calc(2.3vmin * var(--font-scale, 1));
  }
</style>
