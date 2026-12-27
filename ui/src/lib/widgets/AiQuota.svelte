<script lang="ts">
  import { buzz, conn } from '../conn.svelte';
  import type { AiSessions, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('ai.sessions'));
  const aiData = $derived(conn.data['ai.sessions'] as AiSessions | undefined);

  const PROVIDERS: Record<string, { name: string; color: string; defaultPlan: string; defaultWindow: string }> = {
    claude: { name: 'Claude', color: '#e07a52', defaultPlan: 'Max 5x', defaultWindow: '5 hours' },
    codex: { name: 'Codex', color: '#34d399', defaultPlan: 'Pro', defaultWindow: '5 hours' },
    antigravity: { name: 'Antigravity', color: '#38bdf8', defaultPlan: 'Ultra', defaultWindow: '5 hours' },
    gemini: { name: 'Gemini', color: '#818cf8', defaultPlan: 'Pro', defaultWindow: '24 hours' },
  };

  const providerKey = $derived(((def.config?.provider as string) || 'claude').toLowerCase());
  const meta = $derived(PROVIDERS[providerKey] ?? PROVIDERS.claude);
  const plan = $derived((def.config?.plan as string) || meta.defaultPlan);
  const windowLabel = $derived((def.config?.window as string) || meta.defaultWindow);

  // Live session count for this provider (if hooks are reporting sessions).
  const activeSessions = $derived.by(() => {
    const list = aiData?.sessions ?? [];
    return list.filter(
      (s) =>
        s.source.toLowerCase() === providerKey &&
        (s.status === 'working' || s.status === 'waiting' || s.status === 'idle'),
    );
  });

  // Base configured percent (or session-derived estimate when sessions are running).
  const basePct = $derived(
    typeof def.config?.usedPct === 'number' && Number.isFinite(def.config.usedPct)
      ? Math.min(100, Math.max(0, Math.round(def.config.usedPct)))
      : 34,
  );
  const usedPct = $derived(
    Math.min(100, basePct + (activeSessions.some((s) => s.status === 'working') ? 4 : 0)),
  );
  const leftPct = $derived(Math.max(0, 100 - usedPct));
  const resetText = $derived((def.config?.resetsIn as string) || '2h 10m');

  const barColor = $derived(
    usedPct >= 90 ? 'var(--bad)' : usedPct >= 75 ? 'var(--warn)' : meta.color,
  );

  function onTap() {
    buzz();
    const active = activeSessions[0];
    if (active) {
      conn.action({ do: 'ai.focus', id: active.id });
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
<div class="card quota" onclick={onTap}>
  <div class="q-head">
    <div class="q-left">
      <span class="q-ico" style="--p-color:{meta.color}" aria-hidden="true">
        {#if providerKey === 'claude'}
          <svg viewBox="0 0 24 24" fill="none">
            <g stroke="currentColor" stroke-width="2" stroke-linecap="round">
              <line x1="12" y1="3" x2="12" y2="21" />
              <line x1="3" y1="12" x2="21" y2="12" />
              <line x1="5.6" y1="5.6" x2="18.4" y2="18.4" />
              <line x1="18.4" y1="5.6" x2="5.6" y2="18.4" />
            </g>
          </svg>
        {:else}
          <svg viewBox="0 0 24 24" fill="currentColor">
            <path d="M12 2L14.8 9.2L22 12L14.8 14.8L12 22L9.2 14.8L2 12L9.2 9.2L12 2Z" />
          </svg>
        {/if}
      </span>
      <span class="q-name">{meta.name}</span>
      <span class="q-plan">{plan}</span>
      {#if activeSessions.length > 0}
        <span class="q-live" title="{activeSessions.length} active"></span>
      {/if}
    </div>
    <div class="q-right">
      <span class="q-pct">{usedPct}%</span>
      <span class="q-win">{windowLabel}</span>
    </div>
  </div>

  <div class="q-track" aria-label="{usedPct}% used">
    <div class="q-fill" style="width:{usedPct}%;background:{barColor}"></div>
    <span class="q-tick" aria-hidden="true"></span>
  </div>

  <div class="q-foot">
    <span>{usedPct}% used · {leftPct}% left · resets in {resetText}</span>
  </div>
</div>

<style>
  .quota {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: 2.5vmin 3vmin;
    min-width: 0;
    min-height: 0;
    cursor: pointer;
  }
  .q-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1vmin;
    min-width: 0;
  }
  .q-left {
    display: flex;
    align-items: center;
    gap: 1.1vmin;
    min-width: 0;
  }
  .q-ico {
    width: 4.2vmin;
    height: 4.2vmin;
    border-radius: 1.1vmin;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.08);
    color: var(--p-color);
    display: grid;
    place-items: center;
    flex: none;
  }
  .q-ico svg {
    width: 2.5vmin;
    height: 2.5vmin;
    display: block;
  }
  .q-name {
    font-size: calc(2.7vmin * var(--font-scale, 1));
    font-weight: 700;
    color: var(--text);
    white-space: nowrap;
  }
  .q-plan {
    padding: 0.25vmin 0.9vmin;
    border-radius: 0.8vmin;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.08);
    color: var(--dim);
    font-size: calc(1.75vmin * var(--font-scale, 1));
    font-weight: 600;
    white-space: nowrap;
  }
  .q-live {
    width: 1.1vmin;
    height: 1.1vmin;
    border-radius: 50%;
    background: #30d158;
    box-shadow: 0 0 0.8vmin #30d158;
    flex: none;
  }
  .q-right {
    display: flex;
    align-items: baseline;
    gap: 0.9vmin;
    flex: none;
  }
  .q-pct {
    font-size: calc(3.2vmin * var(--font-scale, 1));
    font-weight: 700;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  .q-win {
    font-size: calc(1.95vmin * var(--font-scale, 1));
    color: var(--dim);
  }
  .q-track {
    position: relative;
    height: 1.45vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.09);
    overflow: hidden;
    margin: 1.2vmin 0;
  }
  .q-fill {
    height: 100%;
    border-radius: 99px;
    transition: width 0.45s ease;
  }
  .q-tick {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 78%;
    width: 1.5px;
    background: rgba(255, 255, 255, 0.16);
  }
  .q-foot {
    font-size: calc(1.95vmin * var(--font-scale, 1));
    color: var(--dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
