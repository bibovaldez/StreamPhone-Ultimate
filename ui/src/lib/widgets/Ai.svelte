<script lang="ts">
  import { t } from '../strings';
  import { Check, ChevronRight, Copy, ExternalLink, FolderOpen, Loader2, Trash2, X } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import type { AiSession, AiSessions, WidgetDef } from '../types';

  let { def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('ai.sessions'));

  const data = $derived(conn.data['ai.sessions'] as AiSessions | undefined);
  const sessions = $derived(data?.sessions ?? []);
  const waitingCount = $derived(sessions.filter((s) => s.status === 'waiting' || !!s.request).length);
  const canAnswer = $derived(def.config?.approve !== false);
  const title = $derived((def.config?.title as string) || t('AI relace'));

  const tools: Record<string, string> = {
    claude: 'Claude',
    codex: 'Codex',
    gemini: 'Gemini',
    cursor: 'Cursor',
    copilot: 'Copilot',
    aider: 'Aider',
    opencode: 'opencode',
  };
  const toolName = (source: string) => tools[source] ?? source;

  // Looked up when shown, so the texts follow a language change.
  const labels = { idle: 'Připraveno', working: 'Pracuje', waiting: 'Čeká na tebe', done: 'Hotovo' };

  // "před 3 min": refreshed twice a minute.
  let now = $state(Date.now());
  $effect(() => {
    const timer = setInterval(() => (now = Date.now()), 30000);
    return () => clearInterval(timer);
  });
  function ago(at: number) {
    const min = Math.floor(Math.max(0, now - at) / 60000);
    if (min < 1) return t('teď');
    if (min < 60) return `${min} min`;
    return `${Math.floor(min / 60)} h`;
  }

  function exactTime(at: number) {
    try {
      return new Date(at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
    } catch {
      return '';
    }
  }

  function vibrate(pattern: number[]) {
    try {
      navigator.vibrate?.(pattern);
    } catch {
      /* not supported */
    }
  }

  // Buzz when a session asks for permission (long) or finishes (two short).
  let seen: { asked: number; finished: number } | undefined;
  $effect(() => {
    if (!data) return;
    if (seen) {
      if (data.asked > seen.asked) vibrate([400, 150, 400]);
      else if (data.finished > seen.finished) vibrate([120, 100, 120]);
    }
    seen = { asked: data.asked, finished: data.finished };
  });

  let sent = $state<number | null>(null);
  let selectedId = $state<string | null>(null);
  let popupBusy = $state<'focus' | 'dismiss' | null>(null);
  let popupMsg = $state<string | null>(null);
  let copied = $state(false);

  const selected = $derived<AiSession | null>(
    selectedId ? (sessions.find((s) => s.id === selectedId) ?? null) : null,
  );

  function openSession(s: AiSession) {
    buzz();
    selectedId = s.id;
    popupMsg = null;
    copied = false;
  }

  function closePopup() {
    selectedId = null;
    popupMsg = null;
    popupBusy = null;
    copied = false;
  }

  async function decide(request: number, allow: boolean, e?: Event) {
    e?.stopPropagation();
    buzz(allow ? 12 : 30);
    sent = request;
    const res = await conn.action({ do: 'ai.decide', request, allow });
    if (!res.ok && sent === request) {
      sent = null;
      popupMsg = res.error || 'Could not send decision';
    }
  }

  async function focusSession(s: AiSession) {
    if (popupBusy) return;
    buzz();
    popupBusy = 'focus';
    popupMsg = null;
    const res = await conn.action({ do: 'ai.focus', id: s.id });
    popupBusy = null;
    if (res.ok) {
      popupMsg = 'Focused window on PC';
    } else {
      popupMsg = res.error || 'Could not find an open window';
    }
  }

  async function dismissSession(s: AiSession) {
    if (popupBusy) return;
    buzz(25);
    popupBusy = 'dismiss';
    const res = await conn.action({ do: 'ai.dismiss', id: s.id });
    popupBusy = null;
    if (res.ok) {
      closePopup();
    } else {
      popupMsg = res.error || 'Could not dismiss session';
    }
  }

  async function copySessionDetail(s: AiSession) {
    buzz();
    const text = [s.project, s.cwd, s.title, s.request?.detail || s.detail].filter(Boolean).join('\n');
    try {
      await navigator.clipboard?.writeText(text);
      copied = true;
      setTimeout(() => (copied = false), 1800);
    } catch {
      popupMsg = 'Clipboard unavailable';
    }
  }
</script>

<div class="card ai">
  <div class="head">
    <span class="label">
      {title}
      {#if waitingCount > 0}
        <span class="wait-badge">{waitingCount}</span>
      {/if}
    </span>
    <span class="label count">{sessions.length || ''}</span>
  </div>

  <div class="list">
    {#each sessions as s (s.id)}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        class="session {s.status}"
        class:asking={!!s.request}
        role="button"
        tabindex="0"
        onclick={() => openSession(s)}
        onkeydown={(e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            openSession(s);
          }
        }}
      >
        <div class="line">
          <i class="state"></i>
          <span class="project">{s.project || t('Relace')}</span>
          <span class="tool-tag {s.source}">{toolName(s.source)}</span>
          <span class="status">{t(labels[s.status])}</span>
          <span class="when">{ago(s.updatedAt)}</span>
          <span class="chev" aria-hidden="true"><ChevronRight size="2.4vmin" /></span>
        </div>
        {#if s.title}
          <div class="title">{s.title}</div>
        {/if}

        {#if s.request}
          <div class="ask">
            <div class="tool">{s.request.tool}</div>
            {#if s.request.detail}
              <div class="what">{s.request.detail}</div>
            {/if}
            {#if canAnswer}
              <div class="buttons">
                <button class="deny" disabled={sent === s.request.id} onclick={(e) => decide(s.request!.id, false, e)}>
                  <X size="4vmin" strokeWidth={2.8} />{t('Zamítnout')}
                </button>
                <button class="allow" disabled={sent === s.request.id} onclick={(e) => decide(s.request!.id, true, e)}>
                  <Check size="4vmin" strokeWidth={2.8} />{t('Povolit')}
                </button>
              </div>
            {/if}
          </div>
        {:else if s.detail}
          <div class="detail">{s.detail}</div>
        {/if}
      </div>
    {:else}
      <div class="empty">{t('Žádná relace neběží')}</div>
    {/each}
  </div>
</div>

{#if selected}
  <div class="ai-modal-bg" role="presentation" onclick={closePopup}>
    <div
      class="ai-modal {selected.status}"
      role="dialog"
      aria-modal="true"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.key === 'Escape' && closePopup()}
    >
      <div class="m-head">
        <div class="m-badges">
          <i class="state"></i>
          <span class="tool-tag {selected.source}">{toolName(selected.source)}</span>
          <span class="status">{t(labels[selected.status])}</span>
        </div>
        <button class="m-close" aria-label="Close" onclick={closePopup}>
          <X size="3.2vmin" />
        </button>
      </div>

      <div class="m-proj">{selected.project || t('Relace')}</div>

      {#if selected.cwd}
        <div class="m-cwd"><FolderOpen size="2.2vmin" /> <span>{selected.cwd}</span></div>
      {/if}

      <div class="m-time">Updated {ago(selected.updatedAt)} · {exactTime(selected.updatedAt)}</div>

      {#if selected.title}
        <div class="m-section">
          <div class="m-label">Task</div>
          <div class="m-text">{selected.title}</div>
        </div>
      {/if}

      {#if selected.request}
        <div class="m-section ask-box">
          <div class="m-label">Permission Request · {selected.request.tool}</div>
          {#if selected.request.detail}
            <div class="m-code">{selected.request.detail}</div>
          {/if}
          {#if canAnswer}
            <div class="buttons">
              <button class="deny" disabled={sent === selected.request.id} onclick={() => decide(selected.request!.id, false)}>
                <X size="3.6vmin" strokeWidth={2.8} />{t('Zamítnout')}
              </button>
              <button class="allow" disabled={sent === selected.request.id} onclick={() => decide(selected.request!.id, true)}>
                <Check size="3.6vmin" strokeWidth={2.8} />{t('Povolit')}
              </button>
            </div>
          {/if}
        </div>
      {:else if selected.detail}
        <div class="m-section">
          <div class="m-label">Latest Activity</div>
          <div class="m-code">{selected.detail}</div>
        </div>
      {/if}

      {#if popupMsg}
        <div class="m-msg">{popupMsg}</div>
      {/if}

      <div class="m-actions">
        <button class="act-btn primary" disabled={popupBusy !== null} onclick={() => focusSession(selected)}>
          {#if popupBusy === 'focus'}
            <Loader2 size="2.6vmin" class="spin" />
          {:else}
            <ExternalLink size="2.6vmin" />
          {/if}
          <span>Focus Window</span>
        </button>
        <button class="act-btn" onclick={() => copySessionDetail(selected)}>
          {#if copied}
            <Check size="2.6vmin" />
            <span>Copied</span>
          {:else}
            <Copy size="2.6vmin" />
            <span>Copy</span>
          {/if}
        </button>
        <button class="act-btn danger" disabled={popupBusy !== null} onclick={() => dismissSession(selected)}>
          {#if popupBusy === 'dismiss'}
            <Loader2 size="2.6vmin" class="spin" />
          {:else}
            <Trash2 size="2.6vmin" />
          {/if}
          <span>Dismiss</span>
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .ai {
    display: flex;
    flex-direction: column;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .head .label {
    display: inline-flex;
    align-items: center;
    gap: 0.8vmin;
  }
  .wait-badge {
    display: inline-grid;
    place-items: center;
    min-width: 3vmin;
    height: 3vmin;
    padding: 0 0.8vmin;
    border-radius: 99px;
    background: var(--warn);
    color: #000;
    font-size: 1.85vmin;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
  }
  .list {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    margin-top: 1vmin;
    scrollbar-width: none;
  }
  .list::-webkit-scrollbar {
    display: none;
  }
  .session {
    --tone: var(--mute);
    padding: 1.5vmin 1vmin;
    margin: 0 -1vmin;
    border-radius: 1.6vmin;
    border-bottom: 1px solid var(--line);
    cursor: pointer;
    transition: background 0.16s, transform 0.15s;
  }
  .session:active {
    background: var(--card-hi);
    transform: scale(0.985);
  }
  .session:last-child {
    border-bottom: 0;
  }
  .working {
    --tone: var(--accent);
  }
  .waiting {
    --tone: var(--warn);
  }
  .done {
    --tone: var(--ok);
  }
  .line {
    display: flex;
    align-items: center;
    white-space: nowrap;
  }
  .state {
    width: 1.8vmin;
    height: 1.8vmin;
    flex: none;
    margin-right: 1.4vmin;
    border-radius: 50%;
    background: var(--tone);
  }
  .working .state,
  .waiting .state {
    animation: pulse 1.4s ease-in-out infinite;
  }
  .project {
    font-weight: 700;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tool-tag {
    flex: none;
    margin-left: 1.2vmin;
    padding: 0 1.2vmin;
    border-radius: 2vmin;
    background: var(--line);
    color: var(--dim);
    font-size: 2.2vmin;
    font-weight: 700;
    line-height: 1.7;
  }
  .tool-tag.claude {
    background: rgba(217, 119, 87, 0.22);
    color: #e8956f;
  }
  .tool-tag.codex {
    background: rgba(16, 163, 127, 0.22);
    color: #2fc9a0;
  }
  .tool-tag.gemini {
    background: rgba(66, 133, 244, 0.22);
    color: #7fb0ff;
  }
  .tool-tag.cursor {
    background: rgba(168, 85, 247, 0.22);
    color: #c084fc;
  }
  .status {
    margin-left: 1.4vmin;
    font-size: 2.45vmin;
    font-weight: 700;
    color: var(--tone);
    flex: none;
  }
  .when {
    margin-left: auto;
    padding-left: 1.2vmin;
    font-size: 2.35vmin;
    color: var(--mute);
    flex: none;
    font-variant-numeric: tabular-nums;
  }
  .chev {
    display: inline-flex;
    align-items: center;
    margin-left: 0.4vmin;
    color: var(--mute);
    opacity: 0.7;
    flex: none;
  }
  .title,
  .detail {
    margin-left: 3.2vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 2.85vmin;
  }
  .title {
    color: var(--dim);
  }
  .detail {
    color: var(--mute);
    font-family: ui-monospace, 'Cascadia Mono', 'Roboto Mono', Consolas, monospace;
    font-size: 2.45vmin;
    margin-top: 0.3vmin;
  }
  .ask {
    margin-top: 1.4vmin;
    padding: 2vmin 2.2vmin;
    border-radius: 2.4vmin;
    background: var(--line);
  }
  .tool {
    font-weight: 700;
  }
  .what {
    margin-top: 0.4vmin;
    color: var(--dim);
    font-family: ui-monospace, 'Cascadia Mono', 'Roboto Mono', Consolas, monospace;
    font-size: 2.6vmin;
    line-height: 1.35;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-all;
  }
  .buttons {
    display: flex;
    margin-top: 1.6vmin;
  }
  .buttons button {
    flex: 1;
    height: 7.8vmin;
    border-radius: 2vmin;
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: 700;
    color: #fff;
    transition: transform 0.4s var(--spring), opacity 0.2s;
  }
  .buttons button :global(svg) {
    margin-right: 1vmin;
  }
  .buttons button:active {
    transform: scale(0.95);
    transition: transform 0.07s;
  }
  .buttons button:disabled {
    opacity: 0.4;
  }
  .deny {
    background: var(--bad);
    margin-right: 1.6vmin;
  }
  .allow {
    background: var(--ok);
  }
  .empty {
    color: var(--mute);
    padding-top: 1.4vmin;
  }

  /* Session Detail & Quick Actions Pop-up */
  .ai-modal-bg {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: rgba(0, 0, 0, 0.76);
    -webkit-backdrop-filter: blur(10px);
    backdrop-filter: blur(10px);
    display: grid;
    place-items: center;
    padding: 3vmin;
  }
  .ai-modal {
    --tone: var(--mute);
    width: min(92vw, 620px);
    max-height: 86vh;
    overflow-y: auto;
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 2.8vmin 3vmin;
    color: var(--text);
    box-shadow: 0 2vmin 6vmin rgba(0, 0, 0, 0.72);
    display: flex;
    flex-direction: column;
    gap: 1.4vmin;
  }
  .m-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .m-badges {
    display: inline-flex;
    align-items: center;
  }
  .m-badges .tool-tag {
    margin-left: 0;
  }
  .m-close {
    width: 5.2vmin;
    height: 5.2vmin;
    border-radius: 50%;
    background: var(--card-hi);
    display: grid;
    place-items: center;
    color: var(--dim);
  }
  .m-proj {
    font-size: calc(4.2vmin * var(--font-scale, 1));
    font-weight: 800;
    letter-spacing: -0.02em;
    line-height: 1.15;
  }
  .m-cwd {
    display: flex;
    align-items: center;
    gap: 0.8vmin;
    font-size: calc(2.15vmin * var(--font-scale, 1));
    color: var(--dim);
    font-family: ui-monospace, 'Cascadia Mono', 'Roboto Mono', Consolas, monospace;
    word-break: break-all;
  }
  .m-time {
    font-size: calc(2.1vmin * var(--font-scale, 1));
    color: var(--mute);
    font-variant-numeric: tabular-nums;
  }
  .m-section {
    background: var(--card-hi);
    border: 1px solid var(--line);
    border-radius: 1.8vmin;
    padding: 1.6vmin 1.8vmin;
  }
  .m-section.ask-box {
    border-color: color-mix(in srgb, var(--warn) 55%, var(--line));
  }
  .m-label {
    font-size: calc(1.85vmin * var(--font-scale, 1));
    font-weight: 750;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--accent);
    margin-bottom: 0.6vmin;
  }
  .m-text {
    font-size: calc(2.7vmin * var(--font-scale, 1));
    line-height: 1.35;
    color: var(--text);
  }
  .m-code {
    font-family: ui-monospace, 'Cascadia Mono', 'Roboto Mono', Consolas, monospace;
    font-size: calc(2.35vmin * var(--font-scale, 1));
    line-height: 1.4;
    color: var(--dim);
    white-space: pre-wrap;
    word-break: break-word;
    max-height: 22vmin;
    overflow-y: auto;
  }
  .m-msg {
    font-size: calc(2.2vmin * var(--font-scale, 1));
    font-weight: 600;
    color: var(--accent);
  }
  .m-actions {
    display: grid;
    grid-template-columns: 1.35fr 1fr 1fr;
    gap: 1.2vmin;
    margin-top: 0.4vmin;
  }
  .act-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.8vmin;
    height: 6.8vmin;
    padding: 0 1.4vmin;
    border-radius: 1.8vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
    color: var(--text);
    font-size: calc(2.35vmin * var(--font-scale, 1));
    font-weight: 700;
    transition: transform 0.16s, opacity 0.16s;
  }
  .act-btn:active {
    transform: scale(0.96);
  }
  .act-btn:disabled {
    opacity: 0.5;
  }
  .act-btn.primary {
    background: var(--accent);
    color: #000;
    border-color: transparent;
  }
  .act-btn.danger {
    background: rgba(255, 69, 58, 0.18);
    border-color: rgba(255, 69, 58, 0.45);
    color: var(--bad);
  }
  .act-btn :global(.spin) {
    animation: spin 0.75s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes pulse {
    50% {
      opacity: 0.3;
    }
  }
</style>
