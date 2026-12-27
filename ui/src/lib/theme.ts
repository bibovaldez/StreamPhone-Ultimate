// Look of the dashboard: built-in themes, the user's own themes from
// config.json, wallpapers, and per-page / per-widget overrides. Everything ends
// up as CSS variables, so a page or a widget restyles just its own subtree.

export interface Colors {
  bg: string;
  card: string;
  cardHi: string;
  line: string;
  text: string;
  dim: string;
  mute: string;
  accent: string;
  ok: string;
  warn: string;
  bad: string;
}

export interface Background {
  /** File in the assets folder, or a full URL. */
  image?: string;
  fit?: 'cover' | 'contain' | 'stretch' | 'tile';
  /** 0–1: how much the image is darkened so text stays readable. */
  dim?: number;
  /** Blur strength, 0 = sharp. */
  blur?: number;
  /** CSS gradient or colour drawn instead of / under the image. */
  fill?: string;
}

export interface CardLook {
  /** 0–1: see-through cards let the wallpaper show. */
  opacity?: number;
  /** Frosted glass behind see-through cards. */
  blur?: number;
  /** Corner radius, 0 = square. */
  radius?: number;
  border?: boolean;
  /** Soft highlight and shadow that lift the cards off the background. */
  depth?: boolean;
}

export interface FontLook {
  family?: string;
  /** Font file in the assets folder (.ttf, .otf, .woff, .woff2). */
  file?: string;
  /** Global font scale multiplier (0.75–1.5, default 1). */
  scale?: number;
}

export type Corners = 'plain' | 'cut' | 'brackets';
export type Overlay = 'none' | 'scanlines' | 'crt' | 'halftone' | 'grain';
export type Labels = 'plain' | 'slashes' | 'brackets' | 'dashes' | 'prompt';
export type SceneKind = 'none' | 'kanji' | 'hud' | 'tube' | 'sakura' | 'speedlines' | 'twilight' | 'hazard' | 'retrowave';

export const cornerKinds: Corners[] = ['plain', 'cut', 'brackets'];
export const overlayKinds: Overlay[] = ['none', 'scanlines', 'crt', 'halftone', 'grain'];
export const labelKinds: Labels[] = ['plain', 'slashes', 'brackets', 'dashes', 'prompt'];
export const sceneKinds: SceneKind[] = ['none', 'kanji', 'hud', 'tube', 'hazard', 'retrowave', 'sakura', 'speedlines', 'twilight'];

/** What gives a theme its character beyond colours: a console, a comic page, a tube screen. */
export interface Fx {
  /** Card corners: plain, chamfered, or marked with brackets. */
  corners?: Corners;
  /** Thick outlines with a hard shadow, like the panels of a comic. */
  ink?: boolean;
  /** 0–1: text glows like on a tube screen. */
  glow?: number;
  /** Drawn over the whole screen. */
  overlay?: Overlay;
  /** How the small headings of widgets are written. */
  labels?: Labels;
  /** A drawing behind the widgets. */
  scene?: SceneKind;
  /** Whether the scene moves (falling petals, a shooting star). */
  motion?: boolean;
}

export interface ThemeDef {
  /** Built-in theme or one of the user's own (`themes` in config.json). */
  preset?: string;
  colors?: Partial<Colors>;
  background?: Background | string | null;
  card?: CardLook;
  font?: FontLook;
  /** Space between widgets. */
  gap?: number;
  fx?: Fx;
}

/** A theme is given by name or spelled out. */
export type ThemeInput = ThemeDef | string | null | undefined;

/** Per-widget look (`style` on a widget in config.json). */
export interface WidgetStyle {
  accent?: string;
  text?: string;
  background?: string;
  opacity?: number;
  radius?: number;
  border?: boolean;
  /** Per-widget font scale multiplier (0.75–1.5). Overrides theme.font.scale. */
  fontScale?: number;
  /** Per-widget button/control scale multiplier (0.75–1.6). */
  buttonScale?: number;
}

export interface Theme {
  colors: Colors;
  background: Background | null;
  card: Required<CardLook>;
  font: FontLook;
  gap: number;
  fx: Required<Fx>;
}

const midnight: Theme = {
  colors: {
    bg: '#000000',
    card: '#1c1c1e',
    cardHi: '#2c2c2e',
    line: '#ffffff17',
    text: '#f5f5f7',
    dim: '#a1a1a8',
    mute: '#6e6e76',
    accent: '#0a84ff',
    ok: '#30d158',
    warn: '#ff9f0a',
    bad: '#ff453a',
  },
  background: null,
  card: { opacity: 1, blur: 0, radius: 4.2, border: true, depth: true },
  font: {},
  gap: 2,
  fx: { corners: 'plain', ink: false, glow: 0, overlay: 'none', labels: 'plain', scene: 'none', motion: true },
};

const MONO = "'Cascadia Mono', 'JetBrains Mono', 'Roboto Mono', Consolas, monospace";
const NARROW = "Bahnschrift, 'DIN Alternate', 'Roboto Condensed', sans-serif-condensed, 'Arial Narrow', sans-serif";

/** Built-in themes, as differences from `midnight`. */
export const presets: Record<string, ThemeDef> = {
  studio: {
    colors: {
      bg: '#060910',
      card: '#0f1522',
      cardHi: '#182236',
      line: '#94a3b826',
      text: '#f8fafc',
      dim: '#94a3b8',
      mute: '#5b6b82',
      accent: '#38bdf8',
      ok: '#34d399',
      warn: '#fbbf24',
      bad: '#f87171',
    },
    background: {
      fill: 'radial-gradient(ellipse at 15% 10%, rgba(56, 189, 248, 0.14) 0%, transparent 48%), radial-gradient(ellipse at 85% 90%, rgba(99, 102, 241, 0.14) 0%, transparent 52%), #060910',
    },
    card: { opacity: 0.88, blur: 1.8, radius: 3.6, border: true, depth: true },
    gap: 1.9,
  },
  nookdeck: {
    colors: {
      bg: '#08080a',
      card: '#111114',
      cardHi: '#1c1c21',
      line: '#ffffff14',
      text: '#f5f5f7',
      dim: '#8e8e98',
      mute: '#5a5a64',
      accent: '#38bdf8',
      ok: '#34d399',
      warn: '#f59e0b',
      bad: '#f87171',
    },
    card: { opacity: 1, blur: 0, radius: 3.4, border: true, depth: false },
    gap: 1.8,
  },
  ultimate: {
    colors: {
      bg: '#000000',
      card: '#0b0e17',
      cardHi: '#151b2c',
      line: '#38bdf838',
      text: '#f8fafc',
      dim: '#94a3b8',
      mute: '#64748b',
      accent: '#00e5ff',
      ok: '#22c55e',
      warn: '#f59e0b',
      bad: '#ef4444',
    },
    background: {
      fill: 'radial-gradient(circle at 18% 15%, rgba(0, 229, 255, 0.14) 0%, transparent 45%), radial-gradient(circle at 82% 80%, rgba(139, 92, 246, 0.16) 0%, transparent 50%), #000000',
    },
    card: { opacity: 0.72, blur: 2.6, radius: 4.0, border: true, depth: true },
    gap: 2,
    fx: { glow: 0.18 },
  },
  amoled: {
    colors: {
      bg: '#000000',
      card: '#08090d',
      cardHi: '#12151e',
      line: '#22d3ee30',
      text: '#ffffff',
      dim: '#a1a1aa',
      mute: '#52525b',
      accent: '#22d3ee',
      ok: '#34d399',
      warn: '#fbbf24',
      bad: '#f87171',
    },
    card: { opacity: 0.92, blur: 1.4, radius: 3.8, border: true, depth: true },
    gap: 2,
  },
  'windows-dark': {
    colors: {
      bg: '#101216',
      card: '#1c1f26',
      cardHi: '#272b35',
      line: '#ffffff1c',
      text: '#f3f4f6',
      dim: '#9ca3af',
      mute: '#6b7280',
      accent: '#60cdff',
      ok: '#6ccb5f',
      warn: '#fce100',
      bad: '#ff99a4',
    },
    card: { opacity: 0.85, blur: 2.2, radius: 2.8, border: true, depth: true },
    gap: 1.8,
  },
  'rgb-gaming': {
    colors: {
      bg: '#05030a',
      card: '#110a1e',
      cardHi: '#1e1233',
      line: '#ff2a8555',
      text: '#ffffff',
      dim: '#c4b5fd',
      mute: '#7c3aed',
      accent: '#00f5d4',
      ok: '#00f5d4',
      warn: '#ffbe0b',
      bad: '#ff006e',
    },
    background: {
      fill: 'linear-gradient(135deg, #090414 0%, #150826 50%, #05131f 100%)',
    },
    card: { opacity: 0.74, blur: 2.2, radius: 3.4, border: true, depth: true },
    gap: 2,
    fx: { glow: 0.35 },
  },
  minimal: {
    colors: {
      bg: '#09090b',
      card: '#131316',
      cardHi: '#1c1c21',
      line: '#ffffff14',
      text: '#fafafa',
      dim: '#a1a1aa',
      mute: '#52525b',
      accent: '#e4e4e7',
      ok: '#4ade80',
      warn: '#facc15',
      bad: '#f87171',
    },
    card: { opacity: 1, blur: 0, radius: 2.6, border: true, depth: false },
    gap: 1.8,
  },
  midnight: {},
  graphite: {
    colors: { bg: '#101113', card: '#1a1c1f', cardHi: '#25282c', line: '#30343a', text: '#eceef0', dim: '#a3a8b0', mute: '#6c727b', accent: '#7cb7ff' },
  },
  ocean: {
    colors: { bg: '#04111c', card: '#0a1f30', cardHi: '#123049', line: '#1b3f5c', text: '#e6f3fb', dim: '#93b4c8', mute: '#5d7f95', accent: '#38c6f4', ok: '#4fe0c0' },
  },
  forest: {
    colors: { bg: '#060d08', card: '#0f1b12', cardHi: '#18291c', line: '#243a29', text: '#ecf3e6', dim: '#a3b59b', mute: '#6b7d65', accent: '#8fd15a', ok: '#8fd15a' },
  },
  sunset: {
    colors: { bg: '#140a12', card: '#22111d', cardHi: '#33192a', line: '#47233a', text: '#fbeee6', dim: '#c9a79f', mute: '#8c6c6c', accent: '#ff8a5c', warn: '#ffc857' },
    background: { fill: 'linear-gradient(135deg, #2a0f2e 0%, #5b1d3a 55%, #b5482f 100%)' },
    card: { opacity: 0.6, blur: 2 },
  },
  rose: {
    colors: { bg: '#12080d', card: '#1f1017', cardHi: '#2e1823', line: '#412233', text: '#fbe9f0', dim: '#c79fb0', mute: '#8a6676', accent: '#ff6fa3' },
  },
  paper: {
    colors: { bg: '#f1eee6', card: '#fbfaf6', cardHi: '#e9e5da', line: '#d9d4c7', text: '#1d1c19', dim: '#5f5c54', mute: '#8f8b80', accent: '#5a48d6', ok: '#1f9d74', warn: '#c57a0c', bad: '#d1413b' },
  },
  terminal: {
    colors: { bg: '#000000', card: '#030a04', cardHi: '#0a1c0d', line: '#14491c', text: '#4dff6a', dim: '#2fc04a', mute: '#1c7a2e', accent: '#4dff6a', ok: '#4dff6a', warn: '#e6ff4d', bad: '#ff5a4d' },
    card: { radius: 0.4, depth: false },
    font: { family: "'Cascadia Mono', 'Roboto Mono', Consolas, monospace" },
  },
  neon: {
    colors: { bg: '#07030f', card: '#120a22', cardHi: '#1d1136', line: '#3a1f6b', text: '#f3eaff', dim: '#b9a3e0', mute: '#7a66a8', accent: '#ff3df2', ok: '#2ff3e0', warn: '#ffe14d', bad: '#ff4d6d' },
  },
  // The security looks: a console in an operations room. Square cards, a
  // monospaced face and a faint grid behind see-through panels.
  cyber: {
    colors: { bg: '#02070d', card: '#06131f', cardHi: '#0c2233', line: '#00e5ff38', text: '#d8f6ff', dim: '#7fb6c9', mute: '#48728a', accent: '#00e5ff', ok: '#00ff9c', warn: '#ffd000', bad: '#ff2a6d' },
    background: {
      fill: 'linear-gradient(#00e5ff12 1px, transparent 1px) 0 0 / 7vmin 7vmin, linear-gradient(90deg, #00e5ff12 1px, transparent 1px) 0 0 / 7vmin 7vmin, radial-gradient(ellipse at 50% 0%, #06304a 0%, #02070d 70%)',
    },
    card: { opacity: 0.78, blur: 1.2, radius: 0.6, depth: false },
    font: { family: "'Cascadia Mono', 'JetBrains Mono', 'Roboto Mono', Consolas, monospace" },
  },
  redteam: {
    colors: { bg: '#080000', card: '#140506', cardHi: '#260a0c', line: '#ff2a2a40', text: '#ffe1de', dim: '#d08e8a', mute: '#8a4d4b', accent: '#ff2a2a', ok: '#ffb000', warn: '#ffb000', bad: '#ff2a2a' },
    background: {
      fill: 'repeating-linear-gradient(0deg, #ff2a2a0d 0 1px, transparent 1px 0.9vmin), radial-gradient(ellipse at 50% 100%, #3a0508 0%, #080000 70%)',
    },
    card: { opacity: 0.8, blur: 1, radius: 0.6, depth: false },
    font: { family: "'Cascadia Mono', 'JetBrains Mono', 'Roboto Mono', Consolas, monospace" },
  },
  blueteam: {
    colors: { bg: '#030816', card: '#081328', cardHi: '#102042', line: '#3d7bff40', text: '#e2ecff', dim: '#93a9d6', mute: '#566a99', accent: '#3d7bff', ok: '#2fe6a7', warn: '#ffc53d', bad: '#ff4d6d' },
    background: {
      fill: 'radial-gradient(#3d7bff26 1px, transparent 1.4px) 0 0 / 5vmin 5vmin, linear-gradient(160deg, #06173a 0%, #030816 60%)',
    },
    card: { opacity: 0.8, blur: 1.2, radius: 1, depth: false },
    font: { family: "'Cascadia Mono', 'JetBrains Mono', 'Roboto Mono', Consolas, monospace" },
  },
  // A red terminal on black: chamfered panels, scan lines, headings between
  // dashes and tall katakana behind the glass.
  cyberpunk: {
    colors: { bg: '#040001', card: '#0c0204', cardHi: '#1d060a', line: '#ff1f3d', text: '#ff4d62', dim: '#cf2f43', mute: '#86202d', accent: '#ff1f3d', ok: '#00f0ff', warn: '#fcee0a', bad: '#ff4fd8' },
    background: { fill: 'radial-gradient(ellipse at 50% 120%, #3a050c 0%, #040001 65%)' },
    card: { opacity: 0.72, blur: 0, radius: 0.3, depth: false },
    font: { family: MONO },
    fx: { corners: 'cut', glow: 0.35, overlay: 'scanlines', labels: 'dashes', scene: 'kanji' },
  },
  // White on black, like the type sheet of a technical poster.
  hud: {
    colors: { bg: '#000000', card: '#050505', cardHi: '#161616', line: '#ffffff3d', text: '#ffffff', dim: '#b8b8b8', mute: '#737373', accent: '#ffffff', ok: '#c8ff00', warn: '#ffb000', bad: '#ff3b30' },
    card: { opacity: 0.8, blur: 0, radius: 0, depth: false },
    font: { family: NARROW },
    fx: { corners: 'brackets', overlay: 'grain', labels: 'slashes', scene: 'hud' },
  },
  // A green tube screen showing a menu.
  crt: {
    colors: { bg: '#020a02', card: '#041204', cardHi: '#0b260a', line: '#7dff4f59', text: '#7dff4f', dim: '#52c436', mute: '#2f7d20', accent: '#7dff4f', ok: '#7dff4f', warn: '#e8ff5a', bad: '#ff6a4d' },
    card: { opacity: 0.6, blur: 0, radius: 0.4, depth: false },
    font: { family: MONO },
    fx: { glow: 0.6, overlay: 'crt', labels: 'dashes', scene: 'tube' },
  },
  // A cockpit: violet armour, acid green read-outs and hazard stripes.
  mecha: {
    colors: { bg: '#0d0718', card: '#170d2b', cardHi: '#261542', line: '#9bff3c80', text: '#eaffd9', dim: '#b9a0dc', mute: '#77599f', accent: '#9bff3c', ok: '#9bff3c', warn: '#ff8a1f', bad: '#ff3b3b' },
    background: { fill: 'radial-gradient(ellipse at 50% 0%, #3a1a66 0%, #0d0718 70%)' },
    card: { opacity: 0.8, blur: 0, radius: 0.4, depth: false },
    font: { family: NARROW },
    fx: { corners: 'cut', labels: 'brackets', scene: 'hazard' },
  },
  // Anime looks. Cherry blossom: a pale spring sky with petals coming down.
  sakura: {
    colors: { bg: '#ffe9f1', card: '#ffffff', cardHi: '#ffdbe8', line: '#f3a9c466', text: '#5b2a3f', dim: '#96566f', mute: '#bd8ca1', accent: '#ff5c9a', ok: '#2fae82', warn: '#e8932a', bad: '#e5484d' },
    background: { fill: 'linear-gradient(180deg, #ffc9dd 0%, #ffe6ee 50%, #dcebff 100%)' },
    card: { opacity: 0.6, blur: 1.2, radius: 4.6 },
    fx: { scene: 'sakura' },
  },
  // A comic page: paper, ink outlines, screen tone and speed lines.
  manga: {
    colors: { bg: '#f4f1ea', card: '#ffffff', cardHi: '#e7e3d9', line: '#111111', text: '#111111', dim: '#454545', mute: '#8a8a8a', accent: '#e60012', ok: '#16915a', warn: '#d98200', bad: '#e60012' },
    card: { radius: 0.9, depth: false },
    gap: 2.6,
    fx: { ink: true, overlay: 'halftone', scene: 'speedlines' },
  },
  // The sky after sunset over a town, the way background paintings do it.
  twilight: {
    colors: { bg: '#0b0a2a', card: '#1a1446', cardHi: '#2a1f66', line: '#ffffff26', text: '#fff4fb', dim: '#d8c6f0', mute: '#9d8bcb', accent: '#ff8ec7', ok: '#7ff0d0', warn: '#ffd27a', bad: '#ff7a9a' },
    background: { fill: 'linear-gradient(180deg, #120e3a 0%, #3b1f73 36%, #b0468f 66%, #ff9a6b 100%)' },
    card: { opacity: 0.46, blur: 2, radius: 4.2 },
    fx: { scene: 'twilight' },
  },
  // City pop: a striped sun over a glowing grid.
  citypop: {
    colors: { bg: '#12062b', card: '#1e0d45', cardHi: '#2e1563', line: '#ff5fd266', text: '#fff0ff', dim: '#d4b3f0', mute: '#9273c2', accent: '#ff5fd2', ok: '#35e0e6', warn: '#ffd166', bad: '#ff5f7a' },
    background: { fill: 'linear-gradient(180deg, #12062b 0%, #3a1065 50%, #8a2380 62%, #12062b 62.2%, #12062b 100%)' },
    card: { opacity: 0.55, blur: 1.6, radius: 2.2, depth: false },
    fx: { glow: 0.3, scene: 'retrowave' },
  },
  // Cozy pastel looks to go with the key packs of the same names. A few soft
  // dots in the wallpaper stand in for sparkles.
  cotton: {
    colors: { bg: '#2a1724', card: '#3a2132', cardHi: '#4a2b40', line: '#ffffff1f', text: '#fff2f8', dim: '#e8bcd3', mute: '#b48aa0', accent: '#f48fbf', ok: '#8fe3b0', warn: '#ffd27a', bad: '#ff7a8f' },
    background: { fill: 'radial-gradient(circle at 18% 22%, #ffffff40 0 0.25vmin, transparent 0.4vmin), radial-gradient(circle at 78% 14%, #ffffff33 0 0.2vmin, transparent 0.35vmin), radial-gradient(circle at 64% 70%, #ffffff2b 0 0.2vmin, transparent 0.35vmin), linear-gradient(160deg, #f3a6c8 0%, #b86b9e 45%, #5a2f58 100%)' },
    card: { opacity: 0.55, blur: 2, radius: 4.6 },
  },
  lavender: {
    colors: { bg: '#1b1730', card: '#262042', cardHi: '#322a56', line: '#ffffff1f', text: '#f3efff', dim: '#c9bdf2', mute: '#9488c2', accent: '#a996ff', ok: '#8fe3c7', warn: '#ffd27a', bad: '#ff8aa0' },
    background: { fill: 'radial-gradient(circle at 22% 30%, #ffffff3d 0 0.25vmin, transparent 0.4vmin), radial-gradient(circle at 82% 20%, #ffffff33 0 0.2vmin, transparent 0.35vmin), radial-gradient(circle at 48% 80%, #ffffff2b 0 0.2vmin, transparent 0.35vmin), linear-gradient(165deg, #b9a8f0 0%, #6f5fb8 50%, #2a2350 100%)' },
    card: { opacity: 0.55, blur: 2, radius: 4.6 },
  },
  sage: {
    colors: { bg: '#141c14', card: '#1f2a1d', cardHi: '#2a3827', line: '#ffffff1c', text: '#f0f6e9', dim: '#bfd2ae', mute: '#8aa07a', accent: '#9ccb7a', ok: '#9ccb7a', warn: '#f1cf72', bad: '#ff8a7a' },
    background: { fill: 'linear-gradient(170deg, #b9d39d 0%, #5f7f4c 50%, #223020 100%)' },
    card: { opacity: 0.6, blur: 2, radius: 4.6 },
  },
  peach: {
    colors: { bg: '#2a1812', card: '#3a231b', cardHi: '#4a2e24', line: '#ffffff1f', text: '#fff3ec', dim: '#f3c6b2', mute: '#c3927e', accent: '#ff9b73', ok: '#9be3b4', warn: '#ffd27a', bad: '#ff7a7a' },
    background: { fill: 'linear-gradient(160deg, #ffd2bb 0%, #f08f6e 45%, #6e3428 100%)' },
    card: { opacity: 0.55, blur: 2, radius: 4.6 },
  },
  nightsky: {
    colors: { bg: '#070a1f', card: '#10163a', cardHi: '#1a2250', line: '#ffffff1a', text: '#eef1ff', dim: '#aeb6e6', mute: '#6f78ad', accent: '#8fa2ff', ok: '#7fe3c0', warn: '#ffd76e', bad: '#ff7f9a' },
    background: { fill: 'radial-gradient(circle at 12% 18%, #ffffffaa 0 0.18vmin, transparent 0.3vmin), radial-gradient(circle at 34% 8%, #ffffff88 0 0.14vmin, transparent 0.25vmin), radial-gradient(circle at 70% 26%, #ffffffaa 0 0.2vmin, transparent 0.32vmin), radial-gradient(circle at 88% 12%, #ffffff77 0 0.14vmin, transparent 0.25vmin), radial-gradient(circle at 56% 60%, #ffffff66 0 0.14vmin, transparent 0.25vmin), radial-gradient(circle at 22% 78%, #ffffff77 0 0.16vmin, transparent 0.28vmin), radial-gradient(ellipse at 70% 110%, #3b2f7a 0%, transparent 60%), linear-gradient(180deg, #050816 0%, #141a4a 100%)' },
    card: { opacity: 0.6, blur: 1.6, radius: 4.2 },
  },
  candy: {
    colors: { bg: '#1c1430', card: '#2a1f45', cardHi: '#382a5c', line: '#ffffff22', text: '#ffffff', dim: '#d9cff7', mute: '#a597cf', accent: '#ff7eb6', ok: '#5ee6a0', warn: '#ffc94d', bad: '#ff6b81' },
    background: { fill: 'linear-gradient(135deg, #ff9ecf 0%, #a98bff 35%, #55c8ff 70%, #5ee6a0 100%)' },
    card: { opacity: 0.5, blur: 2.5, radius: 5.2 },
  },
  mono: {
    colors: { bg: '#0c0c0d', card: '#161617', cardHi: '#222224', line: '#ffffff14', text: '#f2f2f2', dim: '#a8a8a8', mute: '#6a6a6a', accent: '#f2f2f2', ok: '#d8d8d8', warn: '#bdbdbd', bad: '#ff5a5a' },
    card: { radius: 2.4, depth: false },
  },
  coffee: {
    colors: { bg: '#1a120c', card: '#261a12', cardHi: '#33241a', line: '#ffffff1a', text: '#f7ece0', dim: '#d6bea2', mute: '#9c8167', accent: '#d9a46a', ok: '#a9d48a', warn: '#f2c46b', bad: '#f07a62' },
    background: { fill: 'linear-gradient(160deg, #6f4a2f 0%, #2b1b10 100%)' },
    card: { opacity: 0.75, blur: 1.2 },
  },
  luxe: {
    colors: { bg: '#0d0b07', card: '#17130b', cardHi: '#221b10', line: '#e9c46a33', text: '#f6ecd2', dim: '#cdb88a', mute: '#8c7a52', accent: '#e9c46a', ok: '#b7d48a', warn: '#e9c46a', bad: '#e57a5a' },
    background: { fill: 'radial-gradient(ellipse at 50% -10%, #3a2e14 0%, #0d0b07 65%)' },
    card: { radius: 2.4, depth: false },
    font: { family: "Georgia, 'Times New Roman', serif" },
  },
  glass: {
    background: { fill: 'linear-gradient(140deg, #1b2a4a 0%, #3b2a5c 50%, #16404a 100%)' },
    card: { opacity: 0.45, blur: 2.5, radius: 3.4 },
    colors: { card: '#20222b', cardHi: '#3a3d4a', line: '#ffffff26' },
  },
};

export const presetNames = Object.keys(presets);

/** The built-in themes sorted for a gallery. */
export const presetGroups: [group: string, names: string[]][] = [
  ['basic', ['studio', 'nookdeck', 'midnight', 'graphite', 'mono', 'glass', 'paper', 'ocean', 'forest', 'sunset', 'rose', 'coffee', 'luxe']],
  ['cyber', ['cyberpunk', 'hud', 'crt', 'mecha', 'terminal', 'neon', 'cyber', 'redteam', 'blueteam']],
  ['anime', ['sakura', 'manga', 'twilight', 'citypop']],
  ['cozy', ['cotton', 'lavender', 'sage', 'peach', 'nightsky', 'candy']],
];

/** Colours that can be written by name wherever a colour is expected. */
export const palette: Record<string, string> = {
  red: '#ff453a',
  orange: '#ff9f0a',
  yellow: '#ffd60a',
  green: '#30d158',
  mint: '#63e6e2',
  teal: '#40c8e0',
  cyan: '#64d2ff',
  blue: '#0a84ff',
  indigo: '#5e5ce6',
  purple: '#bf5af2',
  pink: '#ff375f',
  brown: '#ac8e68',
  gray: '#8e8e93',
  graphite: '#48484a',
  white: '#ffffff',
  black: '#000000',
};

/** A palette name or any CSS colour. */
export function color(value: string | undefined): string | undefined {
  return value ? (palette[value.toLowerCase()] ?? value) : undefined;
}

function normalizeBackground(bg: Background | string | null | undefined): Background | null | undefined {
  if (bg === undefined) return undefined;
  if (bg === null || bg === '') return null;
  return typeof bg === 'string' ? { image: bg } : bg;
}

/**
 * Applies `input` on top of `base`. Named themes are looked up among the
 * user's own first, then the built-in ones; a theme may itself build on a
 * preset.
 */
export function applyTheme(base: Theme, input: ThemeInput, own: Record<string, ThemeDef> = {}, depth = 0): Theme {
  if (!input || depth > 8) return base;
  if (typeof input === 'string') {
    const named = own[input] ?? presets[input];
    return named ? applyTheme(base, named, own, depth + 1) : base;
  }
  let out = base;
  if (input.preset) {
    // A user theme may reuse the name of the built-in one it builds on.
    const mine = own[input.preset];
    const named = mine && mine !== input ? mine : presets[input.preset];
    if (named) out = applyTheme(out, named, own, depth + 1);
  }
  const bg = normalizeBackground(input.background);
  return {
    colors: { ...out.colors, ...input.colors },
    background: bg === undefined ? out.background : bg,
    card: { ...out.card, ...input.card },
    font: { ...out.font, ...input.font },
    gap: input.gap ?? out.gap,
    fx: { ...out.fx, ...input.fx },
  };
}

export function resolveTheme(input: ThemeInput, own?: Record<string, ThemeDef>): Theme {
  return applyTheme(midnight, input, own ?? {});
}

/** `#rgb`, `#rrggbb` or `#rrggbbaa` with the given opacity; other notations pass through. */
export function withOpacity(color: string, opacity: number): string {
  if (opacity >= 1) return color;
  const hex = /^#([0-9a-f]{3,8})$/i.exec(color.trim())?.[1];
  if (!hex || (hex.length !== 3 && hex.length !== 6 && hex.length !== 8)) return color;
  const full = hex.length === 3 ? hex.replace(/./g, '$&$&') : hex;
  const n = (i: number) => parseInt(full.slice(i, i + 2), 16);
  const own = full.length === 8 ? n(6) / 255 : 1;
  return `rgba(${n(0)},${n(2)},${n(4)},${(Math.max(0, opacity) * own).toFixed(3)})`;
}

/** Where a file from the assets folder (or a full URL) is fetched from. */
export function assetUrl(file: string): string {
  if (/^(https?:|data:|\/)/i.test(file)) return file;
  return '/user/' + file.split(/[\\/]/).map(encodeURIComponent).join('/');
}

export const CUSTOM_FONT = 'StreamPhoneCustom';

function fontFamily(font: FontLook): string | null {
  const parts = [font.file ? `'${CUSTOM_FONT}'` : null, font.family || null].filter(Boolean);
  return parts.length ? `${parts.join(', ')}, system-ui, sans-serif` : null;
}

function clampFontScale(scale: number | undefined): number | undefined {
  if (scale === undefined || !Number.isFinite(scale)) return undefined;
  return Math.round(Math.min(1.5, Math.max(0.75, scale)) * 100) / 100;
}

function clampButtonScale(scale: number | undefined): number | undefined {
  if (scale === undefined || !Number.isFinite(scale)) return undefined;
  return Math.round(Math.min(1.6, Math.max(0.75, scale)) * 100) / 100;
}

/** The theme as CSS variables (inline style of the element it applies to). */
export function themeVars(theme: Theme): string {
  const { colors: c, card } = theme;
  const vars: Record<string, string> = {
    '--bg': c.bg,
    '--card': withOpacity(c.card, card.opacity),
    '--card-hi': withOpacity(c.cardHi, Math.min(1, card.opacity + 0.15)),
    '--line': card.border ? c.line : 'transparent',
    '--text': c.text,
    '--dim': c.dim,
    '--mute': c.mute,
    '--accent': c.accent,
    '--ok': c.ok,
    '--warn': c.warn,
    '--bad': c.bad,
    '--radius': `${card.radius}vmin`,
    '--gap': `${theme.gap}vmin`,
    '--card-blur': card.blur > 0 && card.opacity < 1 ? `blur(${card.blur}vmin)` : 'none',
    '--font-scale': String(clampFontScale(theme.font.scale) ?? 1),
    '--btn-scale': '1',
  };
  // Always both, so a page with its own theme does not inherit the flat or
  // the lifted look of the theme around it.
  vars['--sheen'] = card.depth ? SHEEN : 'none';
  vars['--shadow'] = card.depth ? SHADOW : 'none';
  const family = fontFamily(theme.font);
  if (family) vars['--font'] = family;
  Object.assign(vars, fxVars(theme));
  return toStyle(vars);
}

// Soft light from above and a shadow below give the cards depth.
const SHEEN = 'linear-gradient(180deg, rgba(255,255,255,0.07) 0%, rgba(255,255,255,0) 55%)';
const SHADOW = 'inset 0 1px 0 rgba(255,255,255,0.07), 0 1.2vmin 3.5vmin rgba(0,0,0,0.35)';

const LABELS: Record<Labels, [before: string, after: string]> = {
  plain: ['', ''],
  slashes: ['// ', ''],
  brackets: ['[ ', ' ]'],
  dashes: ['-- ', ' --'],
  prompt: ['> ', '_'],
};

/**
 * The effects as CSS variables. Every one of them is always set, so a page
 * with its own theme does not inherit the effects of the theme around it.
 */
function fxVars(theme: Theme): Record<string, string> {
  const { fx, colors: c, card } = theme;
  const vars: Record<string, string> = {};
  const edge = card.border ? c.line : 'transparent';
  if (fx.corners === 'cut') {
    const cut = 'var(--cut)';
    const stop = `calc(${cut} * 0.7071 + 1.5px)`;
    vars['--cut'] = '2.6vmin';
    vars['--card-clip'] = `polygon(${cut} 0, 100% 0, 100% calc(100% - ${cut}), calc(100% - ${cut}) 100%, 0 100%, 0 ${cut})`;
    vars['--edges'] = `linear-gradient(135deg, ${edge} ${stop}, transparent ${stop}), linear-gradient(315deg, ${edge} ${stop}, transparent ${stop})`;
  } else if (fx.corners === 'brackets') {
    const paint = `linear-gradient(${c.accent}, ${c.accent})`;
    const long = '2.8vmin';
    const thick = '0.4vmin';
    vars['--card-clip'] = 'none';
    vars['--edges'] = ['left top', 'right top', 'left bottom', 'right bottom']
      .flatMap((at) => [`${paint} ${at} / ${long} ${thick} no-repeat`, `${paint} ${at} / ${thick} ${long} no-repeat`])
      .join(', ');
  } else {
    vars['--card-clip'] = 'none';
    vars['--edges'] = 'none';
  }
  if (fx.ink) {
    vars['--line-w'] = '0.5vmin';
    vars['--sheen'] = 'none';
    vars['--shadow'] = `0.9vmin 0.9vmin 0 ${edge}`;
  } else {
    vars['--line-w'] = '1px';
  }
  const glow = Math.min(1, Math.max(0, fx.glow));
  vars['--glow'] = glow > 0 ? `0 0 ${(glow * 2.2).toFixed(2)}vmin` : 'none';
  vars['--glow-f'] = glow > 0 ? `drop-shadow(0 0 ${(glow * 1.4).toFixed(2)}vmin currentColor)` : 'none';
  const [before, after] = LABELS[fx.labels] ?? LABELS.plain;
  vars['--label-pre'] = `'${before}'`;
  vars['--label-post'] = `'${after}'`;
  return vars;
}

/** One widget's overrides on top of the theme around it. */
export function widgetVars(theme: Theme, style: WidgetStyle | undefined): string {
  if (!style) return '';
  const vars: Record<string, string> = {};
  const accent = color(style.accent);
  const text = color(style.text);
  if (accent) vars['--accent'] = accent;
  if (text) vars['--text'] = text;
  if (style.background !== undefined || style.opacity !== undefined) {
    const opacity = style.opacity ?? theme.card.opacity;
    vars['--card'] = withOpacity(color(style.background) ?? theme.colors.card, opacity);
    if (opacity >= 1) vars['--card-blur'] = 'none';
  }
  if (style.radius !== undefined) vars['--radius'] = `${style.radius}vmin`;
  if (style.border !== undefined) vars['--line'] = style.border ? theme.colors.line : 'transparent';
  const fontScale = clampFontScale(style.fontScale);
  if (fontScale !== undefined) vars['--font-scale'] = String(fontScale);
  const btnScale = clampButtonScale(style.buttonScale);
  if (btnScale !== undefined) vars['--btn-scale'] = String(btnScale);
  return toStyle(vars);
}

function toStyle(vars: Record<string, string>): string {
  return Object.keys(vars)
    .map((k) => `${k}:${vars[k]}`)
    .join(';');
}

let loadedFont = '';

/** Loads the theme's font file, once per file. */
export function loadFont(font: FontLook) {
  const file = font.file ?? '';
  if (file === loadedFont) return;
  loadedFont = file;
  if (!file || typeof FontFace === 'undefined') return;
  new FontFace(CUSTOM_FONT, `url("${assetUrl(file)}")`)
    .load()
    .then((face) => (document as any).fonts.add(face))
    .catch(() => {
      /* missing or broken file: the fallback font stays */
    });
}
