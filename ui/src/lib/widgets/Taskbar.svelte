<script lang="ts">
  import { AppWindow, Loader2, X } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import Glyph from '../Glyph.svelte';
  import { iconForApp } from '../icons';
  import { color } from '../theme';
  import type { RunningWindow, WidgetDef } from '../types';

  let { def, grid = { cols: 12, rows: 6 } }: { def: WidgetDef; grid?: { cols: number; rows: number } } = $props();

  $effect(() => conn.subscribe('system.windows'));

  const windows = $derived((conn.data['system.windows'] as RunningWindow[] | undefined) ?? []);
  const wNorm = $derived((def.w * 12) / grid.cols);
  const hNorm = $derived((def.h * 6) / grid.rows);
  // Wide short widgets render as a Windows-style horizontal dock; taller widgets show full window titles.
  const dockMode = $derived(def.config?.layout === 'dock' || (def.config?.layout !== 'list' && wNorm >= 6 && hNorm <= 2.4));

  let loadingHwnd = $state<number | null>(null);

  async function focusWin(w: RunningWindow) {
    if (loadingHwnd === w.hwnd) return;
    buzz();
    loadingHwnd = w.hwnd;
    const minSpin = new Promise((r) => setTimeout(r, 240));
    await Promise.all([conn.action({ do: 'window.focus', hwnd: w.hwnd }), minSpin]);
    if (loadingHwnd === w.hwnd) loadingHwnd = null;
  }

  async function closeWin(e: Event, w: RunningWindow) {
    e.stopPropagation();
    if (loadingHwnd === w.hwnd) return;
    buzz(25);
    loadingHwnd = w.hwnd;
    const minSpin = new Promise((r) => setTimeout(r, 240));
    await Promise.all([conn.action({ do: 'window.close', hwnd: w.hwnd }), minSpin]);
    if (loadingHwnd === w.hwnd) loadingHwnd = null;
  }
</script>

<div class="card taskbar" class:dock={dockMode}>
  {#if !dockMode}
    <div class="head">
      <span class="label"><AppWindow size="2.4vmin" /> Running Apps</span>
      <span class="cnt">{windows.length}</span>
    </div>
  {/if}

  {#if windows.length > 0}
    <div class="items" class:dock-items={dockMode}>
      {#each windows as w (w.hwnd)}
        {@const visual = iconForApp(w.exe || w.appName || w.title)}
        {@const tint = color(visual.color) ?? '#38bdf8'}
        <div
          class="item"
          class:active={w.active}
          class:minimized={w.minimized}
          role="button"
          tabindex="0"
          title="{w.appName} — {w.title}"
          onclick={() => focusWin(w)}
          onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && focusWin(w)}
        >
          <span class="badge" style="--tint:{tint}">
            {#if loadingHwnd === w.hwnd}
              <Loader2 size={dockMode ? '4.2vmin' : '3.4vmin'} class="spin" />
            {:else}
              <Glyph name={visual.icon} size={dockMode ? '4.4vmin' : '3.6vmin'} />
            {/if}
          </span>
          <div class="meta">
            <span class="app">{w.appName}</span>
            {#if !dockMode}
              <span class="title">{w.title}</span>
            {/if}
          </div>
          {#if !dockMode}
            <button class="close-x" aria-label="Close {w.appName}" onclick={(e) => closeWin(e, w)}>
              <X size="2.4vmin" />
            </button>
          {/if}
          <i class="pill" class:on={w.active} class:min={w.minimized}></i>
        </div>
      {/each}
    </div>
  {:else}
    <div class="empty">No open Windows apps</div>
  {/if}
</div>

<style>
  .taskbar {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .taskbar.dock {
    justify-content: center;
    padding: 1.2vmin 1.6vmin;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1vmin;
  }
  .label {
    display: inline-flex;
    align-items: center;
    gap: 0.7vmin;
  }
  .cnt {
    font-size: 2vmin;
    font-weight: 700;
    padding: 0.25vmin 1vmin;
    border-radius: 99px;
    background: var(--card-hi);
    color: var(--accent);
  }
  .items {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.9vmin;
  }
  .items.dock-items {
    flex-direction: row;
    align-items: stretch;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    gap: 1.1vmin;
  }
  .items.dock-items::-webkit-scrollbar {
    display: none;
  }
  .item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 1.3vmin;
    padding: 1vmin 1.3vmin;
    border-radius: 1.8vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
    cursor: pointer;
    transition: transform 0.14s ease, border-color 0.2s, background 0.2s;
  }
  .dock-items .item {
    flex: 0 0 auto;
    min-width: 11.5vmin;
    max-width: 18vmin;
    flex-direction: column;
    justify-content: center;
    gap: 0.65vmin;
    padding: 1vmin 1.4vmin 1.4vmin;
  }
  .item:active {
    transform: scale(0.95);
  }
  .item.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, var(--card-hi));
    box-shadow: 0 0 1.6vmin color-mix(in srgb, var(--accent) 28%, transparent);
  }
  .item.minimized {
    opacity: 0.62;
  }
  .badge {
    width: 6.2vmin;
    height: 6.2vmin;
    flex: none;
    border-radius: 1.7vmin;
    display: grid;
    place-items: center;
    color: #fff;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.24) 0%, rgba(255, 255, 255, 0) 70%), var(--tint);
    box-shadow: 0 0.5vmin 1.4vmin rgba(0, 0, 0, 0.35);
  }
  .badge :global(.spin) {
    animation: spin 0.72s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .dock-items .badge {
    width: 7vmin;
    height: 7vmin;
  }
  .meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .dock-items .meta {
    flex: none;
    width: 100%;
    text-align: center;
  }
  .app {
    font-size: calc(2.55vmin * var(--font-scale, 1));
    font-weight: 700;
    letter-spacing: -0.01em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .dock-items .app {
    font-size: calc(2.15vmin * var(--font-scale, 1));
  }
  .title {
    font-size: calc(2.05vmin * var(--font-scale, 1));
    color: var(--dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: 0.15vmin;
  }
  .close-x {
    flex: none;
    width: 4.4vmin;
    height: 4.4vmin;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.08);
    color: var(--dim);
    display: grid;
    place-items: center;
  }
  .close-x:active {
    background: var(--bad);
    color: #fff;
  }
  .pill {
    position: absolute;
    left: 50%;
    bottom: 0.45vmin;
    transform: translateX(-50%);
    height: 0.5vmin;
    width: 2.4vmin;
    border-radius: 99px;
    background: var(--mute);
    transition: width 0.2s, background 0.2s;
  }
  .pill.on {
    width: 5vmin;
    background: var(--accent);
    box-shadow: 0 0 0.9vmin var(--accent);
  }
  .pill.min {
    width: 1.4vmin;
    opacity: 0.45;
  }
  .empty {
    margin: auto;
    font-size: 2.4vmin;
    color: var(--mute);
  }
</style>
