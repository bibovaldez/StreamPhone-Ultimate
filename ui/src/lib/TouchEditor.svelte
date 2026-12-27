<script lang="ts">
  import {
    Check,
    Copy,
    Download,
    FolderPlus,
    Grid3x3,
    Layers,
    Move,
    Palette,
    Plus,
    RotateCcw,
    Search,
    Sliders,
    Trash2,
    Upload,
    X,
  } from '@lucide/svelte';
  import { buzz, conn } from './conn.svelte';
  import { BUTTON_PRESETS, BUTTON_PRESET_CATEGORIES } from './buttonPresets';
  import Glyph from './Glyph.svelte';
  import { gridOf } from './grid';
  import { brands, iconForApp, iconGroups } from './icons';
  import {
    BUILTIN_PROFILES,
    createCustomProfile,
    deleteCustomProfile,
    ensureProfiles,
    exportConfigJson,
    importConfigJson,
    switchProfile,
  } from './profiles';
  import { color as resolveColor, presets, presetNames, type ThemeDef } from './theme';
  import PagePlannerModal from './PagePlannerModal.svelte';
  import type { Action, Config, DeckButton, PageDef, WidgetDef } from './types';

  let {
    pageIndex,
    onpage,
    onclose,
  }: {
    pageIndex: number;
    onpage: (i: number) => void;
    onclose: () => void;
  } = $props();

  type Panel = 'none' | 'library' | 'inspector' | 'pages' | 'profiles' | 'theme';
  let panel = $state<Panel>('none');
  let selectedId = $state<string | null>(null);
  let editingBtnIdx = $state<number | null>(null);
  let appSearch = $state('');
  let showAppPicker = $state(false);
  let newProfileName = $state('');
  let importText = $state('');
  let showImport = $state(false);
  let showPagePlanner = $state(false);
  let saveNotice = $state<string | null>(null);
  let presetCat = $state<'all' | 'media' | 'apps' | 'controls'>('all');
  let iconCat = $state('brands');
  let iconSearch = $state('');
  let confirmResetPages = $state(false);

  const visiblePresets = $derived(
    presetCat === 'all' ? BUTTON_PRESETS : BUTTON_PRESETS.filter((p) => p.category === presetCat),
  );
  const allPickerIcons = [...new Set(iconGroups.flatMap(([, list]) => list))];
  const visibleIcons = $derived.by(() => {
    const q = iconSearch.trim().toLowerCase();
    if (q) {
      return allPickerIcons
        .filter((name) => name.includes(q) || (brands[name]?.title ?? '').toLowerCase().includes(q))
        .slice(0, 60);
    }
    return (iconGroups.find(([g]) => g === iconCat)?.[1] ?? []).slice(0, 60);
  });

  const config = $derived(conn.config);
  const page = $derived(config?.pages[pageIndex] ?? config?.pages[0]);
  const grid = $derived(gridOf(page?.grid));
  const freeform = $derived(page?.layout === 'freeform');
  const selectedWidget = $derived(page?.widgets.find((w) => w.id === selectedId) ?? null);
  const profiles = $derived(config ? ensureProfiles(config) : []);

  const WIDGET_LIBRARY: { type: string; name: string; w: number; h: number; desc: string }[] = [
    { type: 'clock', name: 'Digital Clock', w: 4, h: 4, desc: 'Large clock & date' },
    { type: 'weather', name: 'Weather', w: 4, h: 3, desc: 'Live temperature & forecast' },
    { type: 'media', name: 'Music Player', w: 5, h: 4, desc: 'Album art, sessions & volume' },
    { type: 'soundboard', name: 'Soundboard SFX', w: 12, h: 6, desc: 'Prebuilt SFX pads + MyInstants downloader' },
    { type: 'visualizer', name: 'Audio Visualizer', w: 6, h: 3, desc: 'Live spectrum, wave & glow' },
    { type: 'metrics', name: 'CPU/GPU/RAM/Net', w: 6, h: 4, desc: '4-in-1 live stats + sparklines' },
    { type: 'notifications', name: 'Notifications Hub', w: 6, h: 6, desc: 'Messaging & app alerts' },
    { type: 'controls', name: 'Quick Controls', w: 6, h: 4, desc: 'Wi-Fi, Bluetooth, DND & brightness' },
    { type: 'taskbar', name: 'Running Apps Taskbar', w: 12, h: 2, desc: 'Live Windows apps — tap to open/swap' },
    { type: 'notificator', name: 'Sound Notificator', w: 4, h: 4, desc: 'Phone sound chimes & alerts' },
    { type: 'system', name: 'System Monitor', w: 3, h: 4, desc: 'CPU, RAM, GPU, Net, Battery' },
    { type: 'battery', name: 'Battery Monitor', w: 4, h: 3, desc: 'Charge %, power & time left' },
    { type: 'uptime', name: 'PC Uptime', w: 4, h: 2, desc: 'Time since Windows startup' },
    { type: 'fans', name: 'Fan Speeds', w: 4, h: 3, desc: 'CPU & GPU fan RPM / %' },
    { type: 'latency', name: 'Internet Latency', w: 4, h: 3, desc: 'Live ping, jitter & quality' },
    { type: 'wifi', name: 'Wi-Fi Signal', w: 4, h: 3, desc: 'SSID, signal % & link speed' },
    { type: 'top-cpu', name: 'Top CPU Apps', w: 4, h: 4, desc: 'Apps ranked by live CPU' },
    { type: 'top-ram', name: 'Top RAM Apps', w: 4, h: 4, desc: 'Apps ranked by memory' },
    { type: 'processes', name: 'Running Processes', w: 5, h: 3, desc: 'Switch to or close apps' },
    { type: 'deck', name: 'Button Deck', w: 6, h: 2, desc: 'Apps, shortcuts & macros' },
    { type: 'timer', name: 'Focus Timer', w: 3, h: 4, desc: 'Pomodoro work/break timer' },
    { type: 'todo', name: 'To-Do List', w: 4, h: 4, desc: 'Synced task checklist' },
    { type: 'calendar', name: 'Calendar', w: 4, h: 3, desc: 'Monthly calendar view' },
    { type: 'ai', name: 'AI Sessions', w: 4, h: 4, desc: 'Claude Code & Codex monitor' },
    { type: 'ai-quota', name: 'AI Quota (Claude)', w: 4, h: 2, desc: 'Claude / Codex usage bar & reset' },
    { type: 'onair', name: 'ON AIR Sign', w: 4, h: 3, desc: 'Live mic/cam indicator & full-screen sign' },
    { type: 'models', name: 'Local Models', w: 4, h: 4, desc: 'Ollama & LM Studio status' },
    { type: 'discord', name: 'Discord', w: 4, h: 4, desc: 'Friends & voice channels' },
  ];

  const COLORS = ['cyan', 'blue', 'indigo', 'purple', 'pink', 'red', 'orange', 'yellow', 'green', 'mint', 'teal', 'graphite', 'gray', 'white'];
  const ICONS = [
    'globe', 'compass', 'message', 'music', 'gamepad', 'code', 'video', 'folder',
    'terminal', 'activity', 'settings', 'lock', 'moon', 'power', 'rotate-cw',
    'scissors', 'play', 'mute', 'mic-off', 'volume-2', 'volume-1', 'search', 'sparkles', 'layers',
  ];

  const FEATURED_THEMES = ['studio', 'ultimate', 'amoled', 'nookdeck', 'cyberpunk', 'neon', 'glass', 'minimal', 'windows-dark', 'rgb-gaming', 'midnight', 'ocean', 'sunset', 'sakura', 'crt', 'hud'];

  function clone<T>(v: T): T {
    return JSON.parse(JSON.stringify(v));
  }

  let saveNoticeTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => () => clearTimeout(saveNoticeTimer));

  async function commit(next: Config, msg = 'Saved & synced') {
    const res = await conn.saveConfig(next);
    saveNotice = res.ok ? msg : (res.error ?? 'Sync error');
    clearTimeout(saveNoticeTimer);
    saveNoticeTimer = setTimeout(() => (saveNotice = null), 1800);
  }

  function mutatePage(fn: (p: PageDef) => void, msg?: string) {
    if (!config || !page) return;
    const next = clone(config);
    const p = next.pages[pageIndex];
    if (!p) return;
    fn(p);
    // Keep active profile synced too.
    if (next.profiles) {
      const idx = next.profiles.findIndex((pr) => pr.id === (next.activeProfile ?? 'general'));
      if (idx >= 0) next.profiles[idx].pages = clone(next.pages);
    }
    commit(next, msg);
  }

  // ---- Drag & Resize (grid & freeform) -------------------------------------
  let canvasEl = $state<HTMLDivElement>();
  let drag = $state<{
    id: string;
    resize: boolean;
    startX: number;
    startY: number;
    orig: WidgetDef;
  } | null>(null);

  const clamp = (n: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, n));

  function onWidgetDown(e: PointerEvent, w: WidgetDef, resize: boolean) {
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    selectedId = w.id;
    editingBtnIdx = null;
    drag = { id: w.id, resize, startX: e.clientX, startY: e.clientY, orig: clone(w) };
  }

  function onWidgetMove(e: PointerEvent) {
    if (!drag || !canvasEl || !page) return;
    const rect = canvasEl.getBoundingClientRect();
    const dxPx = e.clientX - drag.startX;
    const dyPx = e.clientY - drag.startY;
    const orig = drag.orig;

    if (freeform) {
      const base = orig.freeform ?? {
        x: (orig.x / grid.cols) * 100,
        y: (orig.y / grid.rows) * 100,
        w: (orig.w / grid.cols) * 100,
        h: (orig.h / grid.rows) * 100,
      };
      const dxPct = (dxPx / rect.width) * 100;
      const dyPct = (dyPx / rect.height) * 100;
      const nextF = drag.resize
        ? { x: base.x, y: base.y, w: clamp(Math.round(base.w + dxPct), 10, 100 - base.x), h: clamp(Math.round(base.h + dyPct), 12, 100 - base.y) }
        : { x: clamp(Math.round(base.x + dxPct), 0, 100 - base.w), y: clamp(Math.round(base.y + dyPct), 0, 100 - base.h), w: base.w, h: base.h };
      const w = page.widgets.find((item) => item.id === drag!.id);
      if (w) w.freeform = nextF;
      return;
    }

    const stepX = rect.width / grid.cols;
    const stepY = rect.height / grid.rows;
    const dx = Math.round(dxPx / stepX);
    const dy = Math.round(dyPx / stepY);
    const w = page.widgets.find((item) => item.id === drag!.id);
    if (!w) return;
    if (drag.resize) {
      w.w = clamp(orig.w + dx, 1, grid.cols - orig.x);
      w.h = clamp(orig.h + dy, 1, grid.rows - orig.y);
    } else {
      w.x = clamp(orig.x + dx, 0, grid.cols - orig.w);
      w.y = clamp(orig.y + dy, 0, grid.rows - orig.h);
    }
  }

  function onWidgetUp() {
    if (!drag || !config) return;
    drag = null;
    const next = clone(config);
    if (next.profiles) {
      const idx = next.profiles.findIndex((pr) => pr.id === (next.activeProfile ?? 'general'));
      if (idx >= 0) next.profiles[idx].pages = clone(next.pages);
    }
    commit(next, 'Layout saved');
  }

  function boxStyle(w: WidgetDef): string {
    if (freeform) {
      const f = w.freeform ?? {
        x: (w.x / grid.cols) * 100,
        y: (w.y / grid.rows) * 100,
        w: (w.w / grid.cols) * 100,
        h: (w.h / grid.rows) * 100,
      };
      return `position:absolute;left:${f.x}%;top:${f.y}%;width:${f.w}%;height:${f.h}%`;
    }
    return `grid-column:${w.x + 1} / span ${w.w};grid-row:${w.y + 1} / span ${w.h}`;
  }

  // ---- Widget CRUD ---------------------------------------------------------
  function addWidget(item: (typeof WIDGET_LIBRARY)[number]) {
    buzz();
    const id = `${item.type}-${Date.now().toString(36)}`;
    const w: WidgetDef = {
      id,
      type: item.type,
      x: 0,
      y: 0,
      w: Math.min(item.w, grid.cols),
      h: Math.min(item.h, grid.rows),
      freeform: { x: 5, y: 8, w: 35, h: 40 },
      ...(item.type === 'deck'
        ? {
            config: {
              cols: 4,
              buttons: [
                { label: 'App', icon: 'globe', color: 'cyan', action: { do: 'launch', target: 'chrome.exe' } },
              ],
            },
          }
        : {}),
    };
    mutatePage((p) => p.widgets.push(w), `Added ${item.name}`);
    selectedId = id;
    panel = 'inspector';
  }

  function duplicateSelected() {
    if (!selectedWidget) return;
    buzz();
    const copy = clone(selectedWidget);
    copy.id = `${copy.type}-${Date.now().toString(36)}`;
    copy.x = clamp(copy.x + 1, 0, Math.max(0, grid.cols - copy.w));
    copy.y = clamp(copy.y + 1, 0, Math.max(0, grid.rows - copy.h));
    if (copy.freeform) {
      copy.freeform.x = clamp(copy.freeform.x + 4, 0, 100 - copy.freeform.w);
      copy.freeform.y = clamp(copy.freeform.y + 4, 0, 100 - copy.freeform.h);
    }
    mutatePage((p) => p.widgets.push(copy), 'Duplicated widget');
    selectedId = copy.id;
  }

  function deleteSelected() {
    if (!selectedId) return;
    buzz();
    const id = selectedId;
    selectedId = null;
    panel = 'none';
    mutatePage((p) => {
      p.widgets = p.widgets.filter((w) => w.id !== id);
    }, 'Removed widget');
  }

  function updateWidgetStyle(patch: Record<string, any>) {
    if (!selectedId) return;
    mutatePage((p) => {
      const w = p.widgets.find((item) => item.id === selectedId);
      if (!w) return;
      w.style = { ...(w.style ?? {}), ...patch };
    });
  }

  function updateWidgetConfig(patch: Record<string, unknown>) {
    if (!selectedId) return;
    mutatePage((p) => {
      const w = p.widgets.find((item) => item.id === selectedId);
      if (!w) return;
      const nextCfg = { ...(w.config ?? {}) };
      for (const [k, v] of Object.entries(patch)) {
        if (v === undefined) delete nextCfg[k];
        else nextCfg[k] = v;
      }
      w.config = nextCfg;
    });
  }

  // ---- Deck button editing & Windows App Discovery -------------------------
  function deckButtons(): DeckButton[] {
    return (selectedWidget?.config?.buttons ?? []) as DeckButton[];
  }

  function mutateDeckButtons(fn: (btns: DeckButton[]) => void) {
    if (!selectedId) return;
    mutatePage((p) => {
      const w = p.widgets.find((item) => item.id === selectedId);
      if (!w) return;
      w.config = w.config ?? { cols: 4, buttons: [] };
      const btns = (w.config.buttons ?? []) as DeckButton[];
      fn(btns);
      w.config.buttons = btns;
    });
  }

  function addDeckButton() {
    buzz();
    mutateDeckButtons((btns) => {
      btns.push({
        label: 'New Button',
        icon: 'sparkles',
        color: 'cyan',
        action: { do: 'launch', target: 'explorer.exe' },
      });
    });
    editingBtnIdx = deckButtons().length;
  }

  function addPresetButton(presetBtn: DeckButton) {
    buzz();
    mutateDeckButtons((btns) => {
      btns.push(clone(presetBtn));
    });
    editingBtnIdx = deckButtons().length;
  }

  async function openAppDiscovery() {
    showAppPicker = true;
    appSearch = '';
    if (conn.discoveredApps.length === 0) {
      await conn.listApps();
    }
  }

  const filteredApps = $derived(
    conn.discoveredApps.filter((a) => {
      const q = appSearch.trim().toLowerCase();
      return !q || a.name.toLowerCase().includes(q) || a.category.toLowerCase().includes(q);
    }),
  );

  function pickDiscoveredApp(name: string, target: string) {
    if (editingBtnIdx === null) return;
    buzz();
    const idx = editingBtnIdx;
    mutateDeckButtons((btns) => {
      if (!btns[idx]) return;
      const visual = iconForApp(name || target);
      btns[idx].label = name;
      btns[idx].icon = visual.icon;
      btns[idx].color = visual.color;
      btns[idx].action = { do: 'launch', target };
    });
    showAppPicker = false;
  }

  function setButtonActionKind(idx: number, kind: string) {
    const defaults: Record<string, Action> = {
      launch: { do: 'launch', target: 'chrome.exe' },
      'app.close': { do: 'app.close', target: 'chrome.exe' },
      'app.switch': { do: 'app.switch', target: 'Chrome' },
      keys: { do: 'keys', combo: 'ctrl+shift+esc' },
      'audio.volume_up': { do: 'audio.volume_up', step: 0.05 },
      'audio.volume_down': { do: 'audio.volume_down', step: 0.05 },
      'audio.mute_toggle': { do: 'audio.mute_toggle' },
      'audio.mic_mute_toggle': { do: 'audio.mic_mute_toggle' },
      'media.play_pause': { do: 'media.play_pause' },
      'media.next': { do: 'media.next' },
      'media.prev': { do: 'media.prev' },
      'system.wifi_toggle': { do: 'system.wifi_toggle' } as unknown as Action,
      'system.bluetooth_toggle': { do: 'system.bluetooth_toggle' } as unknown as Action,
      'system.dnd_toggle': { do: 'system.dnd_toggle' } as unknown as Action,
      'display.set_brightness': { do: 'display.set_brightness', level: 80 } as unknown as Action,
      'display.off': { do: 'display.off' },
      'notify.clear': { do: 'notify.clear' } as unknown as Action,
      'system.lock': { do: 'system.lock' },
      'system.sleep': { do: 'system.sleep' },
      'system.restart': { do: 'system.restart' },
      'system.shutdown': { do: 'system.shutdown' },
      'system.screenshot': { do: 'system.screenshot' },
      'system.desktop_next': { do: 'system.desktop_next' },
      'system.desktop_prev': { do: 'system.desktop_prev' },
    };
    const nextAction = defaults[kind] ?? { do: 'launch', target: '' };
    mutateDeckButtons((btns) => {
      if (!btns[idx]) return;
      btns[idx].action = nextAction;
      if (kind === 'system.shutdown' || kind === 'system.restart') btns[idx].confirm = true;
    });
  }

  // ---- Page management -----------------------------------------------------
  const existingIds = $derived((config?.pages ?? []).flatMap((pg) => [pg.id, ...pg.widgets.map((w) => w.id)]));
  const libraryNames = $derived(Object.fromEntries(WIDGET_LIBRARY.map((item) => [item.type, item.name])));
  const themeChoices = $derived([...presetNames, ...Object.keys(config?.themes ?? {}).filter((n) => !presetNames.includes(n))]);

  function openPagePlanner() {
    buzz();
    showPagePlanner = true;
  }

  function handleCreatePlannedPage(newPage: PageDef) {
    if (!config) return;
    buzz();
    const next = clone(config);
    next.pages.push(newPage);
    if (next.profiles) {
      const idx = next.profiles.findIndex((pr) => pr.id === (next.activeProfile ?? 'general'));
      if (idx >= 0) next.profiles[idx].pages = clone(next.pages);
    }
    commit(next, `Created ${newPage.name}`);
    onpage(next.pages.length - 1);
    selectedId = null;
    showPagePlanner = false;
    panel = 'none';
  }

  function deleteCurrentPage() {
    if (!config || config.pages.length <= 1) return;
    buzz();
    const next = clone(config);
    next.pages.splice(pageIndex, 1);
    commit(next, 'Removed page');
    onpage(Math.max(0, pageIndex - 1));
  }

  function resetPagesToDefault() {
    if (!config) return;
    if (!confirmResetPages) {
      buzz();
      confirmResetPages = true;
      setTimeout(() => (confirmResetPages = false), 4000);
      return;
    }
    buzz(25);
    confirmResetPages = false;
    const activeId = config.activeProfile ?? 'general';
    const baseProfile = BUILTIN_PROFILES.find((p) => p.id === activeId) ?? BUILTIN_PROFILES[0];
    const next = clone(config);
    next.pages = clone(baseProfile.pages);
    if (next.profiles) {
      const idx = next.profiles.findIndex((pr) => pr.id === activeId);
      if (idx >= 0) next.profiles[idx].pages = clone(next.pages);
    }
    commit(next, 'Pages reset to default');
    selectedId = null;
    onpage(0);
  }

  function toggleLayoutMode() {
    buzz();
    mutatePage((p) => {
      p.layout = p.layout === 'freeform' ? 'grid' : 'freeform';
      if (p.layout === 'freeform') {
        for (const w of p.widgets) {
          if (!w.freeform) {
            w.freeform = {
              x: Math.round((w.x / grid.cols) * 100),
              y: Math.round((w.y / grid.rows) * 100),
              w: Math.round((w.w / grid.cols) * 100),
              h: Math.round((w.h / grid.rows) * 100),
            };
          }
        }
      }
    }, freeform ? 'Grid layout' : 'Freeform layout');
  }

  // ---- Theme customization -------------------------------------------------
  function themeObj(): ThemeDef {
    if (!config?.theme) return { preset: 'ultimate' };
    return typeof config.theme === 'string' ? { preset: config.theme } : clone(config.theme);
  }

  function themeWallpaper(): string {
    const bg = themeObj().background;
    if (!bg) return '';
    return typeof bg === 'string' ? bg : (bg.image ?? '');
  }

  function patchTheme(fn: (t: ThemeDef) => void) {
    if (!config) return;
    const next = clone(config);
    const t = themeObj();
    fn(t);
    next.theme = t;
    commit(next, 'Theme updated');
  }

  // ---- Profiles & JSON Import/Export ---------------------------------------
  function selectProfile(id: string) {
    if (!config) return;
    buzz();
    commit(switchProfile(config, id), 'Switched profile');
    onpage(0);
    selectedId = null;
  }

  function handleCreateProfile() {
    if (!config || !newProfileName.trim()) return;
    buzz();
    commit(createCustomProfile(config, newProfileName), 'Created profile');
    newProfileName = '';
    onpage(0);
  }

  function handleDeleteProfile(id: string) {
    if (!config) return;
    buzz();
    commit(deleteCustomProfile(config, id), 'Deleted profile');
    onpage(0);
  }

  function handleExportJson() {
    if (!config) return;
    const json = exportConfigJson(config);
    const blob = new Blob([json], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `streamphone-ultimate-config.json`;
    a.click();
    URL.revokeObjectURL(url);
    saveNotice = 'Exported JSON';
    setTimeout(() => (saveNotice = null), 1800);
  }

  function handleImportJson() {
    if (!config) return;
    const parsed = importConfigJson(importText, config);
    if (!parsed) {
      saveNotice = 'Invalid JSON config';
      setTimeout(() => (saveNotice = null), 2000);
      return;
    }
    commit(parsed, 'Imported config!');
    showImport = false;
    importText = '';
    onpage(0);
  }
</script>

{#if config && page}
  <div class="editor-shell">
    <!-- Top floating touch toolbar -->
    <header class="toolbar">
      <div class="tb-title">Edit Mode · {page.name}</div>
      {#if saveNotice}
        <span class="notice">{saveNotice}</span>
      {/if}
      <div class="tb-actions">
        <button class:active={panel === 'library'} onclick={() => (panel = panel === 'library' ? 'none' : 'library')}>
          <Plus size="3vmin" /> Widget
        </button>
        <button class:active={panel === 'inspector'} disabled={!selectedWidget} onclick={() => (panel = panel === 'inspector' ? 'none' : 'inspector')}>
          <Sliders size="3vmin" /> Edit
        </button>
        <button class:active={panel === 'pages'} onclick={() => (panel = panel === 'pages' ? 'none' : 'pages')}>
          <Layers size="3vmin" /> Pages
        </button>
        <button class:active={panel === 'profiles'} onclick={() => (panel = panel === 'profiles' ? 'none' : 'profiles')}>
          <FolderPlus size="3vmin" /> Profiles
        </button>
        <button class:active={panel === 'theme'} onclick={() => (panel = panel === 'theme' ? 'none' : 'theme')}>
          <Palette size="3vmin" /> Theme
        </button>
        <button class="done-btn" onclick={() => { buzz(); onclose(); }}>
          <Check size="3vmin" /> Done
        </button>
      </div>
    </header>

    <!-- Interactive drag & resize overlay canvas -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="canvas"
      class:freeform
      bind:this={canvasEl}
      style={freeform ? '' : `grid-template-columns:repeat(${grid.cols},minmax(0,1fr));grid-template-rows:repeat(${grid.rows},minmax(0,1fr))`}
      onpointerdown={() => (selectedId = null)}
    >
      {#if !freeform}
        {#each Array(grid.cols * grid.rows) as _, i (i)}
          <i class="grid-cell" style="grid-column:{(i % grid.cols) + 1};grid-row:{Math.floor(i / grid.cols) + 1}"></i>
        {/each}
      {/if}

      {#each page.widgets as w (w.id)}
        <div
          class="w-box"
          class:selected={selectedId === w.id}
          style={boxStyle(w)}
          onpointerdown={(e) => onWidgetDown(e, w, false)}
          onpointermove={onWidgetMove}
          onpointerup={onWidgetUp}
          onpointercancel={onWidgetUp}
        >
          <div class="w-badge">{w.type}</div>
          <div class="w-dims">{freeform && w.freeform ? `${w.freeform.w}% × ${w.freeform.h}%` : `${w.w} × ${w.h}`}</div>
          {#if selectedId === w.id}
            <div class="w-quick">
              <button aria-label="Edit widget" onpointerdown={(e) => e.stopPropagation()} onclick={() => (panel = 'inspector')}>
                <Sliders size="2.8vmin" />
              </button>
              <button aria-label="Duplicate" onpointerdown={(e) => e.stopPropagation()} onclick={duplicateSelected}>
                <Copy size="2.8vmin" />
              </button>
              <button class="danger" aria-label="Delete" onpointerdown={(e) => e.stopPropagation()} onclick={deleteSelected}>
                <Trash2 size="2.8vmin" />
              </button>
            </div>
          {/if}
          <div
            class="resize-handle"
            title="Resize"
            onpointerdown={(e) => onWidgetDown(e, w, true)}
            onpointermove={onWidgetMove}
            onpointerup={onWidgetUp}
            onpointercancel={onWidgetUp}
          ></div>
        </div>
      {/each}
    </div>

    <!-- Drawer Panels -->
    {#if panel !== 'none'}
      <aside class="drawer">
        <div class="drawer-head">
          <span>
            {#if panel === 'library'}Widget Library
            {:else if panel === 'inspector'}Widget Inspector ({selectedWidget?.type ?? ''})
            {:else if panel === 'pages'}Pages & Layout
            {:else if panel === 'profiles'}Dashboard Profiles
            {:else if panel === 'theme'}Theme Studio{/if}
          </span>
          <button class="icon-btn" onclick={() => (panel = 'none')}><X size="3.5vmin" /></button>
        </div>

        <div class="drawer-body">
          {#if panel === 'library'}
            <div class="lib-grid">
              {#each WIDGET_LIBRARY as item (item.type)}
                <button class="lib-card" onclick={() => addWidget(item)}>
                  <strong>{item.name}</strong>
                  <small>{item.desc}</small>
                </button>
              {/each}
            </div>
          {:else if panel === 'inspector' && selectedWidget}
            <div class="sec-title">Appearance</div>
            <div class="form-row">
              <span class="lbl">Transparency</span>
              <input
                type="range"
                min="0.1"
                max="1"
                step="0.05"
                value={selectedWidget.style?.opacity ?? 0.85}
                oninput={(e) => updateWidgetStyle({ opacity: Number((e.currentTarget as HTMLInputElement).value) })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Border Radius</span>
              <input
                type="range"
                min="0"
                max="6"
                step="0.2"
                value={selectedWidget.style?.radius ?? 3.8}
                oninput={(e) => updateWidgetStyle({ radius: Number((e.currentTarget as HTMLInputElement).value) })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Font Size ({Math.round((selectedWidget.style?.fontScale ?? themeObj().font?.scale ?? 1) * 100)}%)</span>
              <input
                type="range"
                min="0.75"
                max="1.5"
                step="0.05"
                value={selectedWidget.style?.fontScale ?? themeObj().font?.scale ?? 1}
                oninput={(e) => updateWidgetStyle({ fontScale: Number((e.currentTarget as HTMLInputElement).value) })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Button Size ({Math.round((selectedWidget.style?.buttonScale ?? 1) * 100)}%)</span>
              <input
                type="range"
                min="0.75"
                max="1.6"
                step="0.05"
                value={selectedWidget.style?.buttonScale ?? 1}
                oninput={(e) => updateWidgetStyle({ buttonScale: Number((e.currentTarget as HTMLInputElement).value) })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Show Border</span>
              <input
                type="checkbox"
                checked={selectedWidget.style?.border !== false}
                onchange={(e) => updateWidgetStyle({ border: (e.currentTarget as HTMLInputElement).checked })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Accent Color</span>
              <input
                type="color"
                value={selectedWidget.style?.accent ?? '#00e5ff'}
                onchange={(e) => updateWidgetStyle({ accent: (e.currentTarget as HTMLInputElement).value })}
              />
            </div>

            {#if selectedWidget.type === 'clock'}
              <div class="sec-title" style="margin-top:2vmin">Clock Options</div>
              <div class="form-row">
                <span class="lbl">Format</span>
                <select
                  value={selectedWidget.config?.format ?? '24h'}
                  onchange={(e) => updateWidgetConfig({ format: (e.currentTarget as HTMLSelectElement).value })}
                >
                  <option value="24h">24-hour</option>
                  <option value="12h">12-hour</option>
                </select>
              </div>
              <div class="form-row">
                <span class="lbl">Seconds</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.seconds !== false}
                  onchange={(e) => updateWidgetConfig({ seconds: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
              <div class="form-row">
                <span class="lbl">Date</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.date !== false}
                  onchange={(e) => updateWidgetConfig({ date: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
              <div class="form-row">
                <span class="lbl">Status Strip</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.statusStrip === true}
                  onchange={(e) => updateWidgetConfig({ statusStrip: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
              <div class="form-row">
                <span class="lbl">Show Weather</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.weather === true}
                  onchange={(e) => updateWidgetConfig({ weather: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
              <div class="form-row">
                <span class="lbl">Frameless</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.frameless === true}
                  onchange={(e) => updateWidgetConfig({ frameless: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
            {:else if selectedWidget.type === 'metrics'}
              <div class="sec-title" style="margin-top:2vmin">Metrics Options</div>
              <div class="form-row">
                <span class="lbl">Layout</span>
                <select
                  value={selectedWidget.config?.layout ?? 'auto'}
                  onchange={(e) => updateWidgetConfig({ layout: (e.currentTarget as HTMLSelectElement).value })}
                >
                  <option value="auto">Auto</option>
                  <option value="row">Row (4 cards)</option>
                  <option value="quad">Quad (2×2)</option>
                </select>
              </div>
              <div class="form-row">
                <span class="lbl">Alerts</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.alerts !== false}
                  onchange={(e) => updateWidgetConfig({ alerts: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
            {:else if selectedWidget.type === 'media'}
              <div class="sec-title" style="margin-top:2vmin">Media Player Options</div>
              <div class="form-row">
                <span class="lbl">Style Variant</span>
                <select
                  value={selectedWidget.config?.variant ?? 'default'}
                  onchange={(e) => updateWidgetConfig({ variant: (e.currentTarget as HTMLSelectElement).value })}
                >
                  <option value="default">Default</option>
                  <option value="phonebox">PhoneBox</option>
                </select>
              </div>
              <div class="form-row">
                <span class="lbl">Show Visualizer</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.showVisualizer !== false && selectedWidget.config?.visualizer !== false}
                  onchange={(e) => updateWidgetConfig({ showVisualizer: (e.currentTarget as HTMLInputElement).checked, visualizer: undefined })}
                />
              </div>
              <div class="form-row">
                <span class="lbl">Visualizer Style</span>
                <select
                  value={selectedWidget.config?.visualizerMode ?? 'bars'}
                  onchange={(e) => updateWidgetConfig({ visualizerMode: (e.currentTarget as HTMLSelectElement).value })}
                >
                  <option value="bars">Bars</option>
                  <option value="wave">Wave</option>
                  <option value="glow">Glow</option>
                  <option value="both">Bars + Wave</option>
                </select>
              </div>
              <div class="form-row">
                <span class="lbl">Album Art Glow</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.artBackground !== false}
                  onchange={(e) => updateWidgetConfig({ artBackground: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
            {:else if selectedWidget.type === 'visualizer'}
              <div class="sec-title" style="margin-top:2vmin">Visualizer Options</div>
              <div class="form-row">
                <span class="lbl">Style</span>
                <select
                  value={selectedWidget.config?.mode ?? 'neon-ring'}
                  onchange={(e) => updateWidgetConfig({ mode: (e.currentTarget as HTMLSelectElement).value })}
                >
                  <option value="neon-ring">Neon Ring (Particles)</option>
                  <option value="orb">Radial Orb</option>
                  <option value="both">Studio (Bars + Wave)</option>
                  <option value="mirror">Mirror Spectrum</option>
                  <option value="bars">Neon Bars</option>
                  <option value="wave">Oscilloscope Wave</option>
                  <option value="aurora">Aurora Ribbons</option>
                  <option value="particles">Galaxy Particles</option>
                </select>
              </div>
              <div class="form-row">
                <span class="lbl">Color Palette</span>
                <select
                  value={selectedWidget.config?.palette ?? 'sunset'}
                  onchange={(e) => updateWidgetConfig({ palette: (e.currentTarget as HTMLSelectElement).value })}
                >
                  <option value="sunset">Sunset (Pink / Orange)</option>
                  <option value="cover">Album Cover Auto</option>
                  <option value="neon">Neon (Cyan / Pink)</option>
                  <option value="theme">Theme Accent</option>
                  <option value="emerald">Emerald Mint</option>
                  <option value="gold">Solar Gold</option>
                </select>
              </div>
              <div class="form-row">
                <span class="lbl">Sensitivity</span>
                <input
                  type="range"
                  min="0.5"
                  max="3"
                  step="0.1"
                  value={selectedWidget.config?.sensitivity ?? 1.35}
                  oninput={(e) => updateWidgetConfig({ sensitivity: Number((e.currentTarget as HTMLInputElement).value) })}
                />
              </div>
              <div class="form-row">
                <span class="lbl">Cover Backdrop</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.coverBackground !== false}
                  onchange={(e) => updateWidgetConfig({ coverBackground: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
              <div class="form-row">
                <span class="lbl">Bottom Playback Dock</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.miniMonitor !== false}
                  onchange={(e) => updateWidgetConfig({ miniMonitor: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
              <div class="form-row">
                <span class="lbl">Sing-Along Lyrics</span>
                <input
                  type="checkbox"
                  checked={selectedWidget.config?.showLyrics === true}
                  onchange={(e) => updateWidgetConfig({ showLyrics: (e.currentTarget as HTMLInputElement).checked })}
                />
              </div>
            {:else if selectedWidget.type === 'weather'}
              <div class="sec-title" style="margin-top:2vmin">Weather Options</div>
              <div class="form-row">
                <span class="lbl">Temperature Unit</span>
                <select
                  value={selectedWidget.config?.unit ?? 'c'}
                  onchange={(e) => updateWidgetConfig({ unit: (e.currentTarget as HTMLSelectElement).value })}
                >
                  <option value="c">Celsius (°C)</option>
                  <option value="f">Fahrenheit (°F)</option>
                </select>
              </div>
            {:else if selectedWidget.type === 'deck'}
              <div class="sec-title" style="margin-top:2vmin">Deck Buttons</div>
              <div class="form-row">
                <span class="lbl">Columns</span>
                <input
                  type="number"
                  min="1"
                  max="12"
                  value={selectedWidget.config?.cols ?? 4}
                  onchange={(e) =>
                    mutatePage((p) => {
                      const w = p.widgets.find((item) => item.id === selectedId);
                      if (w) {
                        w.config = w.config ?? {};
                        w.config.cols = clamp(Number((e.currentTarget as HTMLInputElement).value) || 4, 1, 12);
                      }
                    })}
                />
              </div>

              <div class="btn-list">
                {#each deckButtons() as b, idx (idx)}
                  <div class="btn-chip" class:active={editingBtnIdx === idx}>
                    <button class="chip-main" onclick={() => (editingBtnIdx = editingBtnIdx === idx ? null : idx)}>
                      {b.label || b.text || `Button ${idx + 1}`}
                    </button>
                    <button
                      class="chip-del"
                      onclick={() => {
                        mutateDeckButtons((btns) => btns.splice(idx, 1));
                        if (editingBtnIdx === idx) editingBtnIdx = null;
                      }}
                    >
                      <Trash2 size="2.4vmin" />
                    </button>
                  </div>
                {/each}
                <button class="add-btn" onclick={addDeckButton}><Plus size="2.6vmin" /> Blank Button</button>
              </div>

              <div class="sec-title" style="margin-top:1.4vmin">Quick-Add Prebuilt Buttons</div>
              <div class="cat-tabs">
                {#each BUTTON_PRESET_CATEGORIES as cat (cat.id)}
                  <button class="cat-tab" class:active={presetCat === cat.id} onclick={() => (presetCat = cat.id)}>
                    {cat.label}
                  </button>
                {/each}
              </div>
              <div class="preset-btns">
                {#each visiblePresets as p (p.id)}
                  <button class="preset-tile" onclick={() => addPresetButton(p.button)}>
                    <span class="pt-ico" style="background:{resolveColor(p.button.color) ?? '#38bdf8'}">
                      <Glyph name={p.button.icon} size="2.4vmin" />
                    </span>
                    <span>{p.button.label}</span>
                  </button>
                {/each}
              </div>

              {#if editingBtnIdx !== null && deckButtons()[editingBtnIdx]}
                {@const b = deckButtons()[editingBtnIdx]}
                {@const bIdx = editingBtnIdx}
                <div class="btn-editor">
                  <div class="form-row">
                    <span class="lbl">Label</span>
                    <input
                      type="text"
                      value={b.label}
                      onchange={(e) =>
                        mutateDeckButtons((btns) => {
                          if (btns[bIdx]) btns[bIdx].label = (e.currentTarget as HTMLInputElement).value;
                        })}
                    />
                  </div>
                  <div class="form-row">
                    <span class="lbl">Action</span>
                    <select
                      value={b.action.do}
                      onchange={(e) => setButtonActionKind(bIdx, (e.currentTarget as HTMLSelectElement).value)}
                    >
                      <option value="launch">Launch App / URL / Folder</option>
                      <option value="app.switch">Switch Running App</option>
                      <option value="app.close">Close Running App</option>
                      <option value="keys">Keyboard Shortcut</option>
                      <option value="audio.volume_up">Volume Up</option>
                      <option value="audio.volume_down">Volume Down</option>
                      <option value="audio.mute_toggle">Mute Speaker</option>
                      <option value="audio.mic_mute_toggle">Mute Microphone</option>
                      <option value="media.play_pause">Media Play / Pause</option>
                      <option value="media.next">Media Next Track</option>
                      <option value="media.prev">Media Previous Track</option>
                      <option value="system.wifi_toggle">Toggle Wi-Fi</option>
                      <option value="system.bluetooth_toggle">Toggle Bluetooth</option>
                      <option value="system.dnd_toggle">Toggle Do Not Disturb</option>
                      <option value="display.set_brightness">Set Display Brightness</option>
                      <option value="display.off">Turn Display Off</option>
                      <option value="notify.clear">Clear Notifications</option>
                      <option value="system.screenshot">Screenshot</option>
                      <option value="system.desktop_prev">Previous Desktop</option>
                      <option value="system.desktop_next">Next Desktop</option>
                      <option value="system.lock">Lock Windows</option>
                      <option value="system.sleep">Sleep PC</option>
                      <option value="system.restart">Restart PC</option>
                      <option value="system.shutdown">Shutdown PC</option>
                    </select>
                  </div>

                  {#if b.action.do === 'launch' || b.action.do === 'app.close' || b.action.do === 'app.switch'}
                    <div class="form-row">
                      <span class="lbl">Target</span>
                      <input
                        type="text"
                        value={b.action.target}
                        onchange={(e) =>
                          mutateDeckButtons((btns) => {
                            const act = btns[bIdx]?.action;
                            if (act && 'target' in act) act.target = (e.currentTarget as HTMLInputElement).value;
                          })}
                      />
                    </div>
                    <button class="discover-btn" onclick={openAppDiscovery}>
                      <Search size="2.4vmin" /> Pick from Windows Apps
                    </button>
                  {:else if b.action.do === 'keys'}
                    <div class="form-row">
                      <span class="lbl">Combo</span>
                      <input
                        type="text"
                        placeholder="e.g. ctrl+shift+esc"
                        value={b.action.combo}
                        onchange={(e) =>
                          mutateDeckButtons((btns) => {
                            const act = btns[bIdx]?.action;
                            if (act && act.do === 'keys') act.combo = (e.currentTarget as HTMLInputElement).value;
                          })}
                      />
                    </div>
                  {:else if (b.action.do as string) === 'display.set_brightness'}
                    <div class="form-row">
                      <span class="lbl">Brightness (%)</span>
                      <input
                        type="number"
                        min="0"
                        max="100"
                        value={(b.action as unknown as { level?: number }).level ?? 80}
                        onchange={(e) =>
                          mutateDeckButtons((btns) => {
                            const act = btns[bIdx]?.action as unknown as { do: string; level: number };
                            if (act && act.do === 'display.set_brightness') {
                              act.level = clamp(Number((e.currentTarget as HTMLInputElement).value) || 0, 0, 100);
                            }
                          })}
                      />
                    </div>
                  {/if}

                  <div class="form-row">
                    <span class="lbl">Confirm Tap</span>
                    <input
                      type="checkbox"
                      checked={b.confirm === true}
                      onchange={(e) =>
                        mutateDeckButtons((btns) => {
                          if (btns[bIdx]) btns[bIdx].confirm = (e.currentTarget as HTMLInputElement).checked;
                        })}
                    />
                  </div>

                  <div class="form-row">
                    <span class="lbl">Custom Image</span>
                    <input
                      type="text"
                      placeholder="asset.png or https://..."
                      value={b.image ?? ''}
                      onchange={(e) =>
                        mutateDeckButtons((btns) => {
                          if (btns[bIdx]) btns[bIdx].image = (e.currentTarget as HTMLInputElement).value || undefined;
                        })}
                    />
                  </div>

                  <div class="swatch-row">
                    {#each COLORS as c}
                      <button
                        class="swatch"
                        class:active={b.color === c}
                        title={c}
                        onclick={() =>
                          mutateDeckButtons((btns) => {
                            if (btns[bIdx]) btns[bIdx].color = c;
                          })}
                      >
                        {c}
                      </button>
                    {/each}
                  </div>

                  <div class="sec-title" style="margin-top:1.4vmin">Icon</div>
                  <input class="icon-search" type="text" placeholder="Search icons (chrome, claude, antigravity, play...)" bind:value={iconSearch} />
                  {#if !iconSearch.trim()}
                    <div class="cat-tabs">
                      {#each ['brands', 'media', 'audio', 'apps', 'system', 'dev', 'arrows'] as g (g)}
                        <button class="cat-tab" class:active={iconCat === g} onclick={() => (iconCat = g)}>{g}</button>
                      {/each}
                    </div>
                  {/if}
                  <div class="icon-grid">
                    {#each visibleIcons as ic (ic)}
                      <button
                        class="icon-cell"
                        class:active={b.icon === ic}
                        title={brands[ic]?.title ?? ic}
                        onclick={() =>
                          mutateDeckButtons((btns) => {
                            if (btns[bIdx]) btns[bIdx].icon = ic;
                          })}
                      >
                        <Glyph name={ic} size="3vmin" />
                      </button>
                    {/each}
                  </div>
                </div>
              {/if}
            {/if}
          {:else if panel === 'pages'}
            <div class="form-row">
              <span class="lbl">Page Name</span>
              <input
                type="text"
                value={page.name}
                onchange={(e) => mutatePage((p) => (p.name = (e.currentTarget as HTMLInputElement).value || p.name))}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Category / Folder</span>
              <input
                type="text"
                placeholder="e.g. Work, Media"
                value={page.category ?? ''}
                onchange={(e) => mutatePage((p) => (p.category = (e.currentTarget as HTMLInputElement).value || undefined))}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Layout Mode</span>
              <button class="pill-btn" onclick={toggleLayoutMode}>
                {#if freeform}<Move size="2.4vmin" /> Freeform{:else}<Grid3x3 size="2.4vmin" /> Snap Grid{/if}
              </button>
            </div>
            <div class="sec-title" style="margin-top:2vmin">All Pages</div>
            <div class="page-list">
              {#each config.pages as p, i (p.id)}
                <button class="page-item" class:active={i === pageIndex} onclick={() => onpage(i)}>
                  {p.name}{#if p.category} <small>({p.category})</small>{/if}
                </button>
              {/each}
            </div>
            <div class="row-btns">
              <button class="add-btn" onclick={openPagePlanner}><Plus size="2.6vmin" /> New Page</button>
              <button class="pill-btn" class:warn-btn={confirmResetPages} onclick={resetPagesToDefault}>
                <RotateCcw size="2.4vmin" /> {confirmResetPages ? 'Tap again to reset pages' : 'Reset Pages'}
              </button>
              {#if config.pages.length > 1}
                <button class="danger-btn" onclick={deleteCurrentPage}><Trash2 size="2.6vmin" /> Delete Page</button>
              {/if}
            </div>
          {:else if panel === 'profiles'}
            <div class="profile-grid">
              {#each profiles as pr (pr.id)}
                <div class="profile-card" class:active={(config.activeProfile ?? 'general') === pr.id}>
                  <button class="pr-main" onclick={() => selectProfile(pr.id)}>
                    <strong>{pr.name}</strong>
                    <small>{pr.pages.length} page{pr.pages.length === 1 ? '' : 's'}</small>
                  </button>
                  {#if pr.id !== 'general'}
                    <button class="chip-del" onclick={() => handleDeleteProfile(pr.id)}>
                      <Trash2 size="2.4vmin" />
                    </button>
                  {/if}
                </div>
              {/each}
            </div>
            <div class="form-row" style="margin-top:2vmin">
              <input type="text" placeholder="New profile name..." bind:value={newProfileName} />
              <button class="add-btn" onclick={handleCreateProfile}><Plus size="2.4vmin" /> Create</button>
            </div>
            <div class="row-btns" style="margin-top:2vmin">
              <button class="pill-btn" onclick={handleExportJson}><Download size="2.4vmin" /> Export JSON</button>
              <button class="pill-btn" onclick={() => (showImport = !showImport)}><Upload size="2.4vmin" /> Import JSON</button>
            </div>
            {#if showImport}
              <textarea rows="5" placeholder="Paste StreamPhone JSON config here..." bind:value={importText}></textarea>
              <button class="add-btn" style="margin-top:1vmin" onclick={handleImportJson}>Apply Imported Config</button>
            {/if}
          {:else if panel === 'theme'}
            <div class="sec-title">Theme Presets</div>
            <div class="preset-grid">
              {#each FEATURED_THEMES.filter((k) => k in presets) as key (key)}
                <button
                  class="preset-chip"
                  class:active={(typeof config.theme === 'string' ? config.theme : config.theme?.preset) === key}
                  onclick={() => patchTheme((t) => (t.preset = key))}
                >
                  {key}
                </button>
              {/each}
            </div>
            <div class="sec-title" style="margin-top:2vmin">Customization</div>
            <div class="form-row">
              <span class="lbl">Accent Color</span>
              <input
                type="color"
                value={themeObj().colors?.accent ?? '#00e5ff'}
                onchange={(e) =>
                  patchTheme((t) => {
                    t.colors = { ...(t.colors ?? {}), accent: (e.currentTarget as HTMLInputElement).value };
                  })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Card Transparency</span>
              <input
                type="range"
                min="0.15"
                max="1"
                step="0.05"
                value={themeObj().card?.opacity ?? 0.72}
                oninput={(e) =>
                  patchTheme((t) => {
                    t.card = { ...(t.card ?? {}), opacity: Number((e.currentTarget as HTMLInputElement).value) };
                  })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Border Radius</span>
              <input
                type="range"
                min="0"
                max="6"
                step="0.2"
                value={themeObj().card?.radius ?? 4}
                oninput={(e) =>
                  patchTheme((t) => {
                    t.card = { ...(t.card ?? {}), radius: Number((e.currentTarget as HTMLInputElement).value) };
                  })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Font Size ({Math.round((themeObj().font?.scale ?? 1) * 100)}%)</span>
              <input
                type="range"
                min="0.75"
                max="1.5"
                step="0.05"
                value={themeObj().font?.scale ?? 1}
                oninput={(e) =>
                  patchTheme((t) => {
                    const v = Number((e.currentTarget as HTMLInputElement).value);
                    t.font = { ...(t.font ?? {}), scale: v };
                  })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Widget Spacing</span>
              <input
                type="range"
                min="0.5"
                max="4"
                step="0.2"
                value={themeObj().gap ?? 2}
                oninput={(e) => patchTheme((t) => (t.gap = Number((e.currentTarget as HTMLInputElement).value)))}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Animations</span>
              <input
                type="checkbox"
                checked={themeObj().fx?.motion !== false}
                onchange={(e) =>
                  patchTheme((t) => {
                    t.fx = { ...(t.fx ?? {}), motion: (e.currentTarget as HTMLInputElement).checked };
                  })}
              />
            </div>
            <div class="form-row">
              <span class="lbl">Wallpaper URL / Asset</span>
              <input
                type="text"
                placeholder="wall.jpg or https://..."
                value={themeWallpaper()}
                onchange={(e) => {
                  const val = (e.currentTarget as HTMLInputElement).value.trim();
                  patchTheme((t) => {
                    t.background = val ? { image: val, fit: 'cover', dim: 0.35 } : null;
                  });
                }}
              />
            </div>
          {/if}
        </div>
      </aside>
    {/if}

    <!-- Windows App Discovery Modal -->
    {#if showAppPicker}
      <div class="app-modal-bg" role="presentation" onclick={() => (showAppPicker = false)}>
        <div class="app-modal" role="dialog" aria-modal="true" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && (showAppPicker = false)}>
          <div class="drawer-head">
            <span>Select Windows Application</span>
            <button class="icon-btn" onclick={() => (showAppPicker = false)}><X size="3.4vmin" /></button>
          </div>
          <input class="search-in" type="text" placeholder="Search Start Menu & installed apps..." bind:value={appSearch} />
          <div class="app-list">
            {#each filteredApps as app (app.name + app.target)}
              <button class="app-row" onclick={() => pickDiscoveredApp(app.name, app.target)}>
                <strong>{app.name}</strong>
                <small>{app.category} · {app.target}</small>
              </button>
            {:else}
              <div class="empty-msg">No matching apps found.</div>
            {/each}
          </div>
        </div>
      </div>
    {/if}
    <!-- Page Creation Planner Modal -->
    <PagePlannerModal
      open={showPagePlanner}
      {existingIds}
      themeOptions={themeChoices}
      widgetNames={libraryNames}
      oncreate={handleCreatePlannedPage}
      onclose={() => (showPagePlanner = false)}
    />
  </div>
{/if}

<style>
  .editor-shell {
    position: fixed;
    inset: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    background: rgba(0, 0, 0, 0.42);
    color: #fff;
    user-select: none;
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: 1.2vmin;
    padding: 1.2vmin 2vmin;
    background: rgba(10, 12, 18, 0.92);
    border-bottom: 1px solid rgba(56, 189, 248, 0.3);
    backdrop-filter: blur(12px);
    z-index: 32;
  }
  .tb-title {
    font-size: 2.6vmin;
    font-weight: 750;
    margin-right: auto;
    white-space: nowrap;
  }
  .notice {
    font-size: 2.2vmin;
    font-weight: 600;
    color: #22c55e;
    padding: 0.4vmin 1.2vmin;
    background: rgba(34, 197, 94, 0.14);
    border-radius: 99px;
  }
  .tb-actions {
    display: flex;
    gap: 0.9vmin;
    flex-wrap: wrap;
  }
  .tb-actions button {
    display: inline-flex;
    align-items: center;
    gap: 0.7vmin;
    padding: 1vmin 1.6vmin;
    border-radius: 1.6vmin;
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
    font-size: 2.3vmin;
    font-weight: 650;
  }
  .tb-actions button.active {
    background: #00e5ff;
    color: #000;
  }
  .tb-actions button:disabled {
    opacity: 0.4;
  }
  .tb-actions .done-btn {
    background: #22c55e;
    color: #000;
  }
  .canvas {
    position: relative;
    flex: 1;
    display: grid;
    grid-gap: var(--gap, 2vmin);
    padding: 2vmin;
    touch-action: none;
  }
  .canvas.freeform {
    display: block;
  }
  .grid-cell {
    border: 1px dashed rgba(255, 255, 255, 0.16);
    border-radius: 1.4vmin;
  }
  .w-box {
    position: relative;
    z-index: 2;
    border: 2px solid rgba(255, 255, 255, 0.45);
    border-radius: 2.2vmin;
    background: rgba(0, 229, 255, 0.12);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    cursor: grab;
    overflow: hidden;
  }
  .w-box.selected {
    border-color: #00e5ff;
    background: rgba(0, 229, 255, 0.25);
    box-shadow: 0 0 2vmin rgba(0, 229, 255, 0.35);
    z-index: 4;
  }
  .w-badge {
    font-size: 2.8vmin;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .w-dims {
    font-size: 2.1vmin;
    opacity: 0.75;
  }
  .w-quick {
    display: flex;
    gap: 1vmin;
    margin-top: 1vmin;
  }
  .w-quick button {
    width: 5.5vmin;
    height: 5.5vmin;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.65);
    border: 1px solid rgba(255, 255, 255, 0.25);
    display: grid;
    place-items: center;
  }
  .w-quick button.danger {
    background: rgba(239, 68, 68, 0.85);
  }
  .resize-handle {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 5.5vmin;
    height: 5.5vmin;
    background: #00e5ff;
    border-radius: 2vmin 0 0 0;
    cursor: nwse-resize;
  }
  .drawer {
    position: fixed;
    top: 8.5vmin;
    right: 1.6vmin;
    bottom: 1.6vmin;
    width: min(46vw, 480px);
    background: rgba(11, 14, 23, 0.96);
    border: 1px solid rgba(56, 189, 248, 0.35);
    border-radius: 2.6vmin;
    backdrop-filter: blur(16px);
    display: flex;
    flex-direction: column;
    z-index: 35;
    box-shadow: 0 2vmin 6vmin rgba(0, 0, 0, 0.7);
  }
  .drawer-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1.8vmin 2.2vmin;
    border-bottom: 1px solid rgba(255, 255, 255, 0.12);
    font-size: 2.8vmin;
    font-weight: 750;
  }
  .icon-btn {
    width: 5.2vmin;
    height: 5.2vmin;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.1);
    display: grid;
    place-items: center;
  }
  .drawer-body {
    flex: 1;
    overflow-y: auto;
    padding: 2vmin;
  }
  .sec-title {
    font-size: 2.1vmin;
    font-weight: 750;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: #00e5ff;
    margin-bottom: 1.2vmin;
  }
  .lib-grid,
  .profile-grid,
  .preset-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1.2vmin;
  }
  .lib-card,
  .preset-chip {
    display: flex;
    flex-direction: column;
    text-align: left;
    padding: 1.6vmin;
    border-radius: 1.8vmin;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.12);
    font-size: 2.4vmin;
  }
  .lib-card small {
    font-size: 2vmin;
    opacity: 0.65;
    margin-top: 0.4vmin;
  }
  .preset-chip {
    text-transform: capitalize;
    font-weight: 650;
    align-items: center;
  }
  .preset-chip.active {
    background: #00e5ff;
    color: #000;
  }
  .form-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1.2vmin;
    margin-bottom: 1.4vmin;
    font-size: 2.3vmin;
  }
  .form-row input[type='text'],
  .form-row input[type='number'],
  .form-row select,
  textarea {
    flex: 1;
    min-width: 0;
    padding: 1vmin 1.2vmin;
    border-radius: 1.2vmin;
    background: rgba(255, 255, 255, 0.1);
    border: 1px solid rgba(255, 255, 255, 0.18);
    color: #fff;
    font-size: 2.2vmin;
  }
  .form-row select option {
    background: #111;
    color: #fff;
  }
  textarea {
    width: 100%;
    margin-top: 1.2vmin;
  }
  .btn-list,
  .page-list {
    display: flex;
    flex-wrap: wrap;
    gap: 0.9vmin;
    margin-bottom: 1.4vmin;
  }
  .btn-chip,
  .profile-card {
    display: inline-flex;
    align-items: center;
    border-radius: 1.4vmin;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.14);
    overflow: hidden;
  }
  .btn-chip.active,
  .profile-card.active {
    border-color: #00e5ff;
    background: rgba(0, 229, 255, 0.2);
  }
  .chip-main,
  .pr-main {
    padding: 1vmin 1.4vmin;
    font-size: 2.2vmin;
    font-weight: 600;
    text-align: left;
    flex: 1;
  }
  .pr-main {
    display: flex;
    flex-direction: column;
  }
  .pr-main small {
    opacity: 0.65;
    font-size: 1.9vmin;
  }
  .chip-del {
    padding: 1vmin;
    color: #f87171;
  }
  .btn-editor {
    padding: 1.6vmin;
    border-radius: 1.8vmin;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.12);
  }
  .swatch-row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6vmin;
    margin-top: 1vmin;
  }
  .swatch {
    padding: 0.5vmin 1vmin;
    border-radius: 1vmin;
    background: rgba(255, 255, 255, 0.1);
    font-size: 1.9vmin;
  }
  .swatch.active {
    background: #00e5ff;
    color: #000;
    font-weight: 700;
  }
  .cat-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6vmin;
    margin-bottom: 1vmin;
  }
  .cat-tab {
    padding: 0.45vmin 1.1vmin;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.08);
    color: rgba(255, 255, 255, 0.72);
    font-size: 1.85vmin;
    font-weight: 650;
    text-transform: capitalize;
  }
  .cat-tab.active {
    background: #00e5ff;
    color: #000;
  }
  .preset-btns {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.8vmin;
    margin-bottom: 1.4vmin;
    max-height: 28vh;
    overflow-y: auto;
  }
  .preset-tile {
    display: flex;
    align-items: center;
    gap: 1vmin;
    padding: 0.85vmin 1.1vmin;
    border-radius: 1.4vmin;
    background: rgba(255, 255, 255, 0.07);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: #fff;
    font-size: 2vmin;
    font-weight: 650;
    text-align: left;
  }
  .preset-tile:active {
    transform: scale(0.96);
    border-color: #00e5ff;
  }
  .pt-ico {
    width: 4.2vmin;
    height: 4.2vmin;
    flex: none;
    border-radius: 1.1vmin;
    display: grid;
    place-items: center;
    color: #fff;
  }
  .icon-search {
    width: 100%;
    padding: 0.9vmin 1.2vmin;
    border-radius: 1.2vmin;
    background: rgba(255, 255, 255, 0.1);
    border: 1px solid rgba(255, 255, 255, 0.18);
    color: #fff;
    font-size: 2.1vmin;
    margin-bottom: 1vmin;
  }
  .icon-grid {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 0.7vmin;
    max-height: 24vh;
    overflow-y: auto;
  }
  .icon-cell {
    aspect-ratio: 1;
    border-radius: 1.2vmin;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: #fff;
    display: grid;
    place-items: center;
  }
  .icon-cell.active {
    background: #00e5ff;
    color: #000;
    border-color: #00e5ff;
  }
  .warn-btn {
    background: #f59e0b !important;
    color: #000 !important;
  }
  .add-btn,
  .discover-btn,
  .pill-btn,
  .danger-btn,
  .page-item {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.7vmin;
    padding: 1.1vmin 1.6vmin;
    border-radius: 1.4vmin;
    font-size: 2.2vmin;
    font-weight: 650;
  }
  .add-btn,
  .discover-btn {
    background: #00e5ff;
    color: #000;
  }
  .discover-btn {
    width: 100%;
    margin-bottom: 1.4vmin;
  }
  .pill-btn,
  .page-item {
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
  }
  .page-item.active {
    background: #00e5ff;
    color: #000;
  }
  .danger-btn {
    background: rgba(239, 68, 68, 0.85);
    color: #fff;
  }
  .row-btns {
    display: flex;
    gap: 1vmin;
    flex-wrap: wrap;
  }
  .app-modal-bg {
    position: fixed;
    inset: 0;
    z-index: 45;
    background: rgba(0, 0, 0, 0.75);
    display: grid;
    place-items: center;
    padding: 3vmin;
  }
  .app-modal {
    width: min(85vw, 680px);
    max-height: 82vh;
    background: #0b0e17;
    border: 1px solid rgba(56, 189, 248, 0.35);
    border-radius: 2.6vmin;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .search-in {
    margin: 1.6vmin;
    padding: 1.4vmin 1.8vmin;
    border-radius: 1.6vmin;
    background: rgba(255, 255, 255, 0.1);
    border: 1px solid rgba(255, 255, 255, 0.2);
    color: #fff;
    font-size: 2.5vmin;
  }
  .app-list {
    flex: 1;
    overflow-y: auto;
    padding: 0 1.6vmin 1.6vmin;
    display: flex;
    flex-direction: column;
    gap: 0.9vmin;
  }
  .app-row {
    display: flex;
    flex-direction: column;
    text-align: left;
    padding: 1.4vmin 1.8vmin;
    border-radius: 1.6vmin;
    background: rgba(255, 255, 255, 0.07);
    font-size: 2.4vmin;
  }
  .app-row small {
    font-size: 1.9vmin;
    opacity: 0.6;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .empty-msg {
    padding: 3vmin;
    text-align: center;
    opacity: 0.6;
    font-size: 2.4vmin;
  }
</style>
