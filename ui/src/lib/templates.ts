// Ready-made page templates, layout validation, and page instantiation helpers.
// Keep this module strictly self-contained with `import type` only (no runtime
// relative imports, no Svelte rune imports, no structuredClone) so it runs both
// in the Vite/Svelte app and directly under `node --experimental-strip-types`.

import type { Grid, GridName } from './grid';
import type { ThemeInput } from './theme';
import type { Action, DeckButton, PageDef, WidgetDef } from './types';

export type TemplateCategory = 'dashboards' | 'media' | 'controls' | 'work' | 'gaming' | 'grids';

export interface Template {
  id: string;
  name: string;
  about: string;
  category: TemplateCategory;
  recommendedGrid?: GridName;
  theme?: ThemeInput;
  /** Widgets without ids; instantiation assigns collision-free ids. */
  widgets: Omit<WidgetDef, 'id'>[];
}

export type TranslateFn = (key: string, values?: Record<string, string | number>) => string;

export interface LayoutValidationResult {
  valid: boolean;
  overlaps: [number, number][];
  outOfBounds: number[];
  invalidSize: number[];
  collidingIndices: number[];
}

export interface InstantiatePageOptions {
  name?: string;
  category?: string;
  grid?: GridName;
  theme?: ThemeInput;
  includedWidgetIndices?: number[];
}

type Box = [x: number, y: number, w: number, h: number];

const VALID_GRIDS: GridName[] = ['12x6', '18x9', '24x12', '6x12', '4x8'];

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value));
}

export function gridOf(name: string | undefined): Grid {
  const [cols, rows] = (VALID_GRIDS.includes(name as GridName) ? (name as string) : '12x6').split('x').map(Number);
  return { cols, rows };
}

export function rescale<T extends { x: number; y: number; w: number; h: number }>(items: T[], from: Grid, to: Grid): void {
  const fx = to.cols / from.cols;
  const fy = to.rows / from.rows;
  for (const it of items) {
    const x = Math.round(it.x * fx);
    const y = Math.round(it.y * fy);
    const right = Math.min(to.cols, Math.max(x + 1, Math.round((it.x + it.w) * fx)));
    const bottom = Math.min(to.rows, Math.max(y + 1, Math.round((it.y + it.h) * fy)));
    it.x = Math.min(x, to.cols - 1);
    it.y = Math.min(y, to.rows - 1);
    it.w = right - it.x;
    it.h = bottom - it.y;
  }
}

const ENGLISH_DEFAULTS: Record<string, string> = {
  'PhoneBox Dashboard': 'PhoneBox Dashboard',
  'Přehled ve stylu PhoneBox: stavový řádek, hodiny, počasí, přehrávač a grafy.':
    'PhoneBox-style overview with status strip, clock, weather, media card, and sparkline charts.',
  'Zprávy a oznámení': 'Messaging & Notifications',
  'Živá oznámení z komunikačních aplikací a rychlé ovládání.':
    'Live messaging app notifications, unread badges, and quick controls.',
  'Média a vizualizér': 'Media & Visualizer',
  'Přehrávač PhoneBox, audio vizualizér a tlačítka přehrávání.':
    'PhoneBox media card, full audio visualizer, and quick playback deck.',
  'Rychlé ovládání systému': 'Quick System Controls',
  'Wi-Fi, Bluetooth, Nerušit, jas, hlasitost a stav počítače.':
    'Wi-Fi, Bluetooth, Do Not Disturb, brightness, audio, and system telemetry.',
  'Nová stránka': 'New Page',
  'Střih videa · Premiere Pro': 'Video editing · Premiere Pro',
  'Střih videa · DaVinci Resolve': 'Video editing · DaVinci Resolve',
  'Přehrávání, střih, značky a export na jedno klepnutí.': 'Playback, cuts, markers and export, one tap each.',
  'Náhled, vrstvy, klíčové snímky a render.': 'Preview, layers, keyframes and rendering.',
  Stream: 'Stream',
  'Vysílání, scény a mikrofon. V OBS nebo Streamlabs přiřaď akcím klávesy F13–F24.':
    'Going live, scenes and the microphone. In OBS or Streamlabs, assign the keys F13–F24 to the actions.',
  'Programování': 'Coding',
  'Nástroje po ruce, AI relace a lokální modely na očích.': 'Tools at hand, AI sessions and local models in view.',
  'Schůzky · Teams': 'Meetings · Teams',
  'Mikrofon, kamera a sdílení obrazovky bez hledání v okně.': 'Microphone, camera and screen sharing without hunting in the window.',
  Hudba: 'Music',
  'Co právě hraje, ovládání přehrávání a hlasitost.': "What's playing, playback controls and volume.",
  'Hraní': 'Gaming',
  'Kdo je na Discordu, vytížení počítače a záznam hry.': "Who's on Discord, the computer's load and game capture.",
  'Přehled počítače': 'Computer overview',
  'Procesor, paměť, síť a nejnáročnější programy.': 'Processor, memory, network and the heaviest programs.',
  'Zpět': 'Undo',
  Znovu: 'Redo',
  'Uložit': 'Save',
  'Přehrát': 'Play',
  Dozadu: 'Reverse',
  Pauza: 'Pause',
  'Dopředu': 'Forward',
  'Značka In': 'Mark In',
  'Značka Out': 'Mark Out',
  'Střih': 'Cut',
  'Smazat úsek': 'Ripple delete',
  'Ořez začátku': 'Trim start',
  'Ořez konce': 'Trim end',
  'Značka': 'Marker',
  'Přichytávání': 'Snapping',
  'Přiblížit': 'Zoom in',
  'Oddálit': 'Zoom out',
  Export: 'Export',
  'Celá časová osa': 'Whole timeline',
  'Náhled': 'Preview',
  'Předchozí snímek': 'Previous frame',
  'Další snímek': 'Next frame',
  'Začátek oblasti': 'Work area start',
  'Konec oblasti': 'Work area end',
  'Klíčové snímky': 'Keyframes',
  'Rozdělit vrstvu': 'Split layer',
  Duplikovat: 'Duplicate',
  'Předkompozice': 'Pre-compose',
  'Nová plocha': 'New solid',
  'Vrstva úprav': 'Adjustment layer',
  'Přizpůsobit oknu': 'Fit to window',
  'Fronta renderu': 'Render queue',
  'Vysílání': 'Go live',
  'Nahrávání': 'Recording',
  'Hned jsem zpět': 'Be right back',
  Mikrofon: 'Microphone',
  'Scéna {n}': 'Scene {n}',
  Kamera: 'Camera',
  'Ztlumit zvuk': 'Mute sound',
  'Snímek obrazovky': 'Screenshot',
  'Uložit záznam': 'Save replay',
  'Terminál': 'Terminal',
  'Prohlížeč': 'Browser',
  Soubory: 'Files',
  'Výstřižek': 'Snip',
  Zamknout: 'Lock',
  'Zvednout ruku': 'Raise hand',
  'Sdílet obrazovku': 'Share screen',
  'Rozmazat pozadí': 'Blur background',
  'Odejít': 'Leave',
  'Předchozí': 'Previous',
  'Další': 'Next',
  'Tišeji': 'Quieter',
  'Hlasitěji': 'Louder',
  Ztlumit: 'Mute',
  'Sluchátka': 'Headphones',
  'Nahrávat': 'Record',
  'Posledních 30 s': 'Last 30 s',
  'Přehrát / pauza': 'Play / pause',
  'Nastavení': 'Settings',
  'Kopírovat': 'Copy',
  'Vložit': 'Paste',
  Vyjmout: 'Cut',
  'Vybrat vše': 'Select all',
  Hledat: 'Find',
  'Nová karta': 'New tab',
  'Zavřít kartu': 'Close tab',
  'Obnovit kartu': 'Reopen tab',
  'Přepnout okno': 'Switch window',
  Plocha: 'Desktop',
  'Schránka': 'Clipboard',
  Emoji: 'Emoji',
  'Zobrazení úloh': 'Task view',
  Spustit: 'Run',
  'Správce úloh': 'Task Manager',
  'Vypnout displej': 'Turn the display off',
  'Kalkulačka': 'Calculator',
  'Poznámky': 'Notes',
  'Mřížka {c} × {r}': 'Grid {c} × {r}',
  '{n} tlačítek, sada {pack}': '{n} keys, pack {pack}',
};

function defaultTranslate(key: string, values?: Record<string, string | number>): string {
  let text = ENGLISH_DEFAULTS[key] ?? key;
  if (values) {
    for (const name in values) {
      text = text.split(`{${name}}`).join(String(values[name]));
    }
  }
  return text;
}

const keys = (combo: string): Action => ({ do: 'keys', combo });
const launch = (target: string): Action => ({ do: 'launch', target });

function key(label: string, icon: string, color: string, action: Action): DeckButton {
  return { label, icon, color, action };
}

function word(label: string, text: string, color: string, action: Action, more: Partial<DeckButton> = {}): DeckButton {
  return { label, text, color, action, look: 'tinted', ...more };
}

function widget(type: string, [x, y, w, h]: Box, config?: Record<string, unknown>): Omit<WidgetDef, 'id'> {
  return config ? { type, x, y, w, h, config } : { type, x, y, w, h };
}

function deck(box: Box, cols: number, buttons: DeckButton[]): Omit<WidgetDef, 'id'> {
  return widget('deck', box, { cols, buttons });
}

const FULL: Box = [0, 0, 12, 6];

export function getTemplates(tr: TranslateFn = defaultTranslate): Template[] {
  const undo = key(tr('Zpět'), 'undo', 'gray', keys('ctrl+z'));
  const redo = key(tr('Znovu'), 'redo', 'gray', keys('ctrl+shift+z'));
  const save = key(tr('Uložit'), 'save', 'green', keys('ctrl+s'));
  const transport = [
    key(tr('Přehrát'), 'play', 'green', keys('space')),
    word(tr('Dozadu'), 'J', 'blue', keys('j')),
    word(tr('Pauza'), 'K', 'blue', keys('k')),
    word(tr('Dopředu'), 'L', 'blue', keys('l')),
    word(tr('Značka In'), 'IN', 'yellow', keys('i')),
    word(tr('Značka Out'), 'OUT', 'yellow', keys('o')),
  ];

  return [
    {
      id: 'ultimate-main',
      name: 'Ultimate Main Dashboard',
      about: 'Pre-built main dashboard with status clock, weather, PhoneBox media, system monitor, and 8 quick-launch apps.',
      category: 'dashboards',
      recommendedGrid: '12x6',
      widgets: [
        widget('clock', [0, 0, 5, 4], { statusStrip: true, weather: true, seconds: true }),
        widget('media', [5, 0, 4, 4], { variant: 'phonebox', showVisualizer: true, visualizerMode: 'bars', artBackground: true }),
        widget('system', [9, 0, 3, 4]),
        deck([0, 4, 12, 2], 8, [
          key('Chrome', 'globe', 'cyan', launch('chrome.exe')),
          key('Edge', 'compass', 'blue', launch('msedge.exe')),
          key('Discord', 'message', 'indigo', launch('discord:')),
          key('Spotify', 'music', 'green', launch('spotify:')),
          key('Steam', 'gamepad', 'purple', launch('steam://open/main')),
          key('VS Code', 'code', 'blue', launch('%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe')),
          key('OBS', 'video', 'pink', launch('obs64.exe')),
          key('Files', 'folder', 'yellow', launch('explorer.exe')),
        ]),
      ],
    },
    {
      id: 'visualizer-soundboard',
      name: 'Visualizer & Soundboard',
      about: 'Album-cover audio visualizer with Mini Monitor alongside tactile SFX Soundboard pads.',
      category: 'media',
      recommendedGrid: '12x6',
      widgets: [
        widget('visualizer', [0, 0, 7, 6], { mode: 'mirror', sensitivity: 1.25, coverBackground: true, miniMonitor: true }),
        widget('soundboard', [7, 0, 5, 6], { output: 'both', columns: 2 }),
      ],
    },
    {
      id: 'ai-process-hub',
      name: 'AI & Process Command',
      about: 'Interactive AI Sessions with quick-action popup, live process monitor with sparkline, and system metrics.',
      category: 'work',
      recommendedGrid: '12x6',
      widgets: [
        widget('ai', [0, 0, 5, 4]),
        widget('processes', [5, 0, 7, 4]),
        widget('metrics', [0, 4, 12, 2], { layout: 'row', sparklines: true, alerts: true }),
      ],
    },
    {
      id: 'phonebox-overview',
      name: tr('PhoneBox Dashboard'),
      about: tr('Přehled ve stylu PhoneBox: stavový řádek, hodiny, počasí, přehrávač a grafy.'),
      category: 'dashboards',
      recommendedGrid: '12x6',
      widgets: [
        widget('clock', [0, 0, 6, 4], { statusStrip: true, weather: true, seconds: true, frameless: true }),
        widget('media', [6, 0, 6, 4], { variant: 'phonebox', showVisualizer: true, visualizerMode: 'bars', artBackground: true }),
        widget('metrics', [0, 4, 12, 2], { layout: 'row', sparklines: true, alerts: true }),
      ],
    },
    {
      id: 'notifications-hub',
      name: tr('Zprávy a oznámení'),
      about: tr('Živá oznámení z komunikačních aplikací a rychlé ovládání.'),
      category: 'dashboards',
      recommendedGrid: '12x6',
      widgets: [
        widget('notifications', [0, 0, 7, 6]),
        widget('controls', [7, 0, 5, 3]),
        widget('clock', [7, 3, 5, 3], { seconds: true, date: true }),
      ],
    },
    {
      id: 'soundboard',
      name: 'Soundboard SFX',
      about: 'Prebuilt sound effects pads with live MyInstants.com browser & 1-click MP3 download.',
      category: 'media',
      recommendedGrid: '12x6',
      widgets: [
        widget('soundboard', [0, 0, 12, 6], { output: 'both', columns: 4 }),
      ],
    },
    {
      id: 'media-visualizer',
      name: tr('Média a vizualizér'),
      about: tr('Přehrávač PhoneBox, audio vizualizér a tlačítka přehrávání.'),
      category: 'media',
      recommendedGrid: '12x6',
      widgets: [
        widget('media', [0, 0, 6, 4], { variant: 'phonebox', showVisualizer: false }),
        widget('visualizer', [6, 0, 6, 4], { mode: 'both', sensitivity: 1.2 }),
        deck([0, 4, 12, 2], 6, [
          key(tr('Předchozí'), 'prev', 'blue', { do: 'media.prev' }),
          key(tr('Přehrát / pauza'), 'play', 'green', { do: 'media.play_pause' }),
          key(tr('Další'), 'next', 'blue', { do: 'media.next' }),
          key(tr('Tišeji'), 'volume-1', 'gray', { do: 'audio.volume_down', step: 0.05 }),
          key(tr('Hlasitěji'), 'volume-2', 'cyan', { do: 'audio.volume_up', step: 0.05 }),
          key(tr('Ztlumit'), 'mute', 'orange', { do: 'audio.mute_toggle' }),
        ]),
      ],
    },
    {
      id: 'quick-controls',
      name: tr('Rychlé ovládání systému'),
      about: tr('Wi-Fi, Bluetooth, Nerušit, jas, hlasitost a stav počítače.'),
      category: 'controls',
      recommendedGrid: '12x6',
      widgets: [
        widget('controls', [0, 0, 7, 6]),
        widget('metrics', [7, 0, 5, 4], { layout: 'quad' }),
        widget('battery', [7, 4, 5, 2]),
      ],
    },
    {
      id: 'premiere',
      name: tr('Střih videa · Premiere Pro'),
      about: tr('Přehrávání, střih, značky a export na jedno klepnutí.'),
      category: 'work',
      recommendedGrid: '12x6',
      widgets: [
        deck(FULL, 6, [
          ...transport,
          key(tr('Střih'), 'scissors', 'red', keys('ctrl+k')),
          key(tr('Smazat úsek'), 'trash', 'red', keys('shift+delete')),
          word(tr('Ořez začátku'), 'Q', 'orange', keys('q')),
          word(tr('Ořez konce'), 'W', 'orange', keys('w')),
          key(tr('Značka'), 'flag', 'purple', keys('m')),
          key(tr('Přichytávání'), 'magnet', 'purple', keys('s')),
          undo,
          redo,
          key(tr('Přiblížit'), 'zoom-in', 'cyan', keys('=')),
          key(tr('Oddálit'), 'zoom-out', 'cyan', keys('-')),
          save,
          key(tr('Export'), 'upload', 'pink', keys('ctrl+m')),
        ]),
      ],
    },
    {
      id: 'resolve',
      name: tr('Střih videa · DaVinci Resolve'),
      about: tr('Přehrávání, střih, značky a export na jedno klepnutí.'),
      category: 'work',
      recommendedGrid: '12x6',
      widgets: [
        deck(FULL, 6, [
          ...transport,
          key(tr('Střih'), 'scissors', 'red', keys('ctrl+b')),
          key(tr('Smazat úsek'), 'trash', 'red', keys('shift+backspace')),
          key(tr('Ořez začátku'), 'prev', 'orange', keys('ctrl+shift+[')),
          key(tr('Ořez konce'), 'next', 'orange', keys('ctrl+shift+]')),
          key(tr('Značka'), 'flag', 'purple', keys('m')),
          key(tr('Přichytávání'), 'magnet', 'purple', keys('n')),
          undo,
          redo,
          key(tr('Přiblížit'), 'zoom-in', 'cyan', keys('ctrl+=')),
          key(tr('Oddálit'), 'zoom-out', 'cyan', keys('ctrl+-')),
          key(tr('Celá časová osa'), 'monitor', 'cyan', keys('shift+z')),
          save,
        ]),
      ],
    },
    {
      id: 'aftereffects',
      name: 'After Effects',
      about: tr('Náhled, vrstvy, klíčové snímky a render.'),
      category: 'work',
      recommendedGrid: '12x6',
      widgets: [
        deck(FULL, 6, [
          key(tr('Náhled'), 'play', 'green', keys('space')),
          key(tr('Předchozí snímek'), 'prev', 'blue', keys('pageup')),
          key(tr('Další snímek'), 'next', 'blue', keys('pagedown')),
          word(tr('Začátek oblasti'), 'B', 'yellow', keys('b')),
          word(tr('Konec oblasti'), 'N', 'yellow', keys('n')),
          word(tr('Klíčové snímky'), 'U', 'purple', keys('u')),
          key(tr('Rozdělit vrstvu'), 'scissors', 'red', keys('ctrl+shift+d')),
          key(tr('Duplikovat'), 'copy', 'orange', keys('ctrl+d')),
          key(tr('Předkompozice'), 'layers', 'orange', keys('ctrl+shift+c')),
          key(tr('Nová plocha'), 'square', 'indigo', keys('ctrl+y')),
          key(tr('Vrstva úprav'), 'sun', 'indigo', keys('ctrl+alt+y')),
          word('Easy Ease', 'F9', 'purple', keys('f9')),
          undo,
          redo,
          key(tr('Přizpůsobit oknu'), 'monitor', 'cyan', keys('shift+/')),
          save,
          key(tr('Fronta renderu'), 'film', 'pink', keys('ctrl+m')),
          key('Media Encoder', 'upload', 'pink', keys('ctrl+alt+m')),
        ]),
      ],
    },
    {
      id: 'stream',
      name: tr('Stream'),
      about: tr('Vysílání, scény a mikrofon. V OBS nebo Streamlabs přiřaď akcím klávesy F13–F24.'),
      category: 'gaming',
      recommendedGrid: '12x6',
      widgets: [
        deck([0, 0, 8, 6], 4, [
          word(tr('Vysílání'), 'LIVE', 'red', keys('f13'), { look: 'filled', dot: 'white' }),
          word(tr('Nahrávání'), 'REC', 'red', keys('f14'), { dot: 'red' }),
          word(tr('Hned jsem zpět'), 'BRB', 'orange', keys('f15')),
          key(tr('Mikrofon'), 'mic-off', 'yellow', keys('f16')),
          ...[1, 2, 3, 4].map((n) => word(tr('Scéna {n}', { n }), String(n), 'blue', keys(`f${16 + n}`), { caption: 'SCENE' })),
          key(tr('Kamera'), 'video', 'purple', keys('f21')),
          key(tr('Ztlumit zvuk'), 'mute', 'gray', keys('f22')),
          key(tr('Snímek obrazovky'), 'camera', 'cyan', keys('f23')),
          key(tr('Uložit záznam'), 'download', 'green', keys('f24')),
        ]),
        widget('system', [8, 0, 4, 3]),
        widget('clock', [8, 3, 4, 3]),
      ],
    },
    {
      id: 'code',
      name: tr('Programování'),
      about: tr('Nástroje po ruce, AI relace a lokální modely na očích.'),
      category: 'work',
      recommendedGrid: '12x6',
      widgets: [
        deck([0, 0, 4, 6], 2, [
          key(tr('Terminál'), 'terminal', 'graphite', launch('wt.exe')),
          key('VS Code', 'code', 'blue', launch('%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe')),
          key(tr('Prohlížeč'), 'globe', 'cyan', launch('https://www.google.com')),
          key(tr('Soubory'), 'folder', 'yellow', launch('explorer.exe')),
          key(tr('Výstřižek'), 'scissors', 'purple', launch('ms-screenclip:')),
          key(tr('Zamknout'), 'lock', 'red', { do: 'system.lock' }),
        ]),
        widget('ai', [4, 0, 4, 6]),
        widget('models', [8, 0, 4, 3]),
        widget('processes', [8, 3, 4, 3]),
      ],
    },
    {
      id: 'meeting',
      name: tr('Schůzky · Teams'),
      about: tr('Mikrofon, kamera a sdílení obrazovky bez hledání v okně.'),
      category: 'work',
      recommendedGrid: '12x6',
      widgets: [
        deck([0, 0, 8, 6], 3, [
          key(tr('Mikrofon'), 'mic-off', 'red', keys('ctrl+shift+m')),
          key(tr('Kamera'), 'video', 'blue', keys('ctrl+shift+o')),
          key(tr('Zvednout ruku'), 'hand', 'yellow', keys('ctrl+shift+k')),
          key(tr('Sdílet obrazovku'), 'monitor', 'green', keys('ctrl+shift+e')),
          key(tr('Rozmazat pozadí'), 'image', 'purple', keys('ctrl+shift+p')),
          key(tr('Odejít'), 'power', 'red', keys('ctrl+shift+h')),
        ]),
        widget('clock', [8, 0, 4, 3]),
        widget('calendar', [8, 3, 4, 3]),
      ],
    },
    {
      id: 'music',
      name: tr('Hudba'),
      about: tr('Co právě hraje, ovládání přehrávání a hlasitost.'),
      category: 'media',
      recommendedGrid: '12x6',
      widgets: [
        widget('media', [0, 0, 8, 4]),
        widget('clock', [8, 0, 4, 4]),
        deck([0, 4, 12, 2], 6, [
          key(tr('Předchozí'), 'prev', 'blue', { do: 'media.prev' }),
          key(tr('Přehrát'), 'play', 'green', { do: 'media.play_pause' }),
          key(tr('Další'), 'next', 'blue', { do: 'media.next' }),
          key(tr('Tišeji'), 'volume', 'gray', keys('volumedown')),
          key(tr('Hlasitěji'), 'volume', 'cyan', keys('volumeup')),
          key(tr('Ztlumit'), 'mute', 'orange', { do: 'audio.mute_toggle' }),
        ]),
      ],
    },
    {
      id: 'game',
      name: tr('Hraní'),
      about: tr('Kdo je na Discordu, vytížení počítače a záznam hry.'),
      category: 'gaming',
      recommendedGrid: '12x6',
      widgets: [
        widget('discord', [0, 0, 4, 6]),
        widget('system', [4, 0, 4, 3]),
        widget('media', [4, 3, 4, 3]),
        deck([8, 0, 4, 6], 2, [
          key(tr('Mikrofon'), 'mic-off', 'red', keys('ctrl+shift+m')),
          key(tr('Sluchátka'), 'headphones', 'orange', keys('ctrl+shift+d')),
          key(tr('Snímek obrazovky'), 'camera', 'cyan', keys('win+alt+printscreen')),
          key(tr('Nahrávat'), 'live', 'red', keys('win+alt+r')),
          key(tr('Posledních 30 s'), 'download', 'green', keys('win+alt+g')),
          key(tr('Ztlumit'), 'mute', 'gray', { do: 'audio.mute_toggle' }),
        ]),
      ],
    },
    {
      id: 'monitor',
      name: tr('Přehled počítače'),
      about: tr('Procesor, paměť, síť a nejnáročnější programy.'),
      category: 'dashboards',
      recommendedGrid: '12x6',
      widgets: [widget('system', [0, 0, 4, 6]), widget('processes', [4, 0, 8, 6])],
    },
  ];
}

export function getKeyGrids(tr: TranslateFn = defaultTranslate): Template[] {
  const plain = (label: string, icon: string, action: Action): DeckButton => ({ label, icon, action });
  const pool: DeckButton[] = [
    plain(tr('Přehrát / pauza'), 'play', { do: 'media.play_pause' }),
    plain(tr('Další'), 'skip-forward', { do: 'media.next' }),
    plain(tr('Předchozí'), 'skip-back', { do: 'media.prev' }),
    plain(tr('Ztlumit'), 'volume-x', { do: 'audio.mute_toggle' }),
    plain(tr('Mikrofon'), 'mic-off', keys('f16')),
    plain(tr('Vysílání'), 'radio', keys('f13')),
    plain(tr('Nahrávání'), 'disc-album', keys('f14')),
    plain(tr('Kamera'), 'video', keys('f21')),
    plain(tr('Prohlížeč'), 'globe', launch('https://www.google.com')),
    plain(tr('Soubory'), 'folder', launch('explorer.exe')),
    plain(tr('Terminál'), 'terminal', launch('wt.exe')),
    plain(tr('Nastavení'), 'settings', launch('ms-settings:')),
    plain(tr('Kopírovat'), 'copy', keys('ctrl+c')),
    plain(tr('Vložit'), 'clipboard-paste', keys('ctrl+v')),
    plain(tr('Vyjmout'), 'scissors', keys('ctrl+x')),
    plain(tr('Zpět'), 'undo', keys('ctrl+z')),
    plain(tr('Znovu'), 'redo', keys('ctrl+y')),
    plain(tr('Uložit'), 'save', keys('ctrl+s')),
    plain(tr('Vybrat vše'), 'scan', keys('ctrl+a')),
    plain(tr('Hledat'), 'search', keys('ctrl+f')),
    plain(tr('Nová karta'), 'plus', keys('ctrl+t')),
    plain(tr('Zavřít kartu'), 'x', keys('ctrl+w')),
    plain(tr('Obnovit kartu'), 'rotate-ccw', keys('ctrl+shift+t')),
    plain(tr('Přepnout okno'), 'app-window', keys('alt+tab')),
    plain(tr('Plocha'), 'monitor', keys('win+d')),
    plain(tr('Výstřižek'), 'crop', keys('win+shift+s')),
    plain(tr('Schránka'), 'clipboard', keys('win+v')),
    plain(tr('Emoji'), 'face-slightly-smiling', keys('win+.')),
    plain(tr('Zobrazení úloh'), 'layout-grid', keys('win+tab')),
    plain(tr('Spustit'), 'rocket', keys('win+r')),
    plain(tr('Správce úloh'), 'activity', keys('ctrl+shift+esc')),
    plain(tr('Zamknout'), 'lock', { do: 'system.lock' }),
    plain(tr('Vypnout displej'), 'moon', { do: 'display.off' }),
    plain(tr('Tišeji'), 'volume-1', keys('volumedown')),
    plain(tr('Hlasitěji'), 'volume-2', keys('volumeup')),
    plain(tr('Snímek obrazovky'), 'camera', keys('printscreen')),
    plain(tr('Přiblížit'), 'zoom-in', keys('ctrl+=')),
    plain(tr('Oddálit'), 'zoom-out', keys('ctrl+-')),
    plain(tr('Kalkulačka'), 'calculator', launch('calc.exe')),
    plain(tr('Poznámky'), 'notebook', launch('notepad.exe')),
    plain('Spotify', 'spotify', launch('spotify:')),
    plain('Discord', 'discord', launch('discord:')),
    plain('Steam', 'steam', launch('steam:')),
    plain('YouTube', 'youtube', launch('https://www.youtube.com')),
    plain('Twitch', 'twitch', launch('https://www.twitch.tv')),
    plain('OBS', 'obsstudio', launch('obs64.exe')),
    plain(tr('Scéna {n}', { n: 1 }), 'clapperboard', keys('f17')),
    plain(tr('Scéna {n}', { n: 2 }), 'clapperboard', keys('f18')),
  ];
  const sizes: [cols: number, rows: number, pack: string][] = [
    [3, 2, 'cotton'],
    [4, 3, 'lavender'],
    [5, 3, 'sage'],
    [6, 4, 'ocean'],
    [8, 4, 'neon'],
    [8, 6, 'mono'],
  ];
  return sizes.map(([cols, rows, pack]) => ({
    id: `grid-${cols}x${rows}`,
    name: tr('Mřížka {c} × {r}', { c: cols, r: rows }),
    about: tr('{n} tlačítek, sada {pack}', { n: cols * rows, pack }),
    category: 'grids',
    recommendedGrid: cols * rows >= 32 ? '24x12' : '12x6',
    widgets: [widget('deck', FULL, { cols, rows, pack, labels: cols * rows <= 24, buttons: clone(pool.slice(0, cols * rows)) })],
  }));
}

export function validatePageLayout(
  widgets: readonly Pick<WidgetDef, 'x' | 'y' | 'w' | 'h'>[],
  grid: string | Grid = '12x6',
): LayoutValidationResult {
  const g = typeof grid === 'string' ? gridOf(grid) : grid;
  const overlaps: [number, number][] = [];
  const outOfBounds: number[] = [];
  const invalidSize: number[] = [];
  const collidingSet = new Set<number>();

  for (let i = 0; i < widgets.length; i++) {
    const a = widgets[i];
    if (!Number.isFinite(a.x) || !Number.isFinite(a.y) || !Number.isFinite(a.w) || !Number.isFinite(a.h) || a.w < 1 || a.h < 1) {
      invalidSize.push(i);
      collidingSet.add(i);
    } else if (a.x < 0 || a.y < 0 || a.x + a.w > g.cols || a.y + a.h > g.rows) {
      outOfBounds.push(i);
      collidingSet.add(i);
    }

    for (let j = i + 1; j < widgets.length; j++) {
      const b = widgets[j];
      if (a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h) {
        overlaps.push([i, j]);
        collidingSet.add(i);
        collidingSet.add(j);
      }
    }
  }

  return {
    valid: overlaps.length === 0 && outOfBounds.length === 0 && invalidSize.length === 0,
    overlaps,
    outOfBounds,
    invalidSize,
    collidingIndices: [...collidingSet].sort((a, b) => a - b),
  };
}

function nextFreeId(used: Set<string>, base: string): string {
  const clean = base.replace(/[^a-z0-9-_]+/gi, '-').replace(/^-+|-+$/g, '') || 'item';
  if (!used.has(clean)) {
    used.add(clean);
    return clean;
  }
  let n = 2;
  while (used.has(`${clean}-${n}`)) n++;
  const id = `${clean}-${n}`;
  used.add(id);
  return id;
}

export function instantiateTemplatePage(
  template: Template | null | undefined,
  opts: InstantiatePageOptions = {},
  existingIds: Iterable<string> = [],
): PageDef {
  const used = new Set<string>(existingIds);
  const pageId = nextFreeId(used, template?.id ?? 'page');
  const fallbackName = template ? template.name.split(' · ').pop()!.trim() : 'New Page';
  const name = opts.name?.trim() || fallbackName;
  const targetGrid: GridName = opts.grid && VALID_GRIDS.includes(opts.grid) ? opts.grid : (template?.recommendedGrid ?? '12x6');

  const sourceWidgets = template?.widgets ?? [];
  const selectedWidgets = opts.includedWidgetIndices
    ? sourceWidgets.filter((_, idx) => opts.includedWidgetIndices!.includes(idx))
    : sourceWidgets;

  const widgets: WidgetDef[] = selectedWidgets.map((raw) => {
    const copy = clone(raw);
    return {
      ...copy,
      id: nextFreeId(used, `${pageId}-${copy.type}`),
    };
  });

  if (targetGrid !== '12x6' && widgets.length > 0) {
    rescale(widgets, gridOf('12x6'), gridOf(targetGrid));
  }

  const page: PageDef = {
    id: pageId,
    name,
    widgets,
  };

  if (targetGrid !== '12x6') {
    page.grid = targetGrid;
  }
  const category = opts.category?.trim();
  if (category) {
    page.category = category;
  }
  if (opts.theme !== undefined && opts.theme !== null && opts.theme !== '') {
    page.theme = clone(opts.theme);
  } else if (template?.theme) {
    page.theme = clone(template.theme);
  }

  return page;
}
