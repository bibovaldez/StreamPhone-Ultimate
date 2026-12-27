<script lang="ts">
  import { brands, iconGroups, icons } from '../lib/icons';
  import { BUTTON_PRESETS, BUTTON_PRESET_CATEGORIES } from '../lib/buttonPresets';
  import { BUILTIN_PROFILES } from '../lib/profiles';
  import Glyph from '../lib/Glyph.svelte';
  import Ornament from '../lib/Ornament.svelte';
  import { frames, gaps, packNames, packs, shapes, skins, splitSwatch, strokes, swatchAt } from '../lib/deckstyle';
  import { gridOf, grids, rescale } from '../lib/grid';
  import { untrack } from 'svelte';
  import {
    assetUrl,
    cornerKinds,
    labelKinds,
    overlayKinds,
    palette,
    presetGroups,
    presetNames,
    resolveTheme,
    sceneKinds,
    withOpacity,
    type Background,
    type CardLook,
    type Colors,
    type Corners,
    type Fx,
    type Labels,
    type Overlay,
    type SceneKind,
    type ThemeDef,
  } from '../lib/theme';
  import type { Action, Config, DeckButton, KeyLook, NightMode, PageDef, WidgetDef } from '../lib/types';
  import Layout, { type Rect } from './Layout.svelte';
  import { LANGUAGES, language } from '../lib/i18n.svelte';
  import PagePlannerModal from '../lib/PagePlannerModal.svelte';
  import { t } from './strings';

  type Asset = { name: string; kind: 'image' | 'font'; size: number };

  // The settings were already fetched to learn the language; no need to ask twice.
  let { initial = null }: { initial?: Config | null } = $props();

  let cfg = $state<Config | null>(untrack(() => initial));
  let assets = $state<Asset[]>([]);
  let status = $state<'idle' | 'saving' | 'saved' | 'error'>('idle');
  let problem = $state('');
  let tab = $state('layout');

  const nav: [group: string, items: [id: string, name: string, icon: string][]][] = [
    [
      t('Obsah'),
      [
        ['layout', t('Rozložení'), 'layout-dashboard'],
        ['keys', t('Tlačítka'), 'gamepad-2'],
        ['pages', t('Stránky'), 'files'],
      ],
    ],
    [
      t('Vzhled'),
      [
        ['theme', t('Motiv'), 'palette'],
        ['fx', t('Efekty'), 'sparkles'],
        ['colors', t('Barvy'), 'pipette'],
        ['cards', t('Karty'), 'layers'],
        ['wall', t('Pozadí'), 'image'],
        ['font', t('Písmo'), 'type'],
      ],
    ],
    [
      t('Zařízení'),
      [
        ['link', t('Připojení'), 'smartphone'],
        ['night', t('Noc'), 'moon'],
      ],
    ],
  ];

  const images = $derived(assets.filter((a) => a.kind === 'image'));
  const fonts = $derived(assets.filter((a) => a.kind === 'font'));

  // ---- loading and saving -------------------------------------------------

  let lastSaved: string | null = untrack(() => (initial ? JSON.stringify(initial) : null));
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function api(path: string, init?: RequestInit) {
    const res = await fetch(path, init);
    if (!res.ok) {
      const body = await res.json().catch(() => null);
      throw new Error(body?.error ?? `chyba ${res.status}`);
    }
    return res;
  }

  async function loadAssets() {
    assets = await (await api('/api/assets')).json();
  }

  async function load() {
    try {
      // Both at once; the list of pictures must not hold back the settings.
      const [loaded] = await Promise.all([cfg ? null : api('/api/config').then((res) => res.json()), loadAssets()]);
      if (loaded) {
        lastSaved = JSON.stringify(loaded);
        cfg = loaded;
      }
    } catch (err) {
      status = 'error';
      problem = t('Agent neodpovídá ({m}).', { m: (err as Error).message });
    }
  }
  load();

  async function save(body: string) {
    status = 'saving';
    try {
      await api('/api/config', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body });
      lastSaved = body;
      status = 'saved';
    } catch (err) {
      status = 'error';
      problem = (err as Error).message;
    }
  }

  // Every change is saved a moment later and shows up on the phone by itself.
  $effect(() => {
    if (!cfg) return;
    const body = JSON.stringify(cfg);
    if (body === lastSaved) return;
    clearTimeout(timer);
    timer = setTimeout(() => save(body), 250);
  });

  async function chooseLanguage(code: string) {
    if (!cfg) return;
    cfg.language = code;
    clearTimeout(timer);
    await save(JSON.stringify(cfg));
    location.reload();
  }

  async function reset() {
    if (!confirm(t('Vrátit celé nastavení (stránky, tlačítka i vzhled) do výchozího stavu?'))) return;
    const fresh = await (await api(`/api/reset?lang=${language()}`, { method: 'POST' })).json();
    lastSaved = JSON.stringify(fresh);
    cfg = fresh;
    picked = 0;
  }

  async function upload(e: Event, done: (name: string) => void) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    try {
      await api(`/api/assets/${encodeURIComponent(file.name)}`, { method: 'PUT', body: file });
      await loadAssets();
      done(file.name);
    } catch (err) {
      status = 'error';
      problem = t('Soubor se nepodařilo nahrát: {m}', { m: (err as Error).message });
    }
  }

  // ---- theme --------------------------------------------------------------

  const own = $derived(cfg?.themes ?? {});
  const look = $derived(resolveTheme(cfg?.theme, own));
  const themeNames = $derived([...presetNames, ...Object.keys(own).filter((n) => !presetNames.includes(n))]);
  const currentPreset = $derived(typeof cfg?.theme === 'string' ? cfg.theme : (cfg?.theme?.preset ?? 'midnight'));

  /** The global theme as an object we can edit. */
  function theme(): ThemeDef {
    const c = cfg!;
    if (typeof c.theme !== 'object' || c.theme === null) c.theme = c.theme ? { preset: c.theme } : {};
    return c.theme;
  }

  function pickPreset(name: string) {
    // A fresh start from that theme. The user's own picture and font are kept;
    // a gradient copied from the previous theme is not, or the new theme would
    // never show its own background.
    const old = theme();
    const bg = typeof old.background === 'string' ? { image: old.background } : old.background;
    const wall = bg?.image ? { image: bg.image, fit: bg.fit, dim: bg.dim, blur: bg.blur } : undefined;
    const keptFont = {
      ...(old.font?.file ? { file: old.font.file } : {}),
      ...(old.font?.scale && old.font.scale !== 1 ? { scale: old.font.scale } : {}),
    };
    cfg!.theme = {
      preset: name,
      ...(wall ? { background: JSON.parse(JSON.stringify(wall)) } : {}),
      ...(Object.keys(keptFont).length ? { font: keptFont } : {}),
    };
  }

  function setFx<K extends keyof Fx>(key: K, value: Fx[K]) {
    const t = theme();
    t.fx = { ...t.fx, [key]: value };
  }

  /** Dresses every panel of buttons in the key pack named like the theme. */
  function matchKeys() {
    const name = currentPreset;
    if (!packs[name]) return;
    for (const d of decks) {
      const c = (d.widget.config ??= {});
      for (const field of ['look', 'skin', 'frame', 'shape', 'stroke', 'ornament']) delete c[field];
      c.pack = name;
      c.packColors = true;
    }
  }

  function setColor(key: keyof Colors, value: string | null) {
    const t = theme();
    const colors = { ...t.colors };
    if (value === null) delete colors[key];
    else colors[key] = value;
    t.colors = colors;
  }

  function setCard<K extends keyof CardLook>(key: K, value: CardLook[K]) {
    const t = theme();
    t.card = { ...t.card, [key]: value };
  }

  function background(): Background {
    const t = theme();
    if (typeof t.background === 'string') t.background = { image: t.background };
    else if (!t.background) t.background = { ...(look.background ?? {}) };
    return t.background as Background;
  }

  function setWall<K extends keyof Background>(key: K, value: Background[K] | undefined) {
    const bg = background();
    if (value === undefined || value === '') delete bg[key];
    else bg[key] = value;
  }

  function pickWall(name: string) {
    const bg = background();
    bg.image = name;
    // A bright picture needs some darkening for the text on it to stay readable.
    if (bg.dim === undefined) bg.dim = 0.3;
  }

  function saveAsTheme() {
    const name = prompt(t('Název vlastního motivu:'))?.trim();
    if (!name) return;
    const snapshot = JSON.parse(JSON.stringify(theme())) as ThemeDef;
    cfg!.themes = { ...cfg!.themes, [name]: snapshot };
    cfg!.theme = name;
  }

  function removeTheme(name: string) {
    const themes = { ...cfg!.themes };
    delete themes[name];
    cfg!.themes = themes;
    if (currentPreset === name) cfg!.theme = 'midnight';
  }

  const themeTitles: Record<string, string> = {
    midnight: t('Půlnoc'),
    graphite: t('Grafit'),
    forest: t('Les'),
    rose: t('Růže'),
    glass: t('Sklo'),
    redteam: 'Red team',
    blueteam: 'Blue team',
  };
  const themeTitle = (name: string) => themeTitles[name] ?? packTitles[name] ?? name;
  const groupTitles: Record<string, string> = { basic: t('Základní'), cyber: t('Kyber a sci-fi'), anime: 'Anime', cozy: t('Útulné') };
  const themeGroups = $derived<[string, string[]][]>([
    ...presetGroups.map(([group, names]): [string, string[]] => [groupTitles[group] ?? group, names]),
    [t('Vlastní motivy'), Object.keys(own).filter((n) => !presetNames.includes(n))],
  ]);

  /** The colour of the n-th little key in a theme's picture. */
  function sampleKey(name: string, n: number, fallback: string) {
    const pack = packs[name];
    if (!pack) return fallback;
    return pack.look === 'filled' ? splitSwatch(swatchAt(pack, n, 3)).background : (pack.key ?? fallback);
  }

  const cornerNames: Record<Corners, string> = { plain: t('Obyčejné'), cut: t('Zkosené'), brackets: t('Rohové značky') };
  const overlayNames: Record<Overlay, string> = {
    none: t('Žádný'),
    scanlines: t('Řádky obrazovky'),
    crt: t('Stará obrazovka (CRT)'),
    halftone: t('Rastr'),
    grain: t('Zrno'),
  };
  const labelNames: Record<Labels, string> = {
    plain: t('Obyčejné'),
    slashes: `// ${t('Nadpis')}`,
    brackets: `[ ${t('Nadpis')} ]`,
    dashes: `-- ${t('Nadpis')} --`,
    prompt: `> ${t('Nadpis')}_`,
  };
  const sceneNames: Record<SceneKind, string> = {
    none: t('Žádná'),
    kanji: t('Znaky (katakana)'),
    hud: t('Technický plakát'),
    tube: t('Záře obrazovky'),
    hazard: t('Výstražné pruhy'),
    retrowave: t('Retro slunce'),
    sakura: 'Sakura',
    speedlines: t('Rychlostní čáry'),
    twilight: t('Soumrak nad městem'),
  };

  const colorRows: [keyof Colors, string][] = [
    ['accent', t('Zvýraznění')],
    ['bg', t('Pozadí')],
    ['card', t('Karty')],
    ['cardHi', t('Karty – světlejší')],
    ['line', t('Okraje')],
    ['text', t('Text')],
    ['dim', t('Text – tlumený')],
    ['mute', t('Text – nejtlumenější')],
    ['ok', t('V pořádku')],
    ['warn', t('Varování')],
    ['bad', t('Chyba')],
  ];

  /** `<input type=color>` only understands #rrggbb. */
  const hex6 = (value: string) => {
    const v = palette[value] ?? value;
    if (/^#[0-9a-f]{6}/i.test(v)) return v.slice(0, 7);
    if (/^#[0-9a-f]{3}$/i.test(v)) return '#' + v.slice(1).replace(/./g, '$&$&');
    return '#888888';
  };

  const fontChoices: [string, string][] = [
    ['', t('Systémové')],
    ['serif', t('Patkové')],
    ['monospace', t('Strojové')],
    ["'Roboto Condensed', sans-serif-condensed, sans-serif", t('Zúžené')],
    ['cursive', t('Psací')],
  ];

  function setFont(key: 'family' | 'file', value: string) {
    const t = theme();
    const font = { ...t.font };
    if (value) font[key] = value;
    else delete font[key];
    t.font = font;
  }

  function setFontScale(value: number) {
    const t = theme();
    const font = { ...t.font };
    const rounded = Math.round(Math.min(1.5, Math.max(0.75, value)) * 100) / 100;
    if (Math.abs(rounded - 1) < 0.005) delete font.scale;
    else font.scale = rounded;
    t.font = font;
  }

  // ---- pages --------------------------------------------------------------

  function pageWall(page: PageDef): string {
    if (page.background === undefined) return '';
    if (page.background === null) return '-';
    return typeof page.background === 'string' ? page.background : (page.background.image ?? '');
  }

  function setPageWall(page: PageDef, value: string) {
    if (value === '') delete page.background;
    else if (value === '-') page.background = null;
    else page.background = { image: value, dim: 0.25 };
  }

  function setPageTheme(page: PageDef, value: string) {
    if (value) page.theme = value;
    else delete page.theme;
  }

  // ---- connection: USB and Wi-Fi --------------------------------------------

  type PairingInfo = { addresses?: string[]; firewall?: boolean | null; enabled: boolean; address: string | null; port: number; code: string; seconds: number; url: string | null; qr: string | null };
  type Paired = { id: string; name: string; created: number };
  let pairing = $state<PairingInfo | null>(null);
  let paired = $state<Paired[]>([]);

  /** Which of the PC's addresses the QR code leads to; empty = the system's choice. */
  let network = $state('');

  async function allowFirewall() {
    try {
      await api('/api/firewall', { method: 'POST' });
    } catch {
      /* declined, or not Windows: the row keeps saying so */
    }
    loadLink();
  }

  async function loadLink(renew = false) {
    try {
      const query = network ? `?address=${encodeURIComponent(network)}` : '';
      pairing = await (await api(`/api/pairing${query}`, renew ? { method: 'POST' } : undefined)).json();
      paired = await (await api('/api/devices')).json();
    } catch {
      /* the status line already says the agent is unreachable */
    }
  }

  // While a Discord widget is selected, keep the bot's state fresh.
  $effect(() => {
    if (tab !== 'layout' || widget?.type !== 'discord') return;
    loadBot();
    const timer = setInterval(loadBot, 3000);
    return () => clearInterval(timer);
  });

  // While the tab is open, keep the code and the list fresh: a phone that has
  // just paired shows up, and a used or expired code is replaced.
  $effect(() => {
    if (tab !== 'link') return;
    void cfg?.wireless;
    loadLink();
    const timer = setInterval(loadLink, 3000);
    return () => clearInterval(timer);
  });

  async function forget(device: Paired) {
    if (!confirm(t('Zrušit spárování s „{name}“? Telefon se odpojí a bude se muset spárovat znovu.', { name: device.name }))) return;
    await api(`/api/devices/${device.id}`, { method: 'DELETE' });
    loadLink();
  }

  // ---- layout ------------------------------------------------------------

  const widgetNames: Record<string, string> = {
    clock: t('Hodiny'),
    weather: t('Počasí'),
    media: t('Přehrávač'),
    soundboard: 'Soundboard SFX',
    visualizer: 'Audio Visualizer',
    metrics: 'CPU / GPU / RAM / Net',
    notifications: t('Oznámení'),
    controls: t('Rychlé ovládání'),
    taskbar: 'Running Apps Taskbar',
    notificator: 'Sound Notificator',
    system: t('Počítač'),
    battery: 'Battery Monitor',
    uptime: 'PC Uptime',
    fans: 'Fan Speed Monitor',
    latency: 'Internet Latency',
    wifi: 'Wi-Fi Signal',
    'top-cpu': 'Top CPU Apps',
    'top-ram': 'Top RAM Apps',
    deck: t('Tlačítka'),
    timer: t('Časovač'),
    todo: t('Úkoly'),
    processes: t('Procesy'),
    calendar: t('Kalendář'),
    ai: t('AI relace'),
    'ai-quota': 'AI Quota (Claude)',
    onair: 'ON AIR Sign',
    models: t('Lokální modely'),
    discord: 'Discord',
  };
  const widgetIcons: Record<string, string> = {
    clock: 'clock',
    weather: 'cloud-sun',
    media: 'circle-play',
    soundboard: 'volume-2',
    visualizer: 'music',
    metrics: 'gauge',
    notifications: 'bell-ring',
    controls: 'sliders-horizontal',
    taskbar: 'app-window',
    notificator: 'bell',
    system: 'cpu',
    battery: 'battery',
    uptime: 'clock',
    fans: 'fan',
    latency: 'activity',
    wifi: 'wifi',
    'top-cpu': 'cpu',
    'top-ram': 'memory-stick',
    deck: 'gamepad-2',
    timer: 'timer',
    todo: 'circle-check',
    processes: 'activity',
    calendar: 'calendar-days',
    ai: 'bot',
    'ai-quota': 'sparkles',
    onair: 'radio',
    models: 'brain-circuit',
    discord: 'discord',
  };
  const widgetSizes: Record<string, [number, number]> = {
    clock: [4, 3],
    weather: [4, 3],
    media: [5, 4],
    soundboard: [12, 6],
    visualizer: [6, 3],
    metrics: [6, 4],
    notifications: [6, 6],
    controls: [6, 4],
    taskbar: [12, 2],
    notificator: [4, 4],
    system: [3, 4],
    battery: [4, 3],
    uptime: [4, 2],
    fans: [4, 3],
    latency: [4, 3],
    wifi: [4, 3],
    'top-cpu': [4, 4],
    'top-ram': [4, 4],
    deck: [6, 2],
    timer: [3, 4],
    todo: [4, 4],
    processes: [4, 4],
    calendar: [4, 4],
    ai: [5, 4],
    'ai-quota': [4, 2],
    onair: [4, 3],
    models: [4, 4],
    discord: [4, 6],
  };

  // ---- updates ------------------------------------------------------------------
  type UpdateFound = { version: string; prerelease: boolean; page: string; notes: string };
  type UpdateState = { current: string; found: UpdateFound | null; checking: boolean; checked: boolean; problem: string | null; canInstall: boolean; installing: boolean };
  let update = $state<UpdateState | null>(null);
  let installing = $state(false);
  let updateProblem = $state('');

  async function loadUpdate() {
    try {
      update = await (await api('/api/update')).json();
    } catch {
      /* an older agent without updates, or unreachable */
    }
  }
  $effect(() => {
    loadUpdate();
    const timer = setInterval(loadUpdate, 30000);
    return () => clearInterval(timer);
  });

  async function checkUpdates() {
    await api('/api/update/check', { method: 'POST' }).catch(() => {});
    // The answer takes a moment; look a few times.
    for (const wait of [700, 1500, 3000, 6000]) {
      await new Promise((r) => setTimeout(r, wait));
      await loadUpdate();
      if (update && !update.checking) break;
    }
  }

  async function installUpdate() {
    const v = update?.found?.version ?? '';
    if (!confirm(t('Stáhnout instalátor verze {v} z GitHubu a spustit ho? StreamPhone se pak zavře a instalátor ho nahradí; nastavení zůstanou.', { v }))) return;
    installing = true;
    updateProblem = '';
    try {
      await api('/api/update/install', { method: 'POST' });
    } catch {
      installing = false;
      updateProblem = t('Aktualizace se nepovedla. Stáhni instalátor ze stránky vydání; když ho Windows zablokuje (Smart App Control), používej zatím tuhle verzi.');
    }
  }

  function setUpdates(key: 'check' | 'beta', value: boolean | undefined) {
    const u = { ...(cfg!.updates ?? {}) };
    if (value === undefined) delete u[key];
    else u[key] = value;
    if (Object.keys(u).length) cfg!.updates = u;
    else delete cfg!.updates;
  }

  // ---- Discord bot ------------------------------------------------------------
  type BotReport = { configured: boolean; status: string; name: string | null; invite: boolean; servers: { name: string; members: number; online: number }[] };
  let discordBot = $state<BotReport | null>(null);
  let botToken = $state('');
  let botProblem = $state('');

  async function loadBot() {
    try {
      discordBot = await (await api('/api/discord')).json();
    } catch {
      /* the status line already says the agent is unreachable */
    }
  }

  async function saveBot() {
    botProblem = '';
    try {
      discordBot = await (await api('/api/discord', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ token: botToken }) })).json();
      botToken = '';
    } catch {
      botProblem = t('Tohle není token bota. Zkopíruj ho v Developer Portalu v části Bot (Reset Token).');
    }
  }

  async function forgetBot() {
    if (!confirm(t('Odebrat bota? Token se z počítače smaže; bot zůstane v Discordu, dokud ho tam nesmažeš.'))) return;
    await api('/api/discord', { method: 'DELETE' }).catch(() => {});
    loadBot();
  }

  function discordOpen(what: 'portal' | 'invite') {
    api('/api/discord/open', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ what }) }).catch(() => {});
  }

  const botStates: Record<string, [string, string]> = {
    off: [t('Nenastaven'), '#8e8e93'],
    connecting: [t('Připojuji…'), '#ff9f0a'],
    online: [t('Připojen'), '#30d158'],
    token: [t('Discord odmítl token'), '#ff453a'],
    intents: [t('Chybí intenty'), '#ff453a'],
    offline: [t('Discord je nedostupný, zkouším znovu'), '#ff9f0a'],
  };

  // Where the agent's program is, for the commands other tools have to run.
  let agentExe = $state('streamphone-agent.exe');
  let dashboardPort = $state<number | null>(null);
  // While developing, the preview shows the dashboard being worked on instead
  // of the one built into the agent.
  const previewUrl = $derived((import.meta as any).env?.DEV ? '/' : `http://127.0.0.1:${dashboardPort ?? cfg?.port}/`);
  api('/api/info')
    .then((res) => res.json())
    .then((info) => {
      if (info.exe) agentExe = info.exe;
      // The port the agent really listens on (it can be overridden at start).
      if (info.port) dashboardPort = info.port;
    })
    .catch(() => {});

  let tool = $state('claude');
  const toolTabs = [
    ['claude', 'Claude Code'],
    ['codex', 'Codex'],
    ['other', t('Ostatní')],
  ];

  const codexSnippet = $derived.by(() => {
    const command = `"${agentExe}" hook --source codex`;
    const hooks: Record<string, unknown> = {};
    for (const name of ['SessionStart', 'UserPromptSubmit', 'PreToolUse', 'PostToolUse', 'Stop', 'SessionEnd']) {
      hooks[name] = [{ hooks: [{ type: 'command', command, timeout: 5 }] }];
    }
    return JSON.stringify({ hooks }, null, 2);
  });
  const codexNotify = $derived(`notify = [${[agentExe, 'report', '--source', 'codex'].map((part) => JSON.stringify(part)).join(', ')}]`);
  const otherSnippet = $derived(
    [
      t('# Začátek práce, čekání na tebe a konec, z jakéhokoli skriptu nebo nástroje:'),
      `"${agentExe}" report --source aider --status working --title "Refactoring the cart"`,
      `"${agentExe}" report --source aider --status waiting --detail "Apply the changes?"`,
      `"${agentExe}" report --source aider --status done --detail "Done, 3 files"`,
      '',
      t('# Nástroj s hooky, který posílá událost jako JSON na standardní vstup:'),
      `"${agentExe}" hook --source gemini`,
    ].join('\n'),
  );

  // ---- local model servers ----

  type ServerDef = { name: string; url: string; kind: string };
  const knownServers: ServerDef[] = [
    { name: 'LM Studio', url: 'http://127.0.0.1:1234', kind: 'lmstudio' },
    { name: 'Ollama', url: 'http://127.0.0.1:11434', kind: 'ollama' },
  ];
  /** The widget's list; when it has none, the two usual servers are watched. */
  const serverList = $derived.by(() => (widget?.config?.servers as ServerDef[] | undefined) ?? knownServers);

  function setServers(list: ServerDef[]) {
    widget!.config = { ...widget!.config, servers: list };
  }
  function toggleServer(known: ServerDef, enabled: boolean) {
    const rest = serverList.filter((s) => s.url !== known.url);
    setServers(enabled ? [known, ...rest] : rest);
  }
  function editServer(index: number, key: 'name' | 'url', value: string) {
    setServers(serverList.map((s, i) => (i === index ? { ...s, [key]: value } : s)));
  }

  // What the user adds to Claude Code's settings so it reports to the agent.
  // The editor's own address is the right one: hooks go to the PC-only port.
  const hookEvents = ['SessionStart', 'UserPromptSubmit', 'PreToolUse', 'PostToolUse', 'Notification', 'Stop', 'SessionEnd'];
  const hookSnippet = $derived.by(() => {
    // The numeric address: `localhost` can cost two seconds per call on Windows.
    const url = `http://127.0.0.1:${location.port}/api/hook`;
    const hooks: Record<string, unknown> = {};
    for (const name of hookEvents) hooks[name] = [{ hooks: [{ type: 'http', url, timeout: 5 }] }];
    const wait = Math.min(300, Math.max(5, Number(widget?.config?.wait ?? 45)));
    hooks.PermissionRequest = [{ hooks: [{ type: 'http', url, timeout: wait + 15 }] }];
    return JSON.stringify({ hooks }, null, 2);
  });
  let copied = $state(false);
  async function copyHooks() {
    await navigator.clipboard.writeText(hookSnippet);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  function setNight<K extends keyof NightMode>(key: K, value: NightMode[K] | '' | undefined) {
    const night = { ...cfg!.night };
    if (value === '' || value === undefined) delete night[key];
    else night[key] = value as NightMode[K];
    cfg!.night = night;
  }

  let pageIndex = $state(0);
  let selectedId = $state<string | null>(null);
  const WORLD_CLOCK_PRESETS: { label: string; tz: string }[] = [
    { label: 'NYC', tz: 'America/New_York' },
    { label: 'LA', tz: 'America/Los_Angeles' },
    { label: 'LDN', tz: 'Europe/London' },
    { label: 'PAR', tz: 'Europe/Paris' },
    { label: 'DXB', tz: 'Asia/Dubai' },
    { label: 'SGP', tz: 'Asia/Singapore' },
    { label: 'MNL', tz: 'Asia/Manila' },
    { label: 'TYO', tz: 'Asia/Tokyo' },
    { label: 'SEL', tz: 'Asia/Seoul' },
    { label: 'SYD', tz: 'Australia/Sydney' },
  ];

  function toggleWorldClock(entry: { label: string; tz: string }) {
    if (!widget) return;
    const current: { label: string; tz: string }[] = Array.isArray(widget.config?.worldClocks)
      ? [...widget.config.worldClocks]
      : [
          { label: 'NYC', tz: 'America/New_York' },
          { label: 'LDN', tz: 'Europe/London' },
          { label: 'TYO', tz: 'Asia/Tokyo' },
        ];
    const idx = current.findIndex((c) => c.tz === entry.tz);
    if (idx >= 0) current.splice(idx, 1);
    else if (current.length < 5) current.push(entry);
    setOption('worldClocks', current, undefined);
  }

  function hasWorldClock(tz: string): boolean {
    const current = Array.isArray(widget?.config?.worldClocks)
      ? widget.config.worldClocks
      : [
          { label: 'NYC', tz: 'America/New_York' },
          { label: 'LDN', tz: 'Europe/London' },
          { label: 'TYO', tz: 'Asia/Tokyo' },
        ];
    return current.some((c: { tz: string }) => c.tz === tz);
  }

  let frame = $state<HTMLIFrameElement>();
  let previewMode = $state<'auto' | 'landscape' | 'portrait'>('auto');
  let phoneW = $state(0);
  let phoneH = $state(0);

  const page = $derived(cfg?.pages[Math.min(pageIndex, cfg.pages.length - 1)]);
  const g = $derived(gridOf(page?.grid));
  const previewPortrait = $derived(
    previewMode === 'portrait' || (previewMode === 'auto' && g.rows > g.cols),
  );

  /** Switches the page to another grid; the widgets keep their place on the screen. */
  function setGrid(name: string) {
    const pg = page!;
    rescale(pg.widgets, gridOf(pg.grid), gridOf(name));
    if (name === '12x6') delete pg.grid;
    else pg.grid = name;
  }

  const gridNames: Record<string, string> = {
    '12x6': t('12 × 6 (výchozí)'),
    '18x9': '18 × 9',
    '24x12': t('24 × 12 (nejjemnější)'),
    '6x12': '6 × 12 (Portrait)',
    '4x8': '4 × 8 (Portrait)',
  };
  const widget = $derived(page?.widgets.find((w) => w.id === selectedId));

  /** Turns the preview to the page being laid out. */
  function showPage() {
    frame?.contentWindow?.postMessage({ type: 'streamphone:page', index: pageIndex }, '*');
  }
  $effect(() => {
    if (cfg) {
      void pageIndex;
      showPage();
    }
  });

  function place(id: string, rect: Rect) {
    const w = page?.widgets.find((x) => x.id === id);
    if (w && (w.x !== rect.x || w.y !== rect.y || w.w !== rect.w || w.h !== rect.h)) Object.assign(w, rect);
  }

  const allIds = () => new Set((cfg?.pages ?? []).flatMap((pg) => [pg.id, ...pg.widgets.map((w) => w.id)]));

  /** `base`, `base-2`, `base-3`… whichever is still free. Ids are how the agent finds a button. */
  function freeId(base: string) {
    const used = allIds();
    if (!used.has(base)) return base;
    let n = 2;
    while (used.has(`${base}-${n}`)) n++;
    return `${base}-${n}`;
  }

  /** The first place on the page where a widget of this size fits without overlapping. */
  function freeSpot(pg: PageDef, w: number, h: number): Rect | null {
    const { cols, rows } = gridOf(pg.grid);
    for (let y = 0; y + h <= rows; y++) {
      for (let x = 0; x + w <= cols; x++) {
        const hit = pg.widgets.some((o) => x < o.x + o.w && o.x < x + w && y < o.y + o.h && o.y < y + h);
        if (!hit) return { x, y, w, h };
      }
    }
    return null;
  }

  function addWidget(type: string) {
    const pg = page!;
    // Default sizes are in 12 × 6 units.
    const { cols, rows } = gridOf(pg.grid);
    const w = Math.max(1, Math.round((widgetSizes[type][0] * cols) / 12));
    const h = Math.max(1, Math.round((widgetSizes[type][1] * rows) / 6));
    const spot = freeSpot(pg, w, h) ?? freeSpot(pg, 2, 2) ?? freeSpot(pg, 1, 1) ?? { x: 0, y: 0, w, h };
    const fresh: WidgetDef = { id: freeId(`${pg.id}-${type}`), type, ...spot };
    if (type === 'deck') {
      fresh.config = { cols: 3, buttons: [{ label: t('Nové'), icon: 'star', color: 'blue', action: { do: 'media.play_pause' } }] };
    }
    pg.widgets.push(fresh);
    selectedId = fresh.id;
  }

  function removeWidget() {
    const pg = page!;
    pg.widgets = pg.widgets.filter((w) => w.id !== selectedId);
    selectedId = null;
  }

  // The page-creation planner modal, open while a page is being added.
  let choosing = $state(false);

  function createPlannedPage(newPage: PageDef) {
    const c = cfg!;
    c.pages.push(newPage);
    pageIndex = c.pages.length - 1;
    selectedId = null;
    choosing = false;
  }

  function removePage() {
    const c = cfg!;
    if (c.pages.length < 2 || !confirm(t('Smazat stránku „{name}“ i s jejími widgety?', { name: page!.name }))) return;
    c.pages.splice(pageIndex, 1);
    pageIndex = Math.max(0, pageIndex - 1);
    selectedId = null;
  }

  function movePage(by: number) {
    const c = cfg!;
    const to = pageIndex + by;
    if (to < 0 || to >= c.pages.length) return;
    const [item] = c.pages.splice(pageIndex, 1);
    c.pages.splice(to, 0, item);
    pageIndex = to;
  }

  function setOption(key: string, value: unknown, fallback: unknown) {
    const w = widget!;
    const config = { ...w.config };
    if (value === fallback || value === '' || value === undefined) delete config[key];
    else config[key] = value;
    w.config = config;
  }

  function setStyle(
    key: 'accent' | 'text' | 'background' | 'opacity' | 'border' | 'fontScale' | 'buttonScale',
    value: string | number | boolean | undefined,
  ) {
    const w = widget!;
    const style: Record<string, unknown> = { ...w.style };
    if (value === undefined || value === '') delete style[key];
    else style[key] = value;
    if (Object.keys(style).length) w.style = style;
    else delete w.style;
  }

  function editKeys() {
    deckIndex = Math.max(0, decks.findIndex((d) => d.widget.id === selectedId));
    picked = 0;
    tab = 'keys';
  }

  // ---- deck keys ----------------------------------------------------------

  const decks = $derived(
    (cfg?.pages ?? []).flatMap((page) => page.widgets.filter((w) => w.type === 'deck').map((widget) => ({ page, widget }))),
  );
  let deckIndex = $state(0);
  let picked = $state(0);
  const deck = $derived(decks[Math.min(deckIndex, decks.length - 1)]?.widget as WidgetDef | undefined);
  const keys = $derived((deck?.config?.buttons ?? []) as DeckButton[]);
  const key = $derived(keys[Math.min(picked, keys.length - 1)] as DeckButton | undefined);

  const looks: [KeyLook, string][] = [
    ['icon', t('Barevná ikona')],
    ['glyph', t('Jen symbol')],
    ['tinted', t('Tónované')],
    ['filled', t('Celé barevné')],
  ];

  // Editing a panel of buttons turns the preview to the page it is on.
  $effect(() => {
    if (tab !== 'keys') return;
    const at = decks[Math.min(deckIndex, decks.length - 1)]?.page;
    const index = at ? (cfg?.pages.indexOf(at) ?? -1) : -1;
    if (index >= 0) untrack(() => (pageIndex = index));
  });

  const packTitles: Record<string, string> = {
    cyberpunk: 'Cyberpunk',
    hud: 'HUD',
    crt: 'CRT',
    mecha: 'Mecha',
    sakura: 'Sakura',
    manga: 'Manga',
    twilight: t('Soumrak'),
    citypop: 'City pop',
    cotton: t('Cukrová vata'),
    lavender: t('Levandule'),
    sage: t('Šalvěj'),
    ocean: t('Oceán'),
    peach: t('Broskev'),
    mint: t('Máta'),
    sunset: t('Západ slunce'),
    nightsky: t('Noční obloha'),
    candy: t('Bonbóny'),
    arcade: 'Arcade',
    neon: 'Neon',
    cyber: 'Cyber',
    terminal: t('Terminál'),
    retro: 'Retro',
    mono: t('Černobílá'),
    paper: t('Papír'),
    coffee: t('Káva'),
    luxe: t('Zlatá'),
  };
  const skinNames: Record<string, string> = {
    none: t('Žádná'),
    clouds: t('Mráčky'),
    waves: t('Vlny'),
    hills: t('Kopce'),
    sparkles: t('Jiskřičky'),
    bubbles: t('Bubliny'),
    stars: t('Hvězdy'),
    hearts: t('Srdíčka'),
    grid: t('Mřížka'),
    scanlines: t('Řádky obrazovky'),
    stripes: t('Proužky'),
    dots: t('Puntíky'),
    petals: t('Okvětní lístky'),
    halftone: t('Rastr'),
    speedlines: t('Rychlostní čáry'),
    hazard: t('Výstražný pruh'),
    circuit: t('Obvody'),
  };
  const frameNames: Record<string, string> = {
    none: t('Žádný'),
    bevel: t('Lesklý rámeček'),
    outline: t('Obrys'),
    glow: t('Neonová záře'),
    inset: t('Zamáčknuté'),
    double: t('Dvojitý'),
    ink: t('Komiksový obrys'),
    brackets: t('Rohové značky'),
  };
  const shapeNames: Record<string, string> = {
    rounded: t('Zaoblené'),
    squircle: t('Kulatější'),
    circle: t('Kruh'),
    square: t('Hranaté'),
    pill: t('Pilulka'),
    cut: t('Zkosené'),
  };
  const gapNames: Record<string, string> = { tight: t('Těsné'), normal: t('Běžné'), loose: t('Volné') };
  const strokeNames: Record<string, string> = { thin: t('Tenké'), regular: t('Běžné'), bold: t('Tučné') };
  const groupNames: Record<string, string> = {
    stream: t('Stream a video'),
    media: t('Přehrávání'),
    audio: t('Zvuk'),
    apps: t('Aplikace'),
    system: t('Systém'),
    edit: t('Úpravy'),
    symbols: t('Symboly'),
    arrows: t('Šipky'),
    dev: t('Vývoj'),
    brands: t('Loga aplikací'),
  };

  // The icon picker: a group, or everything matching what was typed.
  let iconGroup = $state('stream');
  let iconQuery = $state('');
  const allIcons = [...new Set(iconGroups.flatMap(([, names]) => names))];
  const shownIcons = $derived.by(() => {
    const q = iconQuery.trim().toLowerCase();
    if (q) return allIcons.filter((name) => name.includes(q) || (brands[name]?.title ?? '').toLowerCase().includes(q)).slice(0, 160);
    return iconGroups.find(([group]) => group === iconGroup)?.[1] ?? [];
  });

  /** Picks a pack for the deck; its own look settings give way to the pack's. */
  function choosePack(name: string) {
    const c = deckConfig();
    for (const field of ['look', 'skin', 'frame', 'shape', 'stroke', 'ornament']) delete c[field];
    if (name) c.pack = name;
    else {
      delete c.pack;
      delete c.packColors;
    }
  }

  function setDeck(field: string, value: unknown) {
    const c = deckConfig();
    if (value === '' || value === undefined || value === null) delete c[field];
    else c[field] = value;
  }

  const actionKinds: [string, string][] = [
    ['launch', t('Spustit program / web')],
    ['keys', t('Klávesová zkratka')],
    ['media.play_pause', t('Přehrát / pauza')],
    ['media.next', t('Další skladba')],
    ['media.prev', t('Předchozí skladba')],
    ['audio.mute_toggle', t('Ztlumit zvuk')],
    ['audio.mic_mute_toggle', t('Mikrofon')],
    ['audio.set_volume', t('Nastavit hlasitost')],
    ['system.wifi_toggle', t('Přepnout Wi-Fi')],
    ['system.bluetooth_toggle', t('Přepnout Bluetooth')],
    ['system.dnd_toggle', t('Přepnout Nerušit')],
    ['display.set_brightness', t('Nastavit jas')],
    ['notify.clear', t('Vymazat oznámení')],
    ['system.lock', t('Zamknout počítač')],
    ['display.off', t('Vypnout displej')],
    ['timer.toggle', t('Časovač: start / pauza')],
    ['timer.reset', t('Časovač: od začátku')],
    ['timer.skip', t('Časovač: přeskočit')],
  ];

  function deckConfig() {
    const d = deck!;
    if (!d.config) d.config = {};
    if (!d.config.buttons) d.config.buttons = [];
    return d.config;
  }

  function setKey<K extends keyof DeckButton>(field: K, value: DeckButton[K] | '' | undefined) {
    const k = key!;
    if (value === '' || value === undefined) delete k[field];
    else k[field] = value as DeckButton[K];
  }

  function setActionKind(kind: string) {
    const k = key!;
    if (kind === 'launch') k.action = { do: 'launch', target: '' };
    else if (kind === 'keys') k.action = { do: 'keys', combo: '' };
    else if (kind === 'audio.set_volume') k.action = { do: 'audio.set_volume', level: 0.5 };
    else if (kind === 'display.set_brightness') k.action = { do: 'display.set_brightness', level: 80 } as unknown as Action;
    else k.action = { do: kind } as unknown as Action;
  }

  function resetPages() {
    if (!cfg || !confirm('Reset all pages back to the default layout? Your theme and connection settings will be kept.')) return;
    const activeId = cfg.activeProfile ?? 'general';
    const base = BUILTIN_PROFILES.find((p) => p.id === activeId) ?? BUILTIN_PROFILES[0];
    cfg.pages = structuredClone(base.pages);
    pageIndex = 0;
    selectedId = null;
  }

  let presetCategory = $state<'all' | 'media' | 'apps' | 'controls'>('all');
  const shownPresets = $derived(
    presetCategory === 'all' ? BUTTON_PRESETS : BUTTON_PRESETS.filter((p) => p.category === presetCategory),
  );

  function addPresetKey(presetBtn: DeckButton) {
    const list = deckConfig().buttons as DeckButton[];
    list.push(structuredClone(presetBtn));
    picked = list.length - 1;
  }

  function addKey() {
    const list = deckConfig().buttons as DeckButton[];
    list.push({ label: t('Nové'), icon: 'star', color: 'blue', action: { do: 'media.play_pause' } });
    picked = list.length - 1;
  }

  function removeKey() {
    const list = deckConfig().buttons as DeckButton[];
    list.splice(picked, 1);
    picked = Math.max(0, picked - 1);
  }

  function moveKey(by: number) {
    const list = deckConfig().buttons as DeckButton[];
    const to = picked + by;
    if (to < 0 || to >= list.length) return;
    const [item] = list.splice(picked, 1);
    list.splice(to, 0, item);
    picked = to;
  }

  const num = (e: Event) => Number((e.currentTarget as HTMLInputElement).value);
  const str = (e: Event) => (e.currentTarget as HTMLInputElement | HTMLSelectElement).value;
  const on = (e: Event) => (e.currentTarget as HTMLInputElement).checked;
</script>

{#snippet slider(label: string, value: number, min: number, max: number, step: number, change: (v: number) => void, unit = '')}
  <label class="row">
    <span>{label}</span>
    <input type="range" {min} {max} {step} {value} style="--p:{max > min ? ((Math.min(max, Math.max(min, value)) - min) / (max - min)) * 100 : 0}%" oninput={(e) => change(num(e))} />
    <output>{Math.round(value * 100) / 100}{unit}</output>
  </label>
{/snippet}

{#snippet swatches(value: string | undefined, change: (v: string) => void)}
  <div class="swatches">
    {#each Object.keys(palette) as name (name)}
      <button
        class="swatch"
        class:on={value === name}
        style="background:{palette[name]}"
        title={name}
        aria-label={name}
        onclick={() => change(name)}
      ></button>
    {/each}
    <input type="color" value={hex6(value ?? '#888888')} oninput={(e) => change(str(e))} title={t('Vlastní barva')} />
  </div>
{/snippet}

<div class="shell">
  <nav class="rail">
    <div class="brand">
      <svg class="mark" viewBox="0 0 48 48" aria-hidden="true">
        <rect x="5" y="13" width="38" height="22" rx="6.5" fill="none" stroke="currentColor" stroke-width="2.6" />
        {#each [0, 1, 2] as col (col)}
          {#each [0, 1] as row (row)}
            <rect class:lit={col === 0 && row === 0} x={11.2 + col * 9} y={18.4 + row * 6.4} width="7.4" height="4.8" rx="1.5" />
          {/each}
        {/each}
      </svg>
      <div class="name">
        <strong>StreamPhone</strong>
        {#if update?.current}<small>v{update.current}</small>{/if}
      </div>
    </div>

    {#each nav as [group, items] (group)}
      <div class="group">{group}</div>
      {#each items as [id, name, icon] (id)}
        <button class="item" class:on={tab === id} onclick={() => (tab = id)} title={name}>
          <Glyph name={icon} size={17} stroke={1.9} />
          <span>{name}</span>
          {#if id === 'link' && update?.found}<i class="dot"></i>{/if}
        </button>
      {/each}
    {/each}

    {#if cfg}
      <label class="lang" title={t('Jazyk')}>
        <Glyph name="globe" size={15} stroke={1.9} />
        <select aria-label={t('Jazyk')} value={cfg.language ?? 'auto'} onchange={(e) => chooseLanguage(str(e))}>
          <option value="auto">{t('Podle zařízení')}</option>
          {#each Object.entries(LANGUAGES) as [code, name] (code)}
            <option value={code}>{name}</option>
          {/each}
        </select>
      </label>
    {/if}
  </nav>

  <aside>
    {#if status === 'error'}
      <p class="problem">{problem}</p>
    {/if}

    {#if update?.found}
      <div class="update">
        <strong>{t('Je k dispozici StreamPhone {v}', { v: update.found.version })}{update.found.prerelease ? ' (beta)' : ''}</strong>
        <small>{t('Máš verzi {v}.', { v: update.current })}</small>
        <div class="actions">
          {#if update.canInstall}
            <button class="btn primary" onclick={installUpdate} disabled={installing}>{installing ? t('Stahuji a spouštím instalátor…') : t('Aktualizovat')}</button>
          {/if}
          <button class="btn" onclick={() => api('/api/update/open', { method: 'POST' }).catch(() => {})}>{t('Stránka vydání')}</button>
        </div>
        {#if update.found.notes}
          <details>
            <summary>{t('Co je nového')}</summary>
            <pre>{update.found.notes}</pre>
          </details>
        {/if}
        {#if updateProblem}<p class="bad">{updateProblem}</p>{/if}
      </div>
    {/if}

    {#if cfg}
      <div class="pane">
        {#if tab === 'layout' && page}
          <h2>{t('Rozložení')}</h2>
          <label class="row">
            <span>{t('Název stránky')}</span>
            <input class="wide" type="text" value={page.name} oninput={(e) => (page.name = str(e))} />
          </label>
          <label class="row">
            <span>{t('Mřížka stránky')}</span>
            <select value={page.grid ?? '12x6'} onchange={(e) => setGrid(str(e))}>
              {#each grids as name (name)}
                <option value={name}>{gridNames[name]}</option>
              {/each}
            </select>
          </label>
          <label class="row">
            <span>Orientation</span>
            <select
              value={cfg.orientation ?? 'auto'}
              onchange={(e) => {
                const v = str(e) as 'auto' | 'portrait' | 'landscape';
                cfg!.orientation = v;
              }}
            >
              <option value="auto">Auto (Portrait & Landscape)</option>
              <option value="portrait">Portrait</option>
              <option value="landscape">Landscape (Locked)</option>
            </select>
          </label>
          <label class="row">
            <span>NookDeck Top Bar</span>
            <input
              type="checkbox"
              checked={cfg.statusBar === true}
              onchange={(e) => {
                cfg!.statusBar = on(e);
              }}
            />
          </label>
          <div class="actions">
            <button class="btn" onclick={() => movePage(-1)} disabled={pageIndex === 0}>{t('← Dřív')}</button>
            <button class="btn" onclick={() => movePage(1)} disabled={pageIndex >= cfg.pages.length - 1}>{t('Později →')}</button>
            <button class="btn danger" onclick={removePage} disabled={cfg.pages.length < 2}>{t('Smazat stránku')}</button>
          </div>
          <div class="actions">
            <button class="btn danger" style="width:100%" onclick={reset}>Reset All Pages to Default Layout</button>
          </div>

          <h3>{t('Přidat widget')}</h3>
          <div class="adds">
            {#each Object.keys(widgetNames) as type (type)}
              <button class="add" onclick={() => addWidget(type)}>
                <Glyph name={widgetIcons[type]} size={19} stroke={1.8} />
                <span>{widgetNames[type]}</span>
              </button>
            {/each}
          </div>
          <p class="hint">{@html t('Widgety přetahuj přímo v náhledu vpravo. Velikost změníš tažením za roh. Překrývající se widgety jsou červené.')}</p>

          {#if widget}
            <fieldset>
              <h3>{widgetNames[widget.type] ?? widget.type}</h3>
              {@render slider(t('Sloupec'), widget.x + 1, 1, g.cols + 1 - widget.w, 1, (v) => (widget.x = v - 1))}
              {@render slider(t('Řádek'), widget.y + 1, 1, g.rows + 1 - widget.h, 1, (v) => (widget.y = v - 1))}
              {@render slider(t('Šířka'), widget.w, 1, g.cols - widget.x, 1, (v) => (widget.w = v))}
              {@render slider(t('Výška'), widget.h, 1, g.rows - widget.y, 1, (v) => (widget.h = v))}

              {#if widget.type === 'clock'}
                <label class="row">
                  <span>{t('Formát')}</span>
                  <select value={widget.config?.format ?? '24h'} onchange={(e) => setOption('format', str(e), '24h')}>
                    <option value="24h">{t('24 hodin')}</option>
                    <option value="12h">{t('12 hodin')}</option>
                  </select>
                </label>
                <label class="row">
                  <span>{t('Vteřiny')}</span>
                  <input type="checkbox" checked={widget.config?.seconds !== false} onchange={(e) => setOption('seconds', on(e), true)} />
                </label>
                <label class="row">
                  <span>{t('Datum')}</span>
                  <input type="checkbox" checked={widget.config?.date !== false} onchange={(e) => setOption('date', on(e), true)} />
                </label>
                <label class="row">
                  <span>{t('Zarovnání')}</span>
                  <select value={widget.config?.align ?? ''} onchange={(e) => setOption('align', str(e), '')}>
                    <option value="">{t('Výchozí')}</option>
                    <option value="left">{t('Vlevo')}</option>
                    <option value="center">{t('Na střed')}</option>
                    <option value="right">{t('Vpravo')}</option>
                  </select>
                </label>
                {@render slider(t('Tloušťka'), widget.config?.weight ?? 500, 100, 900, 100, (v) => setOption('weight', v, 500))}
                <label class="row">
                  <span>{t('Stavový řádek')}</span>
                  <input type="checkbox" checked={widget.config?.statusStrip === true} onchange={(e) => setOption('statusStrip', on(e), false)} />
                </label>
                <label class="row">
                  <span>{t('Počasí v hodinách')}</span>
                  <input type="checkbox" checked={widget.config?.weather === true} onchange={(e) => setOption('weather', on(e), false)} />
                </label>
                {#if widget.config?.weather === true}
                  <label class="row">
                    <span>Hourly Forecast Strip</span>
                    <input type="checkbox" checked={widget.config?.hourlyWeather !== false} onchange={(e) => setOption('hourlyWeather', on(e), true)} />
                  </label>
                {/if}
                <label class="row">
                  <span>World Clocks</span>
                  <input type="checkbox" checked={widget.config?.showWorldClocks === true} onchange={(e) => setOption('showWorldClocks', on(e), false)} />
                </label>
                {#if widget.config?.showWorldClocks === true}
                  <div class="wc-picker">
                    {#each WORLD_CLOCK_PRESETS as wc (wc.tz)}
                      <button
                        type="button"
                        class="btn"
                        class:on={hasWorldClock(wc.tz)}
                        onclick={() => toggleWorldClock(wc)}
                      >{wc.label}</button>
                    {/each}
                  </div>
                {/if}
                <label class="row">
                  <span>{t('Bez rámečku')}</span>
                  <input type="checkbox" checked={widget.config?.frameless === true} onchange={(e) => setOption('frameless', on(e), false)} />
                </label>
              {:else if widget.type === 'media'}
                <label class="row">
                  <span>{t('Styl přehrávače')}</span>
                  <select value={widget.config?.variant ?? 'default'} onchange={(e) => setOption('variant', str(e), 'default')}>
                    <option value="default">{t('Výchozí')}</option>
                    <option value="phonebox">Studio / PhoneBox</option>
                    <option value="nookdeck">Vinyl Visualizer</option>
                  </select>
                </label>
                <label class="row">
                  <span>{t('Audio vizualizér')}</span>
                  <input
                    type="checkbox"
                    checked={widget.config?.showVisualizer !== false && widget.config?.visualizer !== false}
                    onchange={(e) => {
                      setOption('showVisualizer', on(e), true);
                      setOption('visualizer', undefined, undefined);
                    }}
                  />
                </label>
                <label class="row">
                  <span>{t('Styl vizualizéru')}</span>
                  <select value={widget.config?.visualizerMode ?? 'bars'} onchange={(e) => setOption('visualizerMode', str(e), 'bars')}>
                    <option value="bars">{t('Pruhy')}</option>
                    <option value="wave">{t('Vlna')}</option>
                    <option value="glow">{t('Záře')}</option>
                    <option value="both">{t('Pruhy + vlna')}</option>
                  </select>
                </label>
                <label class="row">
                  <span>{t('Obarvit obalem alba')}</span>
                  <input type="checkbox" checked={widget.config?.artBackground !== false} onchange={(e) => setOption('artBackground', on(e), true)} />
                </label>
              {:else if widget.type === 'metrics'}
                <label class="row">
                  <span>{t('Rozvržení')}</span>
                  <select value={widget.config?.layout ?? 'auto'} onchange={(e) => setOption('layout', str(e), 'auto')}>
                    <option value="auto">{t('Automaticky')}</option>
                    <option value="row">{t('Řádek (4 karty)')}</option>
                    <option value="quad">{t('Mřížka 2×2')}</option>
                  </select>
                </label>
              {:else if widget.type === 'visualizer'}
                <label class="row">
                  <span>Visualizer Style</span>
                  <select value={widget.config?.mode ?? 'neon-ring'} onchange={(e) => setOption('mode', str(e), 'neon-ring')}>
                    <option value="neon-ring">Neon Ring (Particles)</option>
                    <option value="orb">Radial Orb</option>
                    <option value="both">Studio (Bars + Wave)</option>
                    <option value="mirror">Mirror Spectrum</option>
                    <option value="bars">Neon Bars</option>
                    <option value="wave">Oscilloscope Wave</option>
                    <option value="aurora">Aurora Ribbons</option>
                    <option value="particles">Galaxy Particles</option>
                  </select>
                </label>
                <label class="row">
                  <span>Color Palette</span>
                  <select value={widget.config?.palette ?? 'sunset'} onchange={(e) => setOption('palette', str(e), 'sunset')}>
                    <option value="sunset">Sunset (Pink / Orange)</option>
                    <option value="cover">Album Cover Auto</option>
                    <option value="neon">Neon (Cyan / Pink)</option>
                    <option value="theme">Theme Accent</option>
                    <option value="emerald">Emerald Mint</option>
                    <option value="gold">Solar Gold</option>
                  </select>
                </label>
                {@render slider(t('Citlivost'), widget.config?.sensitivity ?? 1.35, 0.5, 3, 0.1, (v) => setOption('sensitivity', v, 1.35), '×')}
                <label class="row">
                  <span>Album Cover Backdrop</span>
                  <input type="checkbox" checked={widget.config?.coverBackground !== false} onchange={(e) => setOption('coverBackground', on(e), true)} />
                </label>
                <label class="row">
                  <span>Bottom Playback Dock</span>
                  <input type="checkbox" checked={widget.config?.miniMonitor !== false} onchange={(e) => setOption('miniMonitor', on(e), true)} />
                </label>
                <label class="row">
                  <span>Sing-Along Lyrics (YT Music / SMTC)</span>
                  <input type="checkbox" checked={widget.config?.showLyrics === true} onchange={(e) => setOption('showLyrics', on(e), false)} />
                </label>
              {:else if widget.type === 'weather'}
                <label class="row">
                  <span>{t('Jednotka teploty')}</span>
                  <select value={widget.config?.unit ?? 'c'} onchange={(e) => setOption('unit', str(e), 'c')}>
                    <option value="c">°C</option>
                    <option value="f">°F</option>
                  </select>
                </label>
              {:else if widget.type === 'system'}
                <label class="row">
                  <span>{t('Graf')}</span>
                  <input type="checkbox" checked={widget.config?.graph !== false} onchange={(e) => setOption('graph', on(e), true)} />
                </label>
              {:else if widget.type === 'ai'}
                <label class="row">
                  <span>{t('Nadpis')}</span>
                  <input class="wide" type="text" placeholder="Claude Code" value={widget.config?.title ?? ''} oninput={(e) => setOption('title', str(e), '')} />
                </label>
                <label class="row">
                  <span>{t('Povolit / Zamítnout')}</span>
                  <input type="checkbox" checked={widget.config?.approve !== false} onchange={(e) => setOption('approve', on(e), true)} />
                </label>
                {@render slider(t('Čekat na odpověď'), widget.config?.wait ?? 45, 5, 300, 5, (v) => setOption('wait', v, 45), ' s')}
                <h3>{t('Zapnutí v nástrojích')}</h3>
                <div class="chips">
                  {#each toolTabs as [id, name] (id)}
                    <button class:on={tool === id} onclick={() => (tool = id)}>{name}</button>
                  {/each}
                </div>
                {#if tool === 'claude'}
                  <p class="hint first">{@html t('Vlož do <code>%USERPROFILE%\\.claude\\settings.json</code> (sluč s tím, co tam už máš) a spusť Claude Code znovu.')}</p>
                  <textarea readonly rows="8" value={hookSnippet}></textarea>
                  <div class="actions">
                    <button class="btn" onclick={copyHooks}>{copied ? t('Zkopírováno') : t('Zkopírovat')}</button>
                  </div>
                {:else if tool === 'codex'}
                  <p class="hint first">{@html t('Plný přehled (začátek, nástroje, konec): ulož jako <code>%USERPROFILE%\\.codex\\hooks.json</code>. Codex se při prvním spuštění zeptá, jestli hookům důvěřuješ.')}</p>
                  <textarea readonly rows="8" value={codexSnippet}></textarea>
                  <p class="hint first" style="margin-top:10px">{@html t('Nebo jen oznámení o dokončení: přidej tento řádek do <code>%USERPROFILE%\\.codex\\config.toml</code>.')}</p>
                  <textarea readonly rows="2" value={codexNotify}></textarea>
                {:else}
                  <p class="hint first">{@html t('Cokoli dalšího se ohlásí příkazem agenta. Jméno za <code>--source</code> si zvol sám, ukáže se na telefonu jako štítek.')}</p>
                  <textarea readonly rows="8" value={otherSnippet}></textarea>
                {/if}
                <p class="hint">{@html t('S volbou Povolit / Zamítnout počká žádost o povolení nastavenou dobu na odpověď z telefonu. Když nepřijde, zeptá se Claude Code jako obvykle ve svém okně. Klepnutím na Povolit pouštíš příkaz na svém počítači, proto se na telefonu ukazuje celý.')}</p>
              {:else if widget.type === 'discord'}
                {@const ids = (widget.config?.servers as string[] | undefined) ?? []}
                <label class="row">
                  <span>{t('Nadpis')}</span>
                  <input class="wide" type="text" placeholder="Discord" value={widget.config?.title ?? ''} oninput={(e) => setOption('title', str(e), '')} />
                </label>
                <h3>{t('Servery')}</h3>
                {#each ids as id, i (i)}
                  <div class="row">
                    <input
                      class="wide"
                      type="text"
                      inputmode="numeric"
                      placeholder={t('ID serveru, např. 290926798626999250')}
                      value={id}
                      onchange={(e) => setOption('servers', ids.map((old, j) => (j === i ? str(e).trim() : old)), null)}
                    />
                    <button class="x" title={t('Odebrat')} onclick={() => setOption('servers', ids.filter((_, j) => j !== i), null)}>×</button>
                  </div>
                {/each}
                <div class="actions">
                  <button class="btn" onclick={() => setOption('servers', [...ids, ''], null)} disabled={ids.length >= 5}>+ Server</button>
                </div>
                <h3>{t('Přátelé')}</h3>
                <label class="row">
                  <span>{t('Jména')}</span>
                  <input
                    class="wide"
                    type="text"
                    placeholder="adam, Zuzka, …"
                    value={((widget.config?.friends as string[] | undefined) ?? []).join(', ')}
                    onchange={(e) =>
                      setOption(
                        'friends',
                        str(e)
                          .split(',')
                          .map((n) => n.trim())
                          .filter(Boolean),
                        null,
                      )}
                  />
                </label>
                <label class="row">
                  <span>{t('Jen přátelé')}</span>
                  <input type="checkbox" checked={widget.config?.onlyFriends === true} onchange={(e) => setOption('onlyFriends', on(e), false)} />
                </label>
                <label class="row">
                  <span>{t('Zavibrovat, když přijdou')}</span>
                  <input type="checkbox" checked={widget.config?.notify !== false} onchange={(e) => setOption('notify', on(e), true)} />
                </label>
                <p class="hint">{@html t('Jména přátel piš tak, jak je Discord ukazuje (uživatelské jméno, zobrazované jméno nebo přezdívka na serveru). Budou nahoře a zvýrazněná.')}</p>

                <h3>{t('Přátelé přes vlastního bota')}</h3>
                <p class="hint first">{@html t('<strong>Proč ne rovnou tvůj seznam přátel:</strong> Discord ho cizím aplikacím nedává. Smí ho číst jen hry přes Discord Social SDK, a to až po schválení Discordem; přihlášení tvým vlastním tokenem porušuje pravidla Discordu a hrozí za něj zablokování účtu. StreamPhone proto umí jen dvě povolené cesty: veřejný widget serveru (jen kdo je online) a tvého vlastního bota, který vidí všechny lidi na serverech, kam ho pozveš, i ty offline. Přátelé, kteří s botem nesdílí žádný server, vidět nebudou.')}</p>
                {#if discordBot}
                  <div class="row">
                    <span style="flex:1">{t('Stav bota')}</span>
                    <output style="flex:none;color:{botStates[discordBot.status]?.[1] ?? '#8e8e93'}">{botStates[discordBot.status]?.[0] ?? discordBot.status}</output>
                  </div>
                  {#if discordBot.status === 'intents'}
                    <p class="hint first">{@html t('V Developer Portalu otevři svou aplikaci → <code>Bot</code> a zapni <code>Presence Intent</code> a <code>Server Members Intent</code>. Pak ulož změny.')}</p>
                  {/if}
                  {#if discordBot.configured}
                    {#if discordBot.name}
                      <div class="row"><span style="flex:1">Bot</span><output style="flex:none">{discordBot.name}</output></div>
                    {/if}
                    {#each discordBot.servers as s (s.name)}
                      <div class="row"><span style="flex:1">{s.name}</span><output style="flex:none">{t('{n} online z {m}', { n: s.online, m: s.members })}</output></div>
                    {/each}
                    <div class="actions">
                      {#if discordBot.invite}<button class="btn" onclick={() => discordOpen('invite')}>{t('Pozvat bota na server')}</button>{/if}
                      <button class="btn" onclick={() => discordOpen('portal')}>Developer Portal</button>
                      <button class="btn danger" onclick={forgetBot}>{t('Odebrat bota')}</button>
                    </div>
                  {:else}
                    <ol class="hint steps">
                      <li>{@html t('Otevři <strong>Developer Portal</strong> (tlačítko níže), přihlas se svým Discordem a klikni na <code>New Application</code>. Pojmenuj ji třeba StreamPhone.')}</li>
                      <li>{@html t('Vlevo otevři <code>Bot</code>, zapni <code>Presence Intent</code> a <code>Server Members Intent</code> a ulož změny.')}</li>
                      <li>{@html t('Na stejné stránce klikni na <code>Reset Token</code>, token zkopíruj a vlož ho sem. Nikomu ho neposílej: kdo ho má, ovládá tvého bota.')}</li>
                      <li>{@html t('Po uložení klikni na <strong>Pozvat bota na server</strong> a vyber server, kde jsou tví přátelé. Stačí i vlastní soukromý server, na který je pozveš.')}</li>
                      <li>{@html t('Nahoře do pole <strong>Jména</strong> napiš přátele, které chceš vidět.')}</li>
                    </ol>
                    <div class="row">
                      <input class="wide" style="margin-left:0" type="password" autocomplete="off" placeholder={t('Token bota')} bind:value={botToken} />
                      <button class="btn" onclick={saveBot} disabled={!botToken.trim()}>{t('Uložit')}</button>
                    </div>
                    {#if botProblem}<p class="problem" style="margin:8px 0 0">{botProblem}</p>{/if}
                    <div class="actions">
                      <button class="btn" onclick={() => discordOpen('portal')}>{t('Otevřít Developer Portal')}</button>
                    </div>
                  {/if}
                  <p class="hint">{@html t('Token zůstává jen v tomto počítači (soubor <code>discord-bot.json</code> u nastavení), do telefonu se neposílá. Bot nic nepíše ani nemaže, jen se dívá, kdo je online.')}</p>
                {/if}

                <h3>{t('Nebo widget serveru')}</h3>
                <p class="hint first">{@html t('Bez bota: správce serveru zapne <code>Nastavení serveru → Widget</code>, kde je i ID serveru, a to zadej výše do části Servery. Uvidíš jen ty, kdo jsou právě online, nejvýš 100 lidí.')}</p>
              {:else if widget.type === 'models'}
                <label class="row">
                  <span>{t('Nadpis')}</span>
                  <input class="wide" type="text" placeholder={t('Lokální modely')} value={widget.config?.title ?? ''} oninput={(e) => setOption('title', str(e), '')} />
                </label>
                <label class="row">
                  <span>{t('Skrýt vypnuté')}</span>
                  <input type="checkbox" checked={widget.config?.hideOffline === true} onchange={(e) => setOption('hideOffline', on(e), false)} />
                </label>
                <h3>{t('Sledované servery')}</h3>
                {#each knownServers as known (known.url)}
                  <label class="row">
                    <span>{known.name}</span>
                    <input type="checkbox" checked={serverList.some((s) => s.url === known.url)} onchange={(e) => toggleServer(known, on(e))} />
                  </label>
                {/each}
                {#each serverList as s, i (i)}
                  {#if !knownServers.some((k) => k.url === s.url)}
                    <div class="row">
                      <input class="wide" type="text" placeholder={t('Název')} value={s.name} onchange={(e) => editServer(i, 'name', str(e))} />
                      <input class="wide" style="margin-left:6px;flex:2" type="text" placeholder="http://127.0.0.1:8080" value={s.url} onchange={(e) => editServer(i, 'url', str(e))} />
                      <button class="x" title={t('Odebrat')} onclick={() => setServers(serverList.filter((_, j) => j !== i))}>×</button>
                    </div>
                  {/if}
                {/each}
                <div class="actions">
                  <button class="btn" onclick={() => setServers([...serverList, { name: '', url: '', kind: 'openai' }])}>{t('+ Další server')}</button>
                </div>
                <p class="hint">{@html t('Další server je cokoli s rozhraním kompatibilním s OpenAI: llama.cpp, Jan, KoboldCpp, LocalAI, vLLM, text-generation-webui. Zadej adresu bez <code>/v1</code>, jen <code>http://</code>.')}</p>
              {:else if widget.type === 'timer'}
                {@render slider(t('Soustředění'), widget.config?.focus ?? 25, 5, 90, 5, (v) => setOption('focus', v, 25), ' min')}
                {@render slider(t('Přestávka'), widget.config?.rest ?? 5, 1, 30, 1, (v) => setOption('rest', v, 5), ' min')}
              {:else if widget.type === 'todo'}
                <label class="row">
                  <span>{t('Nadpis')}</span>
                  <input class="wide" type="text" placeholder={t('Úkoly')} value={widget.config?.title ?? ''} oninput={(e) => setOption('title', str(e), '')} />
                </label>
              {:else if widget.type === 'processes'}
                <label class="row">
                  <span>{t('Řadit podle')}</span>
                  <select value={widget.config?.sort ?? 'cpu'} onchange={(e) => setOption('sort', str(e), 'cpu')}>
                    <option value="cpu">{t('Procesoru')}</option>
                    <option value="mem">{t('Paměti')}</option>
                  </select>
                </label>
                <label class="row">
                  <span>{t('Povolit ukončení')}</span>
                  <input type="checkbox" checked={widget.config?.kill !== false} onchange={(e) => setOption('kill', on(e), true)} />
                </label>
              {:else if widget.type === 'calendar'}
                <label class="row">
                  <span>{t('Týden začíná')}</span>
                  <select value={widget.config?.weekStart ?? 'monday'} onchange={(e) => setOption('weekStart', str(e), 'monday')}>
                    <option value="monday">{t('V pondělí')}</option>
                    <option value="sunday">{t('V neděli')}</option>
                  </select>
                </label>
              {:else if widget.type === 'deck'}
                <div class="actions">
                  <button class="btn" onclick={editKeys}>{t('Upravit tlačítka →')}</button>
                </div>
              {/if}

              <h3>{t('Vzhled widgetu')}</h3>
              <div class="row top">
                <span>{t('Zvýraznění')}</span>
                {@render swatches(widget.style?.accent, (v) => setStyle('accent', v))}
              </div>
              <div class="row top">
                <span>{t('Barva karty')}</span>
                {@render swatches(widget.style?.background, (v) => setStyle('background', v))}
              </div>
              {@render slider(t('Průhlednost'), 1 - (widget.style?.opacity ?? look.card.opacity), 0, 1, 0.05, (v) => setStyle('opacity', Math.round((1 - v) * 100) / 100))}
              {@render slider('Font size', Math.round((widget.style?.fontScale ?? look.font.scale ?? 1) * 100), 75, 150, 5, (v) => setStyle('fontScale', Math.round(v) / 100), '%')}
              {@render slider('Button size', Math.round((widget.style?.buttonScale ?? 1) * 100), 75, 160, 5, (v) => setStyle('buttonScale', Math.round(v) / 100), '%')}
              <div class="actions">
                <button class="btn" onclick={() => delete widget.style} disabled={!widget.style}>{t('Vzhled podle motivu')}</button>
                <button class="btn danger" onclick={removeWidget}>{t('Smazat widget')}</button>
              </div>
            </fieldset>
          {/if}
        {:else if tab === 'theme'}
          <h2>{t('Motiv')}</h2>
          {#each themeGroups as [group, names] (group)}
            {#if names.length}
              <h3>{group}</h3>
              <div class="themes">
                {#each names as name (name)}
                  {@const sample = resolveTheme(name, own)}
                  <div class="theme" class:on={currentPreset === name}>
                    <button
                      class="sample"
                      style="background:{sample.background?.fill ?? sample.colors.bg};font-family:{sample.font.family ?? 'inherit'}"
                      onclick={() => pickPreset(name)}
                      aria-label={themeTitle(name)}
                    >
                      <span
                        class="s-card"
                        class:cut={sample.fx.corners === 'cut'}
                        class:ink={sample.fx.ink}
                        style="background:{withOpacity(sample.colors.card, sample.card.opacity)};border-color:{sample.colors.line};border-radius:{Math.min(9, sample.card.radius * 1.7)}px;color:{sample.colors.text}"
                      >
                        <b>12:30</b>
                        <u style="background:{sample.colors.accent}"></u>
                      </span>
                      <span class="s-keys">
                        {#each [0, 1, 2] as n (n)}
                          <i
                            class:cut={sample.fx.corners === 'cut'}
                            class:ink={sample.fx.ink}
                            style="background:{sampleKey(name, n, withOpacity(sample.colors.cardHi, sample.card.opacity))};border-color:{packs[name]?.look === 'filled' ? 'transparent' : sample.colors.line};border-radius:{Math.min(7, sample.card.radius * 1.4)}px"
                          ></i>
                        {/each}
                      </span>
                    </button>
                    <span class="t-name">
                      {themeTitle(name)}
                      {#if own[name]}<button class="x" title={t('Smazat motiv')} onclick={() => removeTheme(name)}>×</button>{/if}
                    </span>
                  </div>
                {/each}
              </div>
            {/if}
          {/each}
          {#if packs[currentPreset] && decks.length}
            <div class="tip">
              <span>{t('Všechny panely tlačítek dostanou sadu „{name}“ a její barvy.', { name: themeTitle(currentPreset) })}</span>
              <button class="btn primary" onclick={matchKeys}>{t('Sladit tlačítka s motivem')}</button>
            </div>
          {/if}
          <div class="actions">
            <button class="btn" onclick={saveAsTheme}>{t('Uložit jako vlastní motiv')}</button>
            <button class="btn danger" onclick={reset}>{t('Výchozí nastavení')}</button>
          </div>
          <p class="hint">{@html t('Vlastní motiv si zapamatuje barvy, karty, pozadí i písmo. Pak ho můžeš přiřadit jednotlivým stránkám.')}</p>
        {:else if tab === 'fx'}
          {@const custom = typeof cfg.theme === 'object' && cfg.theme?.fx !== undefined}
          <h2>{t('Efekty')}</h2>
          <label class="row">
            <span>{t('Scéna na pozadí')}</span>
            <select value={look.fx.scene} onchange={(e) => setFx('scene', str(e) as SceneKind)}>
              {#each sceneKinds as kind (kind)}
                <option value={kind}>{sceneNames[kind]}</option>
              {/each}
            </select>
          </label>
          <label class="row">
            <span>{t('Animace')}</span>
            <input type="checkbox" checked={look.fx.motion} onchange={(e) => setFx('motion', on(e))} />
          </label>
          <label class="row">
            <span>{t('Efekt přes obraz')}</span>
            <select value={look.fx.overlay} onchange={(e) => setFx('overlay', str(e) as Overlay)}>
              {#each overlayKinds as kind (kind)}
                <option value={kind}>{overlayNames[kind]}</option>
              {/each}
            </select>
          </label>
          {@render slider(t('Záře textu'), look.fx.glow, 0, 1, 0.05, (v) => setFx('glow', v))}
          <label class="row">
            <span>{t('Rohy karet')}</span>
            <select value={look.fx.corners} onchange={(e) => setFx('corners', str(e) as Corners)}>
              {#each cornerKinds as kind (kind)}
                <option value={kind}>{cornerNames[kind]}</option>
              {/each}
            </select>
          </label>
          <label class="row">
            <span>{t('Komiksový obrys')}</span>
            <input type="checkbox" checked={look.fx.ink} onchange={(e) => setFx('ink', on(e))} />
          </label>
          <label class="row">
            <span>{t('Nadpisy widgetů')}</span>
            <select value={look.fx.labels} onchange={(e) => setFx('labels', str(e) as Labels)}>
              {#each labelKinds as kind (kind)}
                <option value={kind}>{labelNames[kind]}</option>
              {/each}
            </select>
          </label>
          <div class="actions">
            <button class="btn" disabled={!custom} onclick={() => delete theme().fx}>{t('Efekty podle motivu')}</button>
          </div>
          <p class="hint">{@html t('Efekty dávají motivu charakter: konzole, komiks, stará obrazovka. Scéna je vidět v mezerách a přes průhledné karty; vlastní tapeta ji nahradí. Na starém telefonu animace klidně vypni.')}</p>
        {:else if tab === 'colors'}
          <h2>{t('Barvy')}</h2>
          {#each colorRows as [key, name] (key)}
            {@const custom = typeof cfg.theme === 'object' && cfg.theme?.colors?.[key] !== undefined}
            <label class="row">
              <span>{name}</span>
              <input type="color" value={hex6(look.colors[key])} oninput={(e) => setColor(key, str(e))} />
              <input class="code" type="text" value={look.colors[key]} onchange={(e) => setColor(key, str(e))} />
              <button class="x" disabled={!custom} title={t('Vrátit barvu motivu')} onclick={() => setColor(key, null)}>↺</button>
            </label>
          {/each}
        {:else if tab === 'cards'}
          <h2>{t('Karty')}</h2>
          {@render slider(t('Zaoblení'), look.card.radius, 0, 9, 0.2, (v) => setCard('radius', v))}
          {@render slider(t('Průhlednost'), 1 - look.card.opacity, 0, 1, 0.05, (v) => setCard('opacity', Math.round((1 - v) * 100) / 100))}
          {@render slider(t('Matné sklo'), look.card.blur, 0, 6, 0.5, (v) => setCard('blur', v))}
          {@render slider(t('Mezery'), look.gap, 0, 5, 0.25, (v) => (theme().gap = v))}
          <label class="row">
            <span>{t('Okraj')}</span>
            <input type="checkbox" checked={look.card.border} onchange={(e) => setCard('border', on(e))} />
          </label>
          <label class="row">
            <span>{t('Hloubka (lesk a stín)')}</span>
            <input type="checkbox" checked={look.card.depth} onchange={(e) => setCard('depth', on(e))} />
          </label>
          <label class="row">
            <span>{t('Tečky stránek')}</span>
            <input type="checkbox" checked={cfg.dots !== false} onchange={(e) => (cfg!.dots = on(e))} />
          </label>
          <p class="hint">{@html t('Matné sklo je vidět jen u průhledných karet nad tapetou.')}</p>
        {:else if tab === 'wall'}
          <h2>{t('Pozadí')}</h2>
          <div class="walls">
            <button class="wall none" class:on={!look.background?.image} onclick={() => setWall('image', undefined)}>{t('Žádné')}</button>
            {#each images as file (file.name)}
              <button
                class="wall"
                class:on={look.background?.image === file.name}
                style="background-image:url('{assetUrl(file.name)}')"
                title={file.name}
                aria-label={file.name}
                onclick={() => pickWall(file.name)}
              ></button>
            {/each}
            <label class="wall add">
              {t('+ Nahrát')}
              <input type="file" accept="image/*" onchange={(e) => upload(e, pickWall)} />
            </label>
          </div>
          <label class="row">
            <span>{t('Umístění')}</span>
            <select value={look.background?.fit ?? 'cover'} onchange={(e) => setWall('fit', str(e) as Background['fit'])}>
              <option value="cover">{t('Vyplnit')}</option>
              <option value="contain">{t('Přizpůsobit')}</option>
              <option value="stretch">{t('Roztáhnout')}</option>
              <option value="tile">{t('Dlaždice')}</option>
            </select>
          </label>
          {@render slider(t('Ztmavení'), look.background?.dim ?? 0, 0, 0.9, 0.05, (v) => setWall('dim', v))}
          {@render slider(t('Rozostření'), look.background?.blur ?? 0, 0, 8, 0.5, (v) => setWall('blur', v))}
          <label class="row">
            <span>{t('Barva / přechod')}</span>
            <input
              class="wide"
              type="text"
              placeholder="linear-gradient(135deg, #1b2a4a, #3b2a5c)"
              value={look.background?.fill ?? ''}
              onchange={(e) => setWall('fill', str(e))}
            />
          </label>
          <p class="hint">{@html t('Obrázky se ukládají do složky <code>assets</code> vedle nastavení. K tapetě se hodí průhledné karty (záložka Karty).')}</p>
        {:else if tab === 'font'}
          <h2>{t('Písmo')}</h2>
          {@render slider('Font size', Math.round((look.font.scale ?? 1) * 100), 75, 150, 5, (v) => setFontScale(v / 100), '%')}
          <div class="actions" style="margin-bottom:10px">
            <button class="btn" onclick={() => setFontScale(0.85)}>Compact (85%)</button>
            <button class="btn" onclick={() => setFontScale(1)}>Standard (100%)</button>
            <button class="btn" onclick={() => setFontScale(1.15)}>Large (115%)</button>
            <button class="btn" onclick={() => setFontScale(1.3)}>XL (130%)</button>
          </div>
          <label class="row">
            <span>{t('Styl')}</span>
            <select value={look.font.family ?? ''} onchange={(e) => setFont('family', str(e))}>
              {#each fontChoices as [value, name] (value)}
                <option {value}>{name}</option>
              {/each}
              {#if look.font.family && !fontChoices.some(([v]) => v === look.font.family)}
                <option value={look.font.family}>{look.font.family}</option>
              {/if}
            </select>
          </label>
          <label class="row">
            <span>{t('Vlastní soubor')}</span>
            <select value={look.font.file ?? ''} onchange={(e) => setFont('file', str(e))}>
              <option value="">{t('Žádný')}</option>
              {#each fonts as file (file.name)}
                <option value={file.name}>{file.name}</option>
              {/each}
            </select>
            <label class="btn">
              {t('Nahrát')}
              <input type="file" accept=".ttf,.otf,.woff,.woff2" onchange={(e) => upload(e, (name) => setFont('file', name))} />
            </label>
          </label>
          <p class="hint">{@html t('Vlastní soubor (.ttf, .otf, .woff, .woff2) má přednost před stylem.')}</p>
        {:else if tab === 'pages'}
          <h2>{t('Stránky')}</h2>
          <div class="actions" style="margin-bottom:12px">
            <button class="btn" onclick={() => (choosing = true)}>+ New Page</button>
            <button class="btn danger" onclick={resetPages}>Reset Pages</button>
          </div>
          {#each cfg.pages as page (page.id)}
            <fieldset>
              <label class="row">
                <span>{t('Název')}</span>
                <input class="wide" type="text" value={page.name} onchange={(e) => (page.name = str(e))} />
              </label>
              <label class="row">
                <span>{t('Motiv')}</span>
                <select value={typeof page.theme === 'string' ? page.theme : ''} onchange={(e) => setPageTheme(page, str(e))}>
                  <option value="">{t('Jako ostatní')}</option>
                  {#each themeNames as name (name)}
                    <option value={name}>{name}</option>
                  {/each}
                </select>
              </label>
              <label class="row">
                <span>{t('Tapeta')}</span>
                <select value={pageWall(page)} onchange={(e) => setPageWall(page, str(e))}>
                  <option value="">{t('Jako ostatní')}</option>
                  <option value="-">{t('Žádná')}</option>
                  {#each images as file (file.name)}
                    <option value={file.name}>{file.name}</option>
                  {/each}
                </select>
              </label>
            </fieldset>
          {/each}
        {:else if tab === 'keys'}
          <h2>{t('Tlačítka')}</h2>
          {#if deck}
            <label class="row">
              <span>{t('Panel')}</span>
              <select
                value={String(Math.min(deckIndex, decks.length - 1))}
                onchange={(e) => {
                  deckIndex = Number(str(e));
                  picked = 0;
                }}
              >
                {#each decks as d, i (d.widget.id)}
                  <option value={String(i)}>{d.page.name} – {d.widget.id}</option>
                {/each}
              </select>
            </label>
            <h3>{t('Sada')}</h3>
            <div class="packs">
              <button class="pack" class:on={!deck.config?.pack} onclick={() => choosePack('')}>
                <span class="pack-keys plain"><i></i><i></i><i></i><i></i></span>
                <small>{t('Bez sady')}</small>
              </button>
              {#each packNames as name (name)}
                {@const p = packs[name]}
                <button class="pack" class:on={deck.config?.pack === name} onclick={() => choosePack(name)} title={packTitles[name]}>
                  <span class="pack-keys shape-{p.shape ?? 'rounded'}">
                    {#each ['star', 'mic', 'gamepad-2', 'heart'] as icon, n (n)}
                      {@const sw = splitSwatch(swatchAt(p, n, 2))}
                      <i
                        class="look-{p.look} frame-{p.frame ?? 'none'}"
                        style="--tint:{sw.background};--ink:{sw.ink ?? (p.look === 'filled' ? '#fff' : sw.background)};--keybg:{p.key ?? (p.look === 'filled' ? sw.background : '#2c2c2e')};--ornament:{p.ornament ?? 'rgba(255,255,255,0.32)'}"
                      >
                        <Ornament kind={p.skin ?? 'none'} />
                        <b><Glyph name={icon} size={14} stroke={p.stroke ?? 2} /></b>
                      </i>
                    {/each}
                  </span>
                  <small>{packTitles[name]}</small>
                </button>
              {/each}
            </div>

            {#if deck.config?.pack}
              <label class="row">
                <span>{t('Barvy podle sady')}</span>
                <input type="checkbox" checked={deck.config?.packColors === true} onchange={(e) => setDeck('packColors', on(e) || '')} />
              </label>
            {/if}

            <h3>{t('Vzhled tlačítek')}</h3>
            <label class="row">
              <span>{t('Vzhled')}</span>
              <select value={deck.config?.look ?? ''} onchange={(e) => setDeck('look', str(e))}>
                <option value="">{deck.config?.pack ? t('Podle sady') : t('Barevná ikona')}</option>
                {#each looks as [value, name] (value)}
                  <option {value}>{name}</option>
                {/each}
              </select>
            </label>
            <label class="row">
              <span>{t('Ozdoba')}</span>
              <select value={deck.config?.skin ?? ''} onchange={(e) => setDeck('skin', str(e))}>
                <option value="">{deck.config?.pack ? t('Podle sady') : t('Žádná')}</option>
                {#each skins as name (name)}
                  <option value={name}>{skinNames[name]}</option>
                {/each}
              </select>
            </label>
            <label class="row">
              <span>{t('Rámeček')}</span>
              <select value={deck.config?.frame ?? ''} onchange={(e) => setDeck('frame', str(e))}>
                <option value="">{deck.config?.pack ? t('Podle sady') : t('Žádný')}</option>
                {#each frames as name (name)}
                  <option value={name}>{frameNames[name]}</option>
                {/each}
              </select>
            </label>
            <label class="row">
              <span>{t('Tvar')}</span>
              <select value={deck.config?.shape ?? ''} onchange={(e) => setDeck('shape', str(e))}>
                <option value="">{deck.config?.pack ? t('Podle sady') : t('Zaoblené')}</option>
                {#each shapes as name (name)}
                  <option value={name}>{shapeNames[name]}</option>
                {/each}
              </select>
            </label>
            <label class="row">
              <span>{t('Čáry ikon')}</span>
              <select value={String(deck.config?.stroke ?? '')} onchange={(e) => setDeck('stroke', str(e) ? Number(str(e)) : '')}>
                <option value="">{deck.config?.pack ? t('Podle sady') : t('Běžné')}</option>
                {#each strokes as [width, name] (name)}
                  <option value={String(width)}>{strokeNames[name]}</option>
                {/each}
              </select>
            </label>
            {@render slider(t('Velikost ikon'), deck.config?.iconScale ?? 100, 50, 160, 10, (v) => setDeck('iconScale', v === 100 ? '' : v), ' %')}

            <h3>{t('Mřížka tlačítek')}</h3>
            {@render slider(t('Sloupce'), deck.config?.cols ?? 6, 1, 12, 1, (v) => (deckConfig().cols = v))}
            {@render slider(t('Řádky (0 = podle počtu)'), deck.config?.rows ?? 0, 0, 10, 1, (v) => setDeck('rows', v || ''))}
            <label class="row">
              <span>{t('Mezery')}</span>
              <select value={deck.config?.gap ?? 'normal'} onchange={(e) => setDeck('gap', str(e) === 'normal' ? '' : str(e))}>
                {#each gaps as name (name)}
                  <option value={name}>{gapNames[name]}</option>
                {/each}
              </select>
            </label>
            <label class="row">
              <span>{t('Čtvercová tlačítka')}</span>
              <input type="checkbox" checked={deck.config?.square === true} onchange={(e) => setDeck('square', on(e) || '')} />
            </label>
            <label class="row">
              <span>{t('Popisky')}</span>
              <input type="checkbox" checked={deck.config?.labels !== false} onchange={(e) => (deckConfig().labels = on(e))} />
            </label>
            <p class="hint">{@html t('Víc tlačítek na obrazovku: přidej sloupce a řádky, zmenši mezery a vypni popisky. Na záložce Rozložení můžeš panel roztáhnout přes celou stránku nebo stránce dát jemnější mřížku.')}</p>

            <div class="keys" style="grid-template-columns:repeat({deck.config?.cols ?? 6},1fr)">
              {#each keys as k, i (i)}
                <button class="keycap" class:on={i === picked} onclick={() => (picked = i)} title={k.label}>
                  {#if k.text}
                    <b>{k.text}</b>
                  {:else if k.image}
                    <img src={assetUrl(k.image)} alt="" />
                  {:else}
                    <span style="color:{palette[k.color ?? ''] ?? k.color ?? '#fff'}"><Glyph name={k.icon} size={18} /></span>
                  {/if}
                </button>
              {/each}
              <button class="keycap add" onclick={addKey} title={t('Přidat tlačítko')}>+</button>
            </div>

            <h3>Quick-Add Prebuilt Buttons</h3>
            <div class="preset-tabs">
              {#each BUTTON_PRESET_CATEGORIES as cat (cat.id)}
                <button class="btn" class:on={presetCategory === cat.id} onclick={() => (presetCategory = cat.id)}>
                  {cat.label}
                </button>
              {/each}
            </div>
            <div class="preset-grid">
              {#each shownPresets as p (p.id)}
                <button class="preset-btn" onclick={() => addPresetKey(p.button)} title={p.button.label}>
                  <span class="preset-ico" style="background:{palette[p.button.color ?? ''] ?? p.button.color ?? '#38bdf8'}">
                    <Glyph name={p.button.icon} size={15} />
                  </span>
                  <span>{p.button.label}</span>
                </button>
              {/each}
            </div>

            {#if key}
              <fieldset>
                <div class="actions">
                  <button class="btn" onclick={() => moveKey(-1)} disabled={picked === 0}>{t('← Posunout')}</button>
                  <button class="btn" onclick={() => moveKey(1)} disabled={picked >= keys.length - 1}>{t('Posunout →')}</button>
                  <button class="btn danger" onclick={removeKey}>{t('Smazat')}</button>
                </div>
                <label class="row">
                  <span>{t('Popisek')}</span>
                  <input class="wide" type="text" value={key.label} oninput={(e) => (key.label = str(e))} />
                </label>
                <label class="row">
                  <span>{t('Velký text')}</span>
                  <input class="wide" type="text" placeholder={t('např. BRB nebo 1')} value={key.text ?? ''} oninput={(e) => setKey('text', str(e))} />
                </label>
                <label class="row">
                  <span>{t('Nadpisek')}</span>
                  <input class="wide" type="text" placeholder={t('např. SCENE')} value={key.caption ?? ''} oninput={(e) => setKey('caption', str(e))} />
                </label>
                <label class="row">
                  <span>{t('Vzhled')}</span>
                  <select value={key.look ?? ''} onchange={(e) => setKey('look', str(e) as KeyLook)}>
                    <option value="">{t('Podle panelu')}</option>
                    {#each looks as [value, name] (value)}
                      <option {value}>{name}</option>
                    {/each}
                  </select>
                </label>
                <div class="row top">
                  <span>{t('Barva')}</span>
                  {@render swatches(key.color, (v) => setKey('color', v))}
                </div>
                <div class="row top">
                  <span>{t('Barva ikony')}</span>
                  {@render swatches(key.ink, (v) => setKey('ink', v))}
                </div>
                {#if key.color || key.ink}
                  <div class="actions">
                    <button class="btn" onclick={() => { setKey('color', ''); setKey('ink', ''); }}>{t('Barvy podle sady')}</button>
                  </div>
                {/if}
                <label class="row">
                  <span>{t('Ozdoba')}</span>
                  <select value={key.skin ?? ''} onchange={(e) => setKey('skin', str(e) as DeckButton['skin'])}>
                    <option value="">{t('Podle panelu')}</option>
                    {#each skins as name (name)}
                      <option value={name}>{skinNames[name]}</option>
                    {/each}
                  </select>
                </label>
                <label class="row">
                  <span>{t('Rámeček')}</span>
                  <select value={key.frame ?? ''} onchange={(e) => setKey('frame', str(e) as DeckButton['frame'])}>
                    <option value="">{t('Podle panelu')}</option>
                    {#each frames as name (name)}
                      <option value={name}>{frameNames[name]}</option>
                    {/each}
                  </select>
                </label>
                <label class="row">
                  <span>{t('Tečka')}</span>
                  <select value={key.dot ?? ''} onchange={(e) => setKey('dot', str(e))}>
                    <option value="">{t('Žádná')}</option>
                    {#each Object.keys(palette) as name (name)}
                      <option value={name}>{name}</option>
                    {/each}
                  </select>
                </label>
                <label class="row">
                  <span>{t('Obrázek')}</span>
                  <select value={key.image ?? ''} onchange={(e) => setKey('image', str(e))}>
                    <option value="">{t('Žádný (ikona)')}</option>
                    {#each images as file (file.name)}
                      <option value={file.name}>{file.name}</option>
                    {/each}
                  </select>
                  <label class="btn">
                    {t('Nahrát')}
                    <input type="file" accept="image/*" onchange={(e) => upload(e, (name) => setKey('image', name))} />
                  </label>
                </label>
                <div class="row top">
                  <span>{t('Ikona')}</span>
                  <div class="picker">
                    <input class="wide search" type="search" placeholder={t('Hledat ikonu (anglicky: mic, game, discord…)')} bind:value={iconQuery} />
                    {#if !iconQuery.trim()}
                      <div class="groups">
                        {#each iconGroups as [group] (group)}
                          <button class:on={iconGroup === group} onclick={() => (iconGroup = group)}>{groupNames[group] ?? group}</button>
                        {/each}
                      </div>
                    {/if}
                    <div class="icons">
                      {#each shownIcons as name (name)}
                        <button class:on={(key.icon ?? 'square') === name} title={brands[name]?.title ?? name} aria-label={name} onclick={() => setKey('icon', name)}>
                          <Glyph {name} size={18} />
                        </button>
                      {:else}
                        <span class="hint">{t('Nic nenalezeno')}</span>
                      {/each}
                    </div>
                  </div>
                </div>

                <h3>{t('Co tlačítko udělá')}</h3>
                <label class="row">
                  <span>{t('Akce')}</span>
                  <select value={key.action.do} onchange={(e) => setActionKind(str(e))}>
                    {#each actionKinds as [value, name] (value)}
                      <option {value}>{name}</option>
                    {/each}
                  </select>
                </label>
                {#if key.action.do === 'launch'}
                  {@const a = key.action}
                  <label class="row">
                    <span>{t('Cíl')}</span>
                    <input class="wide" type="text" placeholder={t('program, soubor, https://… nebo spotify:')} value={a.target} onchange={(e) => (a.target = str(e))} />
                  </label>
                  <label class="row">
                    <span>{t('Parametry')}</span>
                    <input
                      class="wide"
                      type="text"
                      value={a.args ?? ''}
                      onchange={(e) => {
                        if (str(e)) a.args = str(e);
                        else delete a.args;
                      }}
                    />
                  </label>
                {:else if key.action.do === 'keys'}
                  {@const a = key.action}
                  <label class="row">
                    <span>{t('Zkratka')}</span>
                    <input class="wide" type="text" placeholder="ctrl+shift+esc" value={a.combo} onchange={(e) => (a.combo = str(e))} />
                  </label>
                {:else if key.action.do === 'audio.set_volume'}
                  {@const a = key.action}
                  {@render slider(t('Hlasitost'), Math.round(a.level * 100), 0, 100, 5, (v) => (a.level = v / 100), ' %')}
                {:else if (key.action.do as string) === 'display.set_brightness'}
                  {@const a = key.action as unknown as { level: number }}
                  {@render slider(t('Jas'), Math.round(a.level ?? 80), 0, 100, 5, (v) => (a.level = v), ' %')}
                {/if}
              </fieldset>
            {/if}
          {:else}
            <p class="hint">{@html t('V nastavení není žádný panel tlačítek.')}</p>
          {/if}
        {:else if tab === 'link'}
          <h2>{t('Připojení')}</h2>
          <h3>{t('Přes Wi-Fi')} <span class="badge">{t('Doporučeno')}</span></h3>
          <p class="hint first">{@html t('Nejjednodušší cesta: na telefonu není potřeba nic nastavovat ani nic připojovat. Stačí, aby byl ve stejné síti jako počítač.')}</p>
          <p class="hint first">{@html t('Počítač může být klidně na síťovém kabelu a telefon na Wi-Fi. Stačí, když jsou oba připojené ke stejnému routeru.')}</p>
          <label class="row">
            <span>{t('Povolit Wi-Fi')}</span>
            <input type="checkbox" checked={cfg.wireless === true} onchange={(e) => (cfg!.wireless = on(e))} />
          </label>
          {#if cfg.wireless}
            {#if pairing?.address && pairing.qr}
              <div class="qr">{@html pairing.qr}</div>
              <p class="hint center">{@html t('Naskenuj fotoaparátem telefonu. Telefon musí být ve stejné síti jako počítač.')}</p>
              {#if (pairing.addresses?.length ?? 0) > 1}
                <label class="row">
                  <span>{t('Síť počítače')}</span>
                  <select
                    value={pairing.address}
                    onchange={(e) => {
                      network = str(e);
                      loadLink();
                    }}
                  >
                    {#each pairing.addresses ?? [] as ip (ip)}
                      <option value={ip}>{ip}</option>
                    {/each}
                  </select>
                </label>
                <p class="hint first">{@html t('Počítač je ve více sítích. Když se telefon nepřipojí, zkus jinou adresu: má začínat stejně jako adresa telefonu.')}</p>
              {/if}
              <label class="row">
                <span>{t('Kód')}</span>
                <input class="wide code big" style="margin-left:0" type="text" readonly value={pairing.code ?? ''} />
              </label>
              <label class="row">
                <span>{t('Adresa')}</span>
                <input class="wide code" style="margin-left:0" type="text" readonly value={pairing.url ?? ''} />
              </label>
              <div class="actions">
                <button class="btn" onclick={() => loadLink(true)}>{t('Nový kód')}</button>
                <span class="state" style="align-self:center;margin-left:12px">{t('platí ještě {n} min, na jedno použití', { n: Math.ceil(pairing.seconds / 60) })}</span>
              </div>
            {:else if pairing && !pairing.address}
              <p class="problem" style="margin:12px 0 0">{@html t('Počítač není v místní síti (nemá soukromou adresu), takže se k němu telefon přes Wi-Fi nedostane.')}</p>
            {:else}
              <p class="hint">{@html t('Připravuji kód…')}</p>
            {/if}

            <p class="hint">{@html t('<strong>Bez kódu:</strong> aplikace pro Android najde tento počítač v síti sama. Klepni v ní na jeho jméno a tady na počítači potvrď otázku, která vyskočí.')}</p>
            <p class="hint">{@html t('<strong>Android:</strong> naskenuj kód v aplikaci StreamPhone. <strong>iPhone:</strong> naskenuj ho fotoaparátem, dashboard se otevře v Safari. Přes <code>Sdílet → Přidat na plochu</code> z něj uděláš aplikaci přes celou obrazovku; ta se páruje zvlášť, opsáním kódu.')}</p>

            {#if pairing?.firewall === false}
              <div class="row">
                <span style="flex:1">{t('Firewall Windows může telefon blokovat')}</span>
                <button class="btn" title={t('Windows se zeptá na oprávnění správce.')} onclick={allowFirewall}>{t('Povolit ve firewallu')}</button>
              </div>
              <p class="hint first">{@html t('Týká se to hlavně počítače na kabelu, kde Windows síť často vede jako veřejnou. Pravidlo pustí dovnitř jen zařízení z místní sítě a jen na port dashboardu.')}</p>
            {:else if pairing?.firewall}
              <div class="row">
                <span style="flex:1">{t('Firewall Windows')}</span>
                <output style="flex:none;color:#30d158">{t('povoleno')}</output>
              </div>
            {/if}

            <h3>{t('Spárované telefony')}</h3>
            {#each paired as device (device.id)}
              <div class="row">
                <span style="flex:1">{device.name}</span>
                <output style="flex:none">{new Date(device.created).toLocaleDateString(language())}</output>
                <button class="x" title={t('Zrušit spárování')} onclick={() => forget(device)}>×</button>
              </div>
            {:else}
              <p class="hint first">{@html t('Zatím žádný.')}</p>
            {/each}

            <p class="hint">{@html t('Windows se při prvním zapnutí zeptá, jestli má StreamPhone povolit v síti: povol ho pro <strong>soukromé</strong> sítě. Bez spárování se k tlačítkům nikdo ze sítě nedostane. Spojení ale není šifrované, takže Wi-Fi používej jen v síti, které věříš (doma), ne na veřejné.')}</p>
          {/if}

          <h3>{t('Kabelem')}</h3>
          <p class="hint first">{@html t('Pro místa bez Wi-Fi. Zapni na telefonu <code>Možnosti pro vývojáře → Ladění USB</code> a připoj ho; na počítači musí být nástroj <code>adb</code>. Dashboard se otevře sám, párovat není třeba.')}</p>

          <h3>{t('Aktualizace')}</h3>
          <div class="row">
            <span style="flex:1">{t('Nainstalovaná verze')}</span>
            <output style="flex:none">{update?.current ?? '…'}</output>
          </div>
          <label class="row">
            <span>{t('Hledat aktualizace při spuštění')}</span>
            <input type="checkbox" checked={cfg.updates?.check !== false} onchange={(e) => setUpdates('check', on(e) ? undefined : false)} />
          </label>
          <label class="row">
            <span>{t('Beta verze')}</span>
            <select
              value={cfg.updates?.beta === true ? 'yes' : cfg.updates?.beta === false ? 'no' : ''}
              onchange={(e) => setUpdates('beta', str(e) === 'yes' ? true : str(e) === 'no' ? false : undefined)}
            >
              <option value="">{t('Automaticky')}</option>
              <option value="yes">{t('Nabízet')}</option>
              <option value="no">{t('Nenabízet')}</option>
            </select>
          </label>
          <div class="actions">
            <button class="btn" onclick={checkUpdates} disabled={update?.checking}>{t('Zkontrolovat teď')}</button>
            <span class="state" style="align-self:center;margin-left:12px">
              {#if update?.checking}{t('Hledám…')}{:else if update?.found}{t('Nová verze {v}', { v: update.found.version })}{:else if update?.problem}{t('Nepodařilo se spojit s GitHubem')}{:else if update?.checked}{t('Máš nejnovější verzi')}{/if}
            </span>
          </div>
          <p class="hint">{@html t('StreamPhone se při spuštění a pak jednou za 6 hodin podívá na seznam vydání na GitHubu; o počítači nic neposílá. <strong>Automaticky</strong> znamená: kdo používá betu, dostane nabídku i dalších bet, kdo stabilní verzi, jen stabilních.')}</p>
        {:else if tab === 'night'}
          <h2>{t('Noční režim')}</h2>
          <label class="row">
            <span>{t('Zapnuto')}</span>
            <input type="checkbox" checked={cfg.night?.enabled === true} onchange={(e) => setNight('enabled', on(e))} />
          </label>
          <label class="row">
            <span>{t('Od')}</span>
            <input class="wide" type="time" value={cfg.night?.from ?? '22:00'} onchange={(e) => setNight('from', str(e))} />
          </label>
          <label class="row">
            <span>{t('Do')}</span>
            <input class="wide" type="time" value={cfg.night?.to ?? '07:00'} onchange={(e) => setNight('to', str(e))} />
          </label>
          {@render slider(t('Ztmavení'), cfg.night?.dim ?? 0.5, 0, 0.95, 0.05, (v) => setNight('dim', v))}
          <label class="row">
            <span>{t('Jen červené světlo')}</span>
            <input type="checkbox" checked={cfg.night?.red === true} onchange={(e) => setNight('red', on(e))} />
          </label>
          <label class="row">
            <span>{t('Přepnout na stránku')}</span>
            <select value={cfg.night?.page ?? ''} onchange={(e) => setNight('page', str(e))}>
              <option value="">{t('Nepřepínat')}</option>
              {#each cfg.pages as pg (pg.id)}
                <option value={pg.id}>{pg.name}</option>
              {/each}
            </select>
          </label>
          <p class="hint">{@html t('V nastaveném čase dashboard ztmavne, třeba pro telefon na nočním stolku. Chceš-li si ho hned prohlédnout, nastav rozsah tak, aby zahrnoval aktuální čas.')}</p>
        {/if}
      </div>
    {/if}
  </aside>

  <main>
    {#if cfg}
      <div class="bar">
        <div class="tabs">
          {#each cfg.pages as pg, i (pg.id)}
            <button
              class:on={i === Math.min(pageIndex, cfg.pages.length - 1)}
              onclick={() => {
                pageIndex = i;
                selectedId = null;
              }}>{pg.name}</button
            >
          {/each}
          <button
            class="plus"
            class:on={choosing && tab === 'layout'}
            title={t('Přidat stránku')}
            aria-label={t('Přidat stránku')}
            onclick={() => {
              choosing = tab === 'layout' ? !choosing : true;
              tab = 'layout';
            }}>+</button
          >
        </div>
        <div class="bar-right">
          <div class="orient-seg" title="Preview Orientation">
            <button
              class:on={!previewPortrait}
              onclick={() => (previewMode = 'landscape')}
            >Landscape</button>
            <button
              class:on={previewPortrait}
              onclick={() => (previewMode = 'portrait')}
            >Portrait</button>
          </div>
          <span class="state {status}"><i></i>{status === 'saving' ? t('Ukládám…') : status === 'error' ? t('Chyba') : t('Uloženo')}</span>
        </div>
      </div>
      <div class="stage">
        <div class="phone" class:portrait={previewPortrait} bind:clientWidth={phoneW} bind:clientHeight={phoneH}>
          <iframe title={t('Náhled telefonu')} src={previewUrl} bind:this={frame} onload={showPage}></iframe>
          {#if tab === 'layout' && page && phoneH && !(previewPortrait && g.rows <= g.cols)}
            <Layout
              {page}
              cols={g.cols}
              rows={g.rows}
              gap={look.gap}
              width={phoneW}
              height={phoneH}
              selected={selectedId}
              names={widgetNames}
              onselect={(id) => (selectedId = id)}
              onchange={place}
            />
          {/if}
        </div>
        <p class="hint center">{@html t('Živý náhled. Změny se ukládají samy a na připojeném telefonu se projeví hned.')}</p>
      </div>
    {:else if status !== 'error'}
      <div class="stage"><div class="phone waiting"></div></div>
    {/if}
  </main>

  {#if cfg}
    <PagePlannerModal
      open={choosing}
      existingIds={allIds()}
      themeOptions={themeNames}
      {widgetNames}
      tr={t}
      oncreate={createPlannedPage}
      onclose={() => (choosing = false)}
    />
  {/if}
</div>

<style>
  /* The editor's own look: near-black surfaces, warm white text and the violet
     of the key in the app's icon. Its variables carry an `e-` so that nothing
     drawn with the dashboard's components (key packs, ornaments) picks them up. */
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    background: #0b0b0e;
    color: #f1eee8;
    font: 13.5px/1.45 'Segoe UI Variable Text', 'Segoe UI', -apple-system, 'SF Pro Text', Inter, system-ui, Roboto, sans-serif;
    -webkit-font-smoothing: antialiased;
  }
  :global(#app) {
    height: 100%;
  }
  :global(*) {
    box-sizing: border-box;
  }
  .shell {
    --e-bg: #0b0b0e;
    --e-rail: #0e0e12;
    --e-panel: #131318;
    --e-raise: #1c1c23;
    --e-raise2: #26262f;
    --e-hover: #30303b;
    --e-line: rgba(255, 255, 255, 0.07);
    --e-line2: rgba(255, 255, 255, 0.13);
    --e-text: #f1eee8;
    --e-dim: #b3afba;
    --e-mute: #7a7683;
    --e-accent: #a394ff;
    --e-accent-hi: #b9adff;
    --e-accent-ink: #130f2b;
    --e-accent-soft: rgba(163, 148, 255, 0.14);
    --e-ok: #4ade80;
    --e-warn: #fbbf24;
    --e-bad: #ff6b6b;
    display: flex;
    height: 100%;
    color: var(--e-text);
    background: var(--e-bg);
  }
  .shell :global(::selection) {
    background: rgba(163, 148, 255, 0.4);
  }
  /* Thin scrollbars that only show their thumb. */
  .shell :global(*) {
    scrollbar-width: thin;
    scrollbar-color: var(--e-raise2) transparent;
  }
  .shell :global(::-webkit-scrollbar) {
    width: 10px;
    height: 10px;
  }
  .shell :global(::-webkit-scrollbar-thumb) {
    background: var(--e-raise2);
    border-radius: 10px;
    border: 3px solid transparent;
    background-clip: content-box;
  }
  .shell :global(::-webkit-scrollbar-thumb:hover) {
    background-color: var(--e-hover);
  }

  /* ---- Navigation on the left ---- */
  .rail {
    width: 204px;
    flex: none;
    display: flex;
    flex-direction: column;
    padding: 16px 10px 12px;
    background: var(--e-rail);
    border-right: 1px solid var(--e-line);
    overflow-y: auto;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 2px 8px 10px;
  }
  .mark {
    width: 34px;
    height: 34px;
    flex: none;
    color: var(--e-text);
  }
  .mark rect:not([fill]) {
    fill: #4a4a55;
  }
  .mark rect.lit {
    fill: var(--e-accent);
  }
  .name {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.2;
  }
  .name strong {
    font-size: 15px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .name small {
    color: var(--e-mute);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
  }
  .group {
    margin: 14px 10px 5px;
    color: var(--e-mute);
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.09em;
    text-transform: uppercase;
  }
  .item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 34px;
    padding: 0 10px;
    margin: 1px 0;
    border-radius: 9px;
    color: var(--e-dim);
    font-weight: 600;
    text-align: left;
    transition: background 0.12s, color 0.12s;
  }
  .item:hover {
    background: var(--e-raise);
    color: var(--e-text);
  }
  .item.on {
    background: var(--e-accent-soft);
    color: var(--e-text);
  }
  .item.on :global(svg) {
    color: var(--e-accent);
  }
  .item.on::before {
    content: '';
    position: absolute;
    left: -10px;
    top: 8px;
    bottom: 8px;
    width: 3px;
    border-radius: 0 3px 3px 0;
    background: var(--e-accent);
  }
  .item span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .item .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--e-accent);
  }
  .lang {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: auto;
    padding: 12px 8px 0;
    color: var(--e-mute);
  }
  .lang select {
    padding: 5px 26px 5px 8px;
    font-size: 12.5px;
    background-color: transparent;
    border-color: var(--e-line);
    color: var(--e-dim);
  }
  /* A narrow window keeps only the pictures. */
  @media (max-width: 1150px) {
    .rail {
      width: 58px;
      padding: 14px 8px 10px;
    }
    .brand {
      padding: 2px 4px 8px;
    }
    .name,
    .group,
    .item span,
    .lang {
      display: none;
    }
    .item {
      justify-content: center;
      padding: 0;
      height: 38px;
    }
    .item .dot {
      position: absolute;
      right: 7px;
      top: 7px;
    }
    .item.on::before {
      left: -8px;
    }
    .rail .group + .item {
      margin-top: 10px;
    }
  }

  /* ---- Settings ---- */
  aside {
    width: 408px;
    flex: none;
    display: flex;
    flex-direction: column;
    background: var(--e-panel);
    border-right: 1px solid var(--e-line);
    min-height: 0;
  }
  h2 {
    margin: 0 0 16px;
    font-size: 21px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 22px 0 8px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--e-mute);
  }
  h3::after {
    content: '';
    flex: 1;
    height: 1px;
    background: var(--e-line);
  }
  .problem {
    margin: 14px 18px 0;
    padding: 10px 12px;
    border-radius: 10px;
    background: rgba(255, 107, 107, 0.12);
    border: 1px solid rgba(255, 107, 107, 0.3);
    color: #ffa3a3;
  }
  .pane {
    padding: 22px 20px 44px;
    overflow-y: auto;
    min-height: 0;
    flex: 1;
  }
  button {
    font: inherit;
    color: inherit;
    background: none;
    border: 0;
    padding: 0;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .shell :global(button:focus-visible),
  .shell :global(input:focus-visible),
  .shell :global(select:focus-visible),
  .shell :global(textarea:focus-visible) {
    outline: 2px solid var(--e-accent);
    outline-offset: 1px;
  }
  .row {
    display: flex;
    align-items: center;
    min-height: 42px;
    padding: 5px 0;
    border-bottom: 1px solid var(--e-line);
  }
  .row.top {
    align-items: flex-start;
    padding: 10px 0;
  }
  .row > span:first-child {
    flex: 0 0 136px;
    padding-right: 10px;
    color: var(--e-dim);
  }
  .row output {
    flex: 0 0 50px;
    text-align: right;
    color: var(--e-mute);
    font-variant-numeric: tabular-nums;
  }

  /* Sliders: a thin track filled up to the thumb. */
  input[type='range'] {
    flex: 1;
    min-width: 0;
    height: 22px;
    margin: 0;
    background: none;
    -webkit-appearance: none;
    appearance: none;
    cursor: pointer;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 4px;
    background: linear-gradient(90deg, var(--e-accent) var(--p, 0%), var(--e-raise2) var(--p, 0%));
  }
  input[type='range']::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 15px;
    height: 15px;
    margin-top: -5.5px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.5);
    transition: transform 0.12s;
  }
  input[type='range']:hover::-webkit-slider-thumb {
    transform: scale(1.15);
  }
  input[type='range']::-moz-range-track {
    height: 4px;
    border-radius: 4px;
    background: var(--e-raise2);
  }
  input[type='range']::-moz-range-progress {
    height: 4px;
    border-radius: 4px;
    background: var(--e-accent);
  }
  input[type='range']::-moz-range-thumb {
    width: 15px;
    height: 15px;
    border: 0;
    border-radius: 50%;
    background: #fff;
  }

  /* Check boxes are switches. */
  input[type='checkbox'] {
    -webkit-appearance: none;
    appearance: none;
    position: relative;
    flex: none;
    width: 36px;
    height: 21px;
    margin: 0 0 0 auto;
    border-radius: 21px;
    background: var(--e-raise2);
    cursor: pointer;
    transition: background 0.15s;
  }
  input[type='checkbox']::before {
    content: '';
    position: absolute;
    left: 3px;
    top: 3px;
    width: 15px;
    height: 15px;
    border-radius: 50%;
    background: #c9c6cf;
    transition: transform 0.15s, background 0.15s;
  }
  input[type='checkbox']:checked {
    background: var(--e-accent);
  }
  input[type='checkbox']:checked::before {
    transform: translateX(15px);
    background: #fff;
  }

  input[type='text'],
  input[type='password'],
  input[type='time'],
  select {
    font: inherit;
    color: inherit;
    background-color: var(--e-raise);
    border: 1px solid var(--e-line2);
    border-radius: 8px;
    padding: 7px 10px;
    min-width: 0;
    flex: 1;
    transition: border-color 0.12s, background-color 0.12s;
  }
  input[type='text']:hover,
  input[type='password']:hover,
  input[type='time']:hover,
  select:hover {
    border-color: rgba(255, 255, 255, 0.22);
  }
  input::placeholder {
    color: var(--e-mute);
  }
  select {
    -webkit-appearance: none;
    appearance: none;
    padding-right: 28px;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 24 24' fill='none' stroke='%23b3afba' stroke-width='2.6' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='m6 9 6 6 6-6'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 9px center;
    cursor: pointer;
  }
  select :global(option) {
    background: #1c1c23;
    color: #f1eee8;
  }
  input[type='color'] {
    width: 34px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: 7px;
    background: none;
    flex: none;
    cursor: pointer;
  }
  .code {
    margin-left: 8px;
    font-family: 'Cascadia Mono', ui-monospace, Consolas, monospace;
    font-size: 12px;
  }
  .x {
    width: 26px;
    height: 26px;
    margin-left: 6px;
    border-radius: 50%;
    color: var(--e-mute);
    flex: none;
  }
  .x:hover:not(:disabled) {
    background: var(--e-raise2);
    color: var(--e-text);
  }
  input[type='file'] {
    display: none;
  }
  .btn {
    display: inline-flex;
    align-items: center;
    padding: 7px 13px;
    border-radius: 9px;
    background: var(--e-raise);
    border: 1px solid var(--e-line2);
    font-weight: 600;
    cursor: pointer;
    flex: none;
    transition: background 0.12s, border-color 0.12s, transform 0.08s;
  }
  .btn:hover:not(:disabled) {
    background: var(--e-raise2);
    border-color: rgba(255, 255, 255, 0.2);
  }
  .btn:active:not(:disabled) {
    transform: scale(0.97);
  }
  .btn.danger {
    color: var(--e-bad);
  }
  .btn.danger:hover:not(:disabled) {
    background: rgba(255, 107, 107, 0.12);
    border-color: rgba(255, 107, 107, 0.35);
  }
  .btn.primary {
    background: var(--e-accent);
    border-color: transparent;
    color: var(--e-accent-ink);
  }
  .btn.primary:hover:not(:disabled) {
    background: var(--e-accent-hi);
    border-color: transparent;
  }
  .row .btn,
  .row :global(label.btn) {
    margin-left: 8px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin: 14px 0 4px;
  }
  .hint {
    color: var(--e-mute);
    font-size: 12.5px;
    margin: 14px 0 0;
  }
  .hint.first {
    margin: 0 0 10px;
  }
  .hint.center {
    text-align: center;
  }
  .hint :global(strong) {
    color: var(--e-dim);
  }
  textarea {
    width: 100%;
    font: 11.5px/1.45 'Cascadia Mono', ui-monospace, Consolas, monospace;
    color: var(--e-dim);
    background: var(--e-bg);
    border: 1px solid var(--e-line2);
    border-radius: 8px;
    padding: 8px 10px;
    resize: vertical;
  }
  .pane :global(code) {
    padding: 1px 5px;
    border-radius: 5px;
    background: var(--e-raise);
    font-family: 'Cascadia Mono', ui-monospace, Consolas, monospace;
    font-size: 0.92em;
    color: var(--e-dim);
  }
  fieldset {
    border: 1px solid var(--e-line);
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.018);
    margin: 16px 0 0;
    padding: 6px 14px 14px;
    min-width: 0;
  }
  fieldset h3:first-child {
    margin-top: 12px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0 0 10px;
  }
  .chips button {
    padding: 6px 12px;
    border-radius: 8px;
    background: var(--e-raise);
    font-weight: 600;
    color: var(--e-dim);
  }
  .chips button:hover {
    background: var(--e-raise2);
  }
  .chips button.on {
    background: var(--e-text);
    color: #000;
  }
  .code.big {
    font-size: 17px;
    font-weight: 700;
    letter-spacing: 0.18em;
  }
  .steps {
    margin: 4px 0 10px;
    padding-left: 18px;
  }
  .steps li {
    margin: 4px 0;
  }
  .update {
    margin: 14px 18px 0;
    padding: 12px 14px;
    border-radius: 12px;
    background: var(--e-accent-soft);
    border: 1px solid rgba(163, 148, 255, 0.35);
    display: flex;
    flex-direction: column;
  }
  .update small {
    color: var(--e-dim);
    margin-top: 2px;
  }
  .update .actions {
    margin: 10px 0 0;
  }
  .update details {
    margin-top: 8px;
    color: var(--e-dim);
    font-size: 12px;
  }
  .update pre {
    white-space: pre-wrap;
    max-height: 180px;
    overflow-y: auto;
    font: 11.5px/1.45 'Cascadia Mono', ui-monospace, Consolas, monospace;
  }
  .update .bad {
    color: #ffa3a3;
    margin: 6px 0 0;
  }
  .badge {
    margin-left: 6px;
    padding: 2px 8px;
    border-radius: 20px;
    background: rgba(74, 222, 128, 0.16);
    color: var(--e-ok);
    font-size: 11px;
    font-weight: 700;
    vertical-align: 2px;
  }
  .tip {
    display: flex;
    align-items: center;
    gap: 12px;
    margin: 18px 0 0;
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--e-accent-soft);
    border: 1px solid rgba(163, 148, 255, 0.28);
    color: var(--e-dim);
    font-size: 12.5px;
  }
  .tip span {
    flex: 1;
  }

  .qr {
    width: 220px;
    margin: 14px auto 0;
    padding: 12px;
    border-radius: 16px;
    background: #fff;
    line-height: 0;
  }
  .qr :global(svg) {
    width: 100%;
    height: auto;
  }

  /* ---- Themes: each tile is the theme in small ---- */
  .themes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 10px;
  }
  .theme {
    min-width: 0;
    text-align: center;
    font-size: 12px;
    color: var(--e-dim);
  }
  .t-name {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 26px;
    white-space: nowrap;
    overflow: hidden;
  }
  .theme.on .t-name {
    color: var(--e-text);
    font-weight: 600;
  }
  .sample {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
    height: 74px;
    padding: 6px;
    border-radius: 11px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--e-line2);
    transition: transform 0.12s, box-shadow 0.12s;
  }
  .sample:hover {
    transform: translateY(-1px);
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.3), 0 6px 16px rgba(0, 0, 0, 0.4);
  }
  .theme.on .sample {
    box-shadow: 0 0 0 2px var(--e-panel), 0 0 0 4px var(--e-accent);
  }
  .s-card {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 4px;
    padding: 0 8px;
    border: 1px solid;
    text-align: left;
  }
  .s-card b {
    font-size: 13px;
    font-weight: 700;
    line-height: 1;
    letter-spacing: -0.02em;
  }
  .s-card u {
    display: block;
    width: 46%;
    height: 3px;
    border-radius: 3px;
  }
  .s-keys {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 4px;
    height: 17px;
  }
  .s-keys i {
    border: 1px solid;
  }
  .sample .cut {
    border-radius: 0 !important;
    clip-path: polygon(6px 0, 100% 0, 100% calc(100% - 6px), calc(100% - 6px) 100%, 0 100%, 0 6px);
  }
  .sample .ink {
    border-width: 2px;
    box-shadow: 2px 2px 0 #111;
  }

  /* Wallpapers */
  .walls {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 10px;
    margin-bottom: 12px;
  }
  .wall {
    height: 64px;
    border-radius: 10px;
    background: var(--e-raise) center / cover no-repeat;
    border: 2px solid transparent;
    display: grid;
    place-items: center;
    color: var(--e-dim);
    font-weight: 600;
    cursor: pointer;
  }
  .wall.on {
    border-color: var(--e-accent);
  }
  .wall.add {
    border: 1px dashed var(--e-line2);
    background: none;
  }
  .wall.add:hover {
    border-color: var(--e-accent);
    color: var(--e-text);
  }

  /* ---- Deck keys ---- */
  .keys {
    display: grid;
    gap: 6px;
    margin: 14px 0 4px;
  }
  .keycap {
    height: 44px;
    border-radius: 10px;
    background: var(--e-raise);
    border: 2px solid transparent;
    display: grid;
    place-items: center;
    overflow: hidden;
    font-size: 11px;
    transition: background 0.12s;
  }
  .keycap:hover {
    background: var(--e-raise2);
  }
  .keycap.on {
    border-color: var(--e-accent);
    background: var(--e-accent-soft);
  }
  .keycap.add {
    background: none;
    border: 1px dashed var(--e-line2);
    font-size: 18px;
    color: var(--e-mute);
  }
  .keycap img {
    width: 26px;
    height: 26px;
    border-radius: 6px;
    object-fit: cover;
  }
  .keycap span {
    display: grid;
  }
  .swatches,
  .icons {
    display: flex;
    flex-wrap: wrap;
    flex: 1;
    min-width: 0;
  }
  .swatch {
    width: 22px;
    height: 22px;
    margin: 0 6px 6px 0;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.2);
    transition: transform 0.1s;
  }
  .swatch:hover {
    transform: scale(1.15);
  }
  .swatch.on {
    box-shadow: 0 0 0 2px var(--e-panel), 0 0 0 4px var(--e-accent);
  }
  .picker {
    flex: 1;
    min-width: 0;
  }
  .search {
    width: 100%;
    margin: 0 0 6px !important;
  }
  .groups {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin: 0 0 6px;
  }
  .groups button {
    padding: 3px 8px;
    border-radius: 7px;
    background: var(--e-raise);
    color: var(--e-dim);
    font-size: 11.5px;
    font-weight: 600;
  }
  .groups button.on {
    background: var(--e-text);
    color: #000;
  }
  .icons {
    max-height: 210px;
    overflow-y: auto;
  }
  .icons button {
    width: 30px;
    height: 30px;
    margin: 0 3px 3px 0;
    border-radius: 7px;
    display: grid;
    place-items: center;
    color: var(--e-dim);
  }
  .icons button:hover {
    background: var(--e-raise2);
    color: var(--e-text);
  }
  .icons button.on {
    background: var(--e-accent);
    color: var(--e-accent-ink);
  }
  /* What can be put on a page, as tiles. */
  .adds {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }
  .add {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding: 11px 4px 8px;
    border-radius: 11px;
    background: var(--e-raise);
    border: 1px solid var(--e-line);
    color: var(--e-dim);
    font-size: 11.5px;
    font-weight: 600;
    transition: background 0.12s, color 0.12s, border-color 0.12s, transform 0.12s;
  }
  /* Long names (other languages) wrap onto a second line instead of being cut. */
  .add span {
    max-width: 100%;
    min-height: 2.4em;
    display: flex;
    align-items: center;
    text-align: center;
    line-height: 1.2;
  }
  .add:hover {
    background: var(--e-accent-soft);
    border-color: rgba(163, 148, 255, 0.4);
    color: var(--e-text);
    transform: translateY(-1px);
  }
  .add:hover :global(svg) {
    color: var(--e-accent);
  }
  .packs {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(78px, 1fr));
    gap: 8px;
    margin-bottom: 6px;
  }
  .pack {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 9px 6px 6px;
    border-radius: 12px;
    background: var(--e-raise);
    border: 2px solid transparent;
    transition: background 0.12s, transform 0.12s;
  }
  .pack:hover {
    background: var(--e-raise2);
    transform: translateY(-1px);
  }
  .pack.on {
    border-color: var(--e-accent);
    background: var(--e-accent-soft);
  }
  .pack small {
    margin-top: 6px;
    font-size: 11px;
    color: var(--e-dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }
  .pack-keys {
    display: grid;
    grid-template-columns: repeat(2, 30px);
    gap: 5px;
  }
  .pack-keys i {
    position: relative;
    width: 30px;
    height: 30px;
    border-radius: 8px;
    overflow: hidden;
    display: grid;
    place-items: center;
    background: var(--keybg, #2c2c2e);
    color: var(--ink, #fff);
    border: 1px solid rgba(255, 255, 255, 0.12);
  }
  .pack-keys i b {
    position: relative;
    z-index: 1;
    display: grid;
  }
  .pack-keys.plain i {
    background: #2c2c2e;
  }
  .pack-keys.shape-squircle i {
    border-radius: 9px;
  }
  .pack-keys.shape-circle i,
  .pack-keys.shape-pill i {
    border-radius: 50%;
  }
  .pack-keys.shape-square i {
    border-radius: 2px;
  }
  .pack-keys.shape-cut i {
    border-radius: 0;
    clip-path: polygon(7px 0, 100% 0, 100% calc(100% - 7px), calc(100% - 7px) 100%, 0 100%, 0 7px);
  }
  .pack-keys i.look-glyph,
  .pack-keys i.look-tinted {
    color: var(--tint);
  }
  .pack-keys i.look-tinted {
    background: color-mix(in srgb, var(--tint) 22%, #17171c);
  }
  .pack-keys i.frame-bevel {
    border: 2px solid rgba(255, 255, 255, 0.85);
  }
  .pack-keys i.frame-outline,
  .pack-keys i.frame-double {
    border: 1.5px solid var(--tint);
  }
  .pack-keys i.frame-glow {
    border: 1.5px solid var(--tint);
    box-shadow: 0 0 6px var(--tint);
  }
  .pack-keys i.frame-ink {
    border: 2px solid #111;
    box-shadow: 2px 2px 0 #111;
    overflow: visible;
  }
  .pack-keys i.frame-brackets {
    border-color: transparent;
    background:
      linear-gradient(var(--tint), var(--tint)) left top / 8px 1.5px no-repeat,
      linear-gradient(var(--tint), var(--tint)) left top / 1.5px 8px no-repeat,
      linear-gradient(var(--tint), var(--tint)) right bottom / 8px 1.5px no-repeat,
      linear-gradient(var(--tint), var(--tint)) right bottom / 1.5px 8px no-repeat,
      var(--keybg, #2c2c2e);
  }

  /* ---- The phone on the right ---- */
  main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background:
      radial-gradient(ellipse at 50% 42%, rgba(163, 148, 255, 0.07), transparent 62%),
      radial-gradient(rgba(255, 255, 255, 0.05) 1px, transparent 1.4px) 0 0 / 22px 22px,
      var(--e-bg);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 56px;
    padding: 10px 20px;
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    padding: 3px;
    border-radius: 11px;
    background: var(--e-panel);
    border: 1px solid var(--e-line);
  }
  .tabs button {
    padding: 5px 13px;
    border-radius: 8px;
    color: var(--e-dim);
    font-weight: 600;
    transition: background 0.12s, color 0.12s;
  }
  .tabs button:hover {
    color: var(--e-text);
    background: var(--e-raise);
  }
  .tabs button.on {
    background: var(--e-raise2);
    color: var(--e-text);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.4);
  }
  .tabs .plus {
    padding: 5px 11px;
    color: var(--e-mute);
  }
  .tabs .plus.on {
    background: var(--e-accent);
    color: var(--e-accent-ink);
  }
  .state {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-left: auto;
    font-size: 12px;
    color: var(--e-mute);
    white-space: nowrap;
  }
  .state i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--e-ok);
  }
  .state.saving i {
    background: var(--e-warn);
    animation: pulse 0.9s ease-in-out infinite;
  }
  .state.error {
    color: var(--e-bad);
  }
  .state.error i {
    background: var(--e-bad);
  }
  @keyframes pulse {
    50% {
      opacity: 0.3;
    }
  }
  .stage {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 8px 34px 40px;
  }
  .bar-right {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .orient-seg {
    display: inline-flex;
    padding: 2px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .orient-seg button {
    padding: 4px 10px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--dim);
  }
  .orient-seg button.on {
    background: var(--accent);
    color: #000;
  }
  .phone {
    width: min(100%, 900px);
    /* The frame keeps a phone's proportions (19.5 : 9, lying on its side). */
    position: relative;
    padding-top: min(46.2%, 415px);
    border-radius: 30px;
    background: #000;
    box-shadow:
      0 0 0 2px #2b2b33,
      0 0 0 10px #131317,
      0 0 0 11px rgba(255, 255, 255, 0.1),
      0 34px 80px rgba(0, 0, 0, 0.65);
    overflow: hidden;
    transition: width 0.25s ease, height 0.25s ease;
  }
  .phone.portrait {
    width: 312px;
    height: min(675px, calc(100vh - 170px));
    padding-top: 0;
  }
  .phone.waiting {
    animation: pulse 1.4s ease-in-out infinite;
  }
  iframe {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    border: 0;
  }
  .stage .hint {
    margin-top: 26px;
  }
  .preset-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 8px;
  }
  .preset-tabs .btn.on {
    background: var(--accent);
    color: #000;
    border-color: var(--accent);
  }
  .wc-picker {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin: 4px 0 8px;
  }
  .wc-picker .btn {
    padding: 4px 9px;
    font-size: 11px;
  }
  .wc-picker .btn.on {
    background: var(--accent);
    color: #000;
    border-color: var(--accent);
  }
  .preset-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(118px, 1fr));
    gap: 6px;
    max-height: 185px;
    overflow-y: auto;
    margin-bottom: 14px;
  }
  .preset-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.1);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    text-align: left;
  }
  .preset-btn:hover {
    border-color: var(--accent);
    background: rgba(255, 255, 255, 0.11);
  }
  .preset-ico {
    width: 24px;
    height: 24px;
    flex: none;
    border-radius: 6px;
    display: grid;
    place-items: center;
    color: #fff;
  }
</style>
