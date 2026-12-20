<script lang="ts">
  import { Bell, BellOff, CheckCheck, Mail, MessageSquare, Trash2, Volume2, VolumeX, X } from '@lucide/svelte';
  import { alerts } from '../alerts.svelte';
  import { buzz, conn } from '../conn.svelte';
  import { t } from '../strings';
  import type { DesktopNotification, NotificationFeed, WidgetDef } from '../types';

  let { def: _def }: { def: WidgetDef } = $props();

  $effect(() => conn.subscribe('system.notifications'));

  const feed = $derived(conn.data['system.notifications'] as NotificationFeed | undefined);
  let filter = $state<'all' | 'messaging'>('all');

  let now = $state(Date.now());
  $effect(() => {
    const timer = setInterval(() => (now = Date.now()), 30000);
    return () => clearInterval(timer);
  });

  const items = $derived.by(() => {
    const list = [...(feed?.items ?? [])].sort((a, b) => b.ts - a.ts);
    if (filter === 'messaging') {
      return list.filter((it) => it.category === 'messaging');
    }
    return list;
  });

  function ago(ts: number): string {
    const min = Math.floor(Math.max(0, now - ts) / 60000);
    if (min < 1) return t('teď');
    if (min < 60) return `${min}m`;
    const hr = Math.floor(min / 60);
    if (hr < 24) return `${hr}h`;
    return `${Math.floor(hr / 24)}d`;
  }

  function appBadge(item: DesktopNotification): { bg: string; fg: string; short: string } {
    const key = `${item.app} ${item.appId}`.toLowerCase();
    if (key.includes('teams')) return { bg: 'rgba(98, 100, 167, 0.25)', fg: '#8b8df2', short: 'T' };
    if (key.includes('slack')) return { bg: 'rgba(224, 30, 90, 0.22)', fg: '#f472b6', short: 'S' };
    if (key.includes('discord')) return { bg: 'rgba(88, 101, 242, 0.25)', fg: '#818cf8', short: 'D' };
    if (key.includes('messenger')) return { bg: 'rgba(0, 132, 255, 0.24)', fg: '#60a5fa', short: 'M' };
    if (key.includes('whatsapp')) return { bg: 'rgba(37, 211, 102, 0.22)', fg: '#4ade80', short: 'W' };
    if (key.includes('telegram')) return { bg: 'rgba(42, 171, 238, 0.24)', fg: '#38bdf8', short: 'TG' };
    if (key.includes('signal')) return { bg: 'rgba(58, 118, 240, 0.24)', fg: '#60a5fa', short: 'SG' };
    if (key.includes('zoom')) return { bg: 'rgba(45, 140, 255, 0.24)', fg: '#60a5fa', short: 'Z' };
    if (item.category === 'mail' || key.includes('outlook') || key.includes('mail')) {
      return { bg: 'rgba(14, 165, 233, 0.22)', fg: '#38bdf8', short: '@' };
    }
    const ch = (item.app || 'A').trim().slice(0, 1).toUpperCase();
    return { bg: 'rgba(148, 163, 184, 0.18)', fg: 'var(--dim)', short: ch || 'A' };
  }

  function markRead(id?: string) {
    buzz();
    conn.action(id ? { do: 'notify.mark_read', id } : { do: 'notify.mark_read' });
  }

  function dismiss(e: MouseEvent, id: string) {
    e.stopPropagation();
    buzz();
    conn.action({ do: 'notify.dismiss', id });
  }

  function clearAll() {
    buzz();
    conn.action({ do: 'notify.clear' });
  }

  function toggleSound() {
    buzz();
    alerts.updatePrefs({ soundEnabled: !alerts.prefs.soundEnabled });
  }
</script>

<div class="card notifs">
  <div class="head">
    <div class="title-wrap">
      <span class="label"><Bell size="2.2vmin" /> <span>{t('Oznámení')}</span></span>
      {#if (feed?.unreadCount ?? 0) > 0}
        <span class="unread-badge">{feed?.unreadCount}</span>
      {/if}
    </div>

    <div class="tools">
      <button
        class="ico-btn"
        class:muted={!alerts.prefs.soundEnabled}
        aria-label={alerts.prefs.soundEnabled ? t('Ztlumit zvuky') : t('Zvuky zapnuty')}
        title={alerts.prefs.soundEnabled ? t('Ztlumit zvuky') : t('Zvuky zapnuty')}
        onclick={toggleSound}
      >
        {#if alerts.prefs.soundEnabled}
          <Volume2 size="2.1vmin" />
        {:else}
          <VolumeX size="2.1vmin" />
        {/if}
      </button>

      {#if (feed?.unreadCount ?? 0) > 0}
        <button class="ico-btn" aria-label={t('Označit vše jako přečtené')} title={t('Označit vše jako přečtené')} onclick={() => markRead()}>
          <CheckCheck size="2.1vmin" />
        </button>
      {/if}

      {#if (feed?.items?.length ?? 0) > 0}
        <button class="ico-btn" aria-label={t('Vymazat vše')} title={t('Vymazat vše')} onclick={clearAll}>
          <Trash2 size="2.1vmin" />
        </button>
      {/if}
    </div>
  </div>

  <div class="filters">
    <button class="pill" class:active={filter === 'all'} onclick={() => { buzz(); filter = 'all'; }}>
      {t('Vše')}
    </button>
    <button class="pill" class:active={filter === 'messaging'} onclick={() => { buzz(); filter = 'messaging'; }}>
      <MessageSquare size="1.9vmin" /> <span>{t('Zprávy')}</span>
    </button>
    {#if feed?.listenerStatus && feed.listenerStatus !== 'active'}
      <span class="status-tag" class:warn={feed.listenerStatus === 'denied' || feed.listenerStatus === 'unavailable'}>
        {feed.listenerStatus}
      </span>
    {/if}
  </div>

  {#if feed?.dndActive}
    <div class="dnd-bar">
      <BellOff size="2vmin" /> <span>{t('Nerušit aktivní — zvuky jsou ztlumené')}</span>
    </div>
  {/if}

  <div class="list">
    {#each items as item (item.id)}
      {@const badge = appBadge(item)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="row"
        class:unread={!item.read}
        role="button"
        tabindex="0"
        onclick={() => !item.read && markRead(item.id)}
        onkeydown={(e) => {
          if ((e.key === 'Enter' || e.key === ' ') && !item.read) markRead(item.id);
        }}
      >
        <div class="app-ico" style="background:{badge.bg};color:{badge.fg}">
          {#if item.category === 'mail'}
            <Mail size="2.2vmin" />
          {:else}
            <span>{badge.short}</span>
          {/if}
        </div>

        <div class="content">
          <div class="row-top">
            <span class="app-name">
              {#if !item.read}<i class="u-dot"></i>{/if}
              {item.app}
            </span>
            <span class="age">{ago(item.ts)}</span>
          </div>
          <div class="n-title">{item.title}</div>
          {#if item.body}
            <div class="n-body">{item.body}</div>
          {/if}
        </div>

        <button class="dismiss" aria-label="Dismiss" onclick={(e) => dismiss(e, item.id)}>
          <X size="2.1vmin" />
        </button>
      </div>
    {:else}
      <div class="empty">
        <Bell size="4.6vmin" />
        {#if feed && (feed.listenerStatus === 'unavailable' || feed.listenerStatus === 'denied')}
          <div class="e-title">{t('Sledování oznámení není dostupné')}</div>
          <div class="e-sub">
            Windows Notification access is {feed.listenerStatus}. You can still send custom alerts via <code>POST /api/notify</code>.
          </div>
        {:else}
          <div class="e-title">{t('Žádná oznámení')}</div>
          <div class="e-sub">
            Incoming messages from Teams, Slack, Discord, Messenger, WhatsApp, or <code>POST /api/notify</code> appear here.
          </div>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .notifs {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1vmin;
    flex: none;
  }
  .title-wrap {
    display: flex;
    align-items: center;
    min-width: 0;
  }
  .label {
    display: inline-flex;
    align-items: center;
  }
  .label span {
    margin-left: 0.7vmin;
  }
  .unread-badge {
    margin-left: 0.9vmin;
    padding: 0.15vmin 0.85vmin;
    border-radius: 99px;
    background: var(--accent);
    color: #000;
    font-size: 1.85vmin;
    font-weight: 800;
    line-height: 1.3;
  }
  .tools {
    display: flex;
    align-items: center;
    flex: none;
  }
  .ico-btn {
    width: 4.2vmin;
    height: 4.2vmin;
    margin-left: 0.6vmin;
    border-radius: 50%;
    background: var(--card-hi);
    color: var(--dim);
    display: grid;
    place-items: center;
  }
  .ico-btn.muted {
    color: var(--bad);
  }
  .filters {
    display: flex;
    align-items: center;
    margin-bottom: 1vmin;
    flex: none;
  }
  .pill {
    display: inline-flex;
    align-items: center;
    padding: 0.45vmin 1.25vmin;
    border-radius: 99px;
    background: var(--card-hi);
    color: var(--dim);
    font-size: 2vmin;
    font-weight: 650;
    margin-right: 0.7vmin;
  }
  .pill span {
    margin-left: 0.5vmin;
  }
  .pill.active {
    background: var(--accent);
    color: #000;
  }
  .status-tag {
    margin-left: auto;
    font-size: 1.8vmin;
    font-weight: 700;
    text-transform: uppercase;
    color: var(--mute);
  }
  .status-tag.warn {
    color: var(--warn);
  }
  .dnd-bar {
    display: flex;
    align-items: center;
    padding: 0.6vmin 1.1vmin;
    border-radius: 1.4vmin;
    background: rgba(255, 159, 10, 0.14);
    color: var(--warn);
    font-size: 2vmin;
    font-weight: 600;
    margin-bottom: 0.9vmin;
    flex: none;
  }
  .dnd-bar span {
    margin-left: 0.7vmin;
  }
  .list {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .list::-webkit-scrollbar {
    display: none;
  }
  .row {
    display: flex;
    align-items: flex-start;
    padding: 1.1vmin 1.2vmin;
    border-radius: 1.8vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
    margin-bottom: 0.85vmin;
    cursor: pointer;
    transition: background 0.18s;
  }
  .row:last-child {
    margin-bottom: 0;
  }
  .row.unread {
    border-color: rgba(10, 132, 255, 0.4);
  }
  .app-ico {
    width: 4.8vmin;
    height: 4.8vmin;
    border-radius: 1.3vmin;
    flex: none;
    display: grid;
    place-items: center;
    font-size: 2vmin;
    font-weight: 800;
    margin-right: 1.2vmin;
  }
  .content {
    flex: 1;
    min-width: 0;
  }
  .row-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 1.95vmin;
    color: var(--dim);
  }
  .app-name {
    display: inline-flex;
    align-items: center;
    font-weight: 700;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .u-dot {
    width: 1vmin;
    height: 1vmin;
    border-radius: 50%;
    background: var(--accent);
    margin-right: 0.6vmin;
    flex: none;
  }
  .age {
    color: var(--mute);
    font-size: 1.85vmin;
    margin-left: 0.8vmin;
    flex: none;
  }
  .n-title {
    font-size: 2.35vmin;
    font-weight: 650;
    color: var(--text);
    margin-top: 0.25vmin;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .n-body {
    font-size: 2.05vmin;
    color: var(--dim);
    margin-top: 0.25vmin;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .dismiss {
    width: 3.8vmin;
    height: 3.8vmin;
    border-radius: 50%;
    color: var(--mute);
    display: grid;
    place-items: center;
    flex: none;
    margin-left: 0.6vmin;
  }
  .dismiss:hover,
  .dismiss:active {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text);
  }
  .empty {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    color: var(--mute);
    padding: 2vmin;
  }
  .e-title {
    margin-top: 1vmin;
    font-size: 2.5vmin;
    font-weight: 650;
    color: var(--dim);
  }
  .e-sub {
    margin-top: 0.6vmin;
    font-size: 2vmin;
    line-height: 1.35;
    max-width: 90%;
  }
  .e-sub code {
    font-family: ui-monospace, Consolas, monospace;
    color: var(--accent);
  }
</style>
