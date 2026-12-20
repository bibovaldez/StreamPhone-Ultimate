<script lang="ts">
  import { AlertTriangle, Bell, CheckCircle2, Info, X } from '@lucide/svelte';
  import { alerts } from './alerts.svelte';
</script>

{#if alerts.toasts.length > 0}
  <div class="toast-stack" aria-live="polite">
    {#each alerts.toasts as item (item.id)}
      <div class="toast {item.level}" role="status">
        <span class="ico">
          {#if item.level === 'bad' || item.level === 'warn'}
            <AlertTriangle size="3.2vmin" />
          {:else if item.level === 'ok'}
            <CheckCircle2 size="3.2vmin" />
          {:else if item.source === 'Notificator'}
            <Bell size="3.2vmin" />
          {:else}
            <Info size="3.2vmin" />
          {/if}
        </span>
        <div class="copy">
          <div class="t-title">{item.title}</div>
          {#if item.body}<div class="t-body">{item.body}</div>{/if}
        </div>
        <button class="t-close" aria-label="Dismiss" onclick={() => alerts.dismiss(item.id)}>
          <X size="2.8vmin" />
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toast-stack {
    position: fixed;
    top: 1.8vmin;
    left: 50%;
    transform: translateX(-50%);
    z-index: 60;
    display: flex;
    flex-direction: column;
    gap: 1vmin;
    width: min(86vw, 560px);
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 1.6vmin;
    padding: 1.5vmin 2vmin;
    border-radius: 2.2vmin;
    background: rgba(11, 14, 23, 0.94);
    border: 1px solid var(--accent, #00e5ff);
    box-shadow: 0 1.4vmin 4vmin rgba(0, 0, 0, 0.65);
    backdrop-filter: blur(14px);
    color: #fff;
    animation: drop 0.25s ease-out;
  }
  .toast.warn {
    border-color: var(--warn, #f59e0b);
  }
  .toast.bad {
    border-color: var(--bad, #ef4444);
  }
  .toast.ok {
    border-color: var(--ok, #22c55e);
  }
  .ico {
    flex: none;
    color: var(--accent, #00e5ff);
    display: grid;
    place-items: center;
  }
  .toast.warn .ico {
    color: var(--warn, #f59e0b);
  }
  .toast.bad .ico {
    color: var(--bad, #ef4444);
  }
  .toast.ok .ico {
    color: var(--ok, #22c55e);
  }
  .copy {
    flex: 1;
    min-width: 0;
  }
  .t-title {
    font-size: 2.6vmin;
    font-weight: 750;
    line-height: 1.15;
  }
  .t-body {
    font-size: 2.2vmin;
    color: rgba(255, 255, 255, 0.78);
    margin-top: 0.3vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .t-close {
    flex: none;
    width: 4.8vmin;
    height: 4.8vmin;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
    display: grid;
    place-items: center;
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-1.6vmin) scale(0.96);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
</style>
