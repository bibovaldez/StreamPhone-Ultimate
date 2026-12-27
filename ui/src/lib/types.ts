// Shapes shared with the agent (crates/agent/src/protocol.rs, config.rs).

import type { Background, ThemeDef, ThemeInput, WidgetStyle } from './theme';

export type Action =
  | { do: 'launch'; target: string; args?: string }
  | { do: 'app.close'; target: string }
  | { do: 'app.switch'; target: string }
  | { do: 'keys'; combo: string }
  | { do: 'macro'; steps: Action[]; delay_ms?: number }
  | { do: 'media.play_pause' }
  | { do: 'media.next' }
  | { do: 'media.prev' }
  | { do: 'media.select_session'; app: string }
  | { do: 'media.seek'; position_ms: number }
  | { do: 'audio.mute_toggle' }
  | { do: 'audio.mic_mute_toggle' }
  | { do: 'audio.set_volume'; level: number }
  | { do: 'audio.volume_up'; step?: number }
  | { do: 'audio.volume_down'; step?: number }
  | { do: 'system.lock' }
  | { do: 'system.sleep' }
  | { do: 'system.restart' }
  | { do: 'system.shutdown' }
  | { do: 'system.screenshot' }
  | { do: 'system.desktop_next' }
  | { do: 'system.desktop_prev' }
  | { do: 'system.wifi_toggle' }
  | { do: 'system.wifi_set'; enabled: boolean }
  | { do: 'system.bluetooth_toggle' }
  | { do: 'system.bluetooth_set'; enabled: boolean }
  | { do: 'system.dnd_toggle' }
  | { do: 'system.dnd_set'; enabled: boolean }
  | { do: 'display.off' }
  | { do: 'display.set_brightness'; level: number }
  | { do: 'notify.dismiss'; id: string }
  | { do: 'notify.mark_read'; id?: string }
  | { do: 'notify.clear' }
  | { do: 'timer.toggle'; focus?: number; rest?: number }
  | { do: 'timer.reset' }
  | { do: 'timer.skip' }
  | { do: 'todo.add'; text: string }
  | { do: 'todo.toggle'; id: number }
  | { do: 'todo.remove'; id: number }
  | { do: 'todo.clear_done' }
  | { do: 'process.kill'; name: string }
  | { do: 'process.switch'; name: string }
  | { do: 'window.focus'; hwnd: number }
  | { do: 'window.close'; hwnd: number }
  | { do: 'ai.decide'; request: number; allow: boolean }
  | { do: 'ai.focus'; id: string }
  | { do: 'ai.dismiss'; id: string }
  | { do: 'sound.play'; file?: string; preset?: string; volume?: number }
  | { do: 'sound.stop' }
  | { do: 'onair.toggle' }
  | { do: 'onair.set'; active: boolean; label?: string };

export interface DiscoveredApp {
  name: string;
  target: string;
  category: string;
}

/**
 * How a deck key is drawn: `icon` = coloured tile with a white glyph,
 * `glyph` = bare coloured icon, `tinted` = icon on a wash of its colour,
 * `filled` = the whole key in the colour.
 */
export type KeyLook = 'icon' | 'glyph' | 'tinted' | 'filled';

export interface DeckButton {
  label: string;
  icon?: string;
  /** Big text instead of an icon ("BRB", "1"…). */
  text?: string;
  /** Small line above the text or icon ("SCENE"). */
  caption?: string;
  /** Coloured status dot above the text or icon. */
  dot?: string;
  look?: KeyLook;
  /** Ornament drawn into the key (clouds, waves…); the deck's or pack's otherwise. */
  skin?: import('./deckstyle').Skin;
  frame?: import('./deckstyle').Frame;
  /** Colour of the icon and label, where the look uses one. */
  ink?: string;
  /** Colour of the icon. */
  color?: string;
  /** Colour of the button itself. */
  background?: string;
  labelColor?: string;
  /** Picture from the assets folder shown instead of the icon. */
  image?: string;
  /** Ask for confirmation before running this action (enforced for shutdown/restart). */
  confirm?: boolean;
  /** Optional nested folder of buttons opened as a sub-deck overlay. */
  folder?: DeckButton[];
  action: Action;
}

export interface FreeformRect {
  /** Percentages (0–100) of the page viewport when freeform mode is enabled. */
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface WidgetDef {
  id: string;
  type: string;
  x: number;
  y: number;
  w: number;
  h: number;
  /** Optional freeform coordinates (%) when page.layout === 'freeform'. */
  freeform?: FreeformRect;
  config?: Record<string, any>;
  style?: WidgetStyle;
}

export interface PageDef {
  id: string;
  name: string;
  /** Optional folder/category grouping for pages. */
  category?: string;
  /** `12x6` (default), `18x9`, `24x12`, or portrait `6x12` / `4x8`. */
  grid?: string;
  /** `grid` (default) or `freeform` positioning. */
  layout?: 'grid' | 'freeform';
  widgets: WidgetDef[];
  theme?: ThemeInput;
  background?: Background | string | null;
}

export interface ProfileDef {
  id: string;
  name: string;
  icon?: string;
  theme?: ThemeInput;
  pages: PageDef[];
}

export interface Config {
  port: number;
  openOnConnect: boolean;
  pages: PageDef[];
  /** Independent dashboard profiles (General PC, Gaming, Music, Streaming, etc.). */
  profiles?: ProfileDef[];
  activeProfile?: string;
  /** Real-time telemetry refresh interval in milliseconds (250–10000). */
  statsIntervalMs?: number;
  theme?: ThemeInput;
  /** The user's own named themes. */
  themes?: Record<string, ThemeDef>;
  /** Page indicator at the bottom edge. */
  dots?: boolean;
  /** Orientation behavior: 'auto' (responsive portrait & landscape), 'portrait', or 'landscape' (forced sideways). */
  orientation?: 'auto' | 'portrait' | 'landscape';
  /** NookDeck-style live top status bar (hostname, CPU%, RAM%, ON AIR). */
  statusBar?: boolean;
  night?: NightMode;
  /** Phones may connect over Wi-Fi after pairing. */
  wireless?: boolean;
  /** Looking for new versions on GitHub. `beta`: unset = automatic. */
  updates?: { check?: boolean; beta?: boolean };
  /** A language code, or "auto" (the default) for each device's own language. */
  language?: string;
}

/** Dims the dashboard at night, e.g. for a phone on the bedside table. */
export interface NightMode {
  enabled?: boolean;
  /** "HH:MM", default 22:00. */
  from?: string;
  /** "HH:MM", default 07:00. */
  to?: string;
  /** 0–1, how much darker. */
  dim?: number;
  /** Red-only light, easier on sleepy eyes. */
  red?: boolean;
  /** Id of the page to turn to when the night starts. */
  page?: string;
}

export interface AiSession {
  id: string;
  /** Which tool it belongs to: `claude`, `codex`… */
  source: string;
  project: string;
  /** Full working directory path, if reported. */
  cwd?: string;
  title: string;
  status: 'idle' | 'working' | 'waiting' | 'done';
  detail: string;
  updatedAt: number;
  /** A permission question the phone may answer. */
  request?: { id: number; tool: string; detail: string };
}

export interface DiscordMember {
  name: string;
  /** `offline` only comes from the user's own bot, for friends. */
  status: 'online' | 'idle' | 'dnd' | 'offline' | string;
  activity?: string;
  /** Voice channel they sit in. */
  voice?: string;
  muted: boolean;
  avatar?: string;
  /** Discord user id (from the bot): one person on two servers is shown once. */
  id?: string;
  /** Every name the person goes by, lower case. */
  handles?: string[];
}

export interface DiscordServer {
  id: string;
  name: string;
  online: number;
  members: DiscordMember[];
  problem?: 'disabled' | 'unknown' | 'offline';
}

export interface ModelServer {
  name: string;
  /** `lmstudio`, `ollama` or `openai` (anything OpenAI-compatible). */
  kind: string;
  online: boolean;
  models: { name: string; info: string }[];
  installed: number | null;
}

export interface AiSessions {
  sessions: AiSession[];
  finished: number;
  asked: number;
}

export interface TimerState {
  phase: 'focus' | 'break';
  running: boolean;
  remainingMs: number;
  totalMs: number;
  rounds: number;
  finished: number;
}

export interface TodoItem {
  id: number;
  text: string;
  done: boolean;
}

export interface ProcessRow {
  name: string;
  cpu: number;
  mem: number;
  count: number;
  killable: boolean;
}

export interface GpuStats {
  name: string;
  usagePct?: number | null;
  tempC?: number | null;
  powerW?: number | null;
  memUsedMb?: number | null;
  memTotalMb?: number | null;
}

export interface TelemetryHistory {
  cpu: number[];
  gpu: number[];
  ram: number[];
  netRx: number[];
  netTx: number[];
}

export interface DiskStats {
  name: string;
  mount: string;
  used: number;
  total: number;
}

export interface BatteryStats {
  percent: number;
  charging: boolean;
  acConnected: boolean;
  remainingSecs?: number | null;
}

export interface AudioSpectrum {
  bars: number[];
  wave: number[];
  peak: number;
  active: boolean;
}

export interface RunningWindow {
  hwnd: number;
  title: string;
  exe: string;
  appName: string;
  active: boolean;
  minimized: boolean;
}

export interface FanReading {
  name: string;
  rpm?: number | null;
  pct?: number | null;
  source: string;
}

export interface LatencyStats {
  host: string;
  pingMs?: number | null;
  minMs?: number | null;
  avgMs?: number | null;
  jitterMs?: number | null;
  lossPct: number;
  quality: string;
  online: boolean;
}

export interface WifiStats {
  connected: boolean;
  adapter?: string | null;
  ssid?: string | null;
  signalPct?: number | null;
  rxMbps?: number | null;
  txMbps?: number | null;
  radio?: string | null;
  channel?: string | null;
  state: string;
}

export interface PhoneNotification {
  id: number;
  title: string;
  body: string;
  level: 'info' | 'ok' | 'warn' | 'bad' | string;
  sound?: string | null;
  ts: number;
}

export interface SystemStats {
  cpu: number;
  cpuTempC?: number | null;
  memUsed: number;
  memTotal: number;
  memAvailable?: number;
  netRx: number;
  netTx: number;
  netConnected?: boolean;
  netName?: string | null;
  hostname?: string | null;
  netLatencyMs?: number | null;
  gpu?: GpuStats | null;
  disks?: DiskStats[];
  battery?: BatteryStats | null;
  uptimeSecs?: number;
  history?: TelemetryHistory;
}

export interface HourlyForecast {
  time: string;
  tempC: number;
  icon: string;
}

export interface WeatherStats {
  available: boolean;
  tempC?: number | null;
  feelsLikeC?: number | null;
  highC?: number | null;
  lowC?: number | null;
  condition: string;
  icon: string;
  city: string;
  hourly?: HourlyForecast[];
  updatedAt: number;
}

export interface OnAirState {
  active: boolean;
  manual: boolean;
  micInUse: boolean;
  camInUse: boolean;
  label: string;
  updatedAt: number;
}

export interface DesktopNotification {
  id: string;
  app: string;
  appId: string;
  category: 'messaging' | 'mail' | 'system' | 'app' | string;
  title: string;
  body: string;
  ts: number;
  read: boolean;
  source: 'windows' | 'push' | string;
}

export interface NotificationFeed {
  items: DesktopNotification[];
  unreadCount: number;
  listenerStatus: 'active' | 'fallback' | 'denied' | 'unavailable' | string;
  latestSeq: number;
  dndActive: boolean;
}

export interface SystemControlsState {
  wifiEnabled?: boolean | null;
  wifiAvailable: boolean;
  bluetoothEnabled?: boolean | null;
  bluetoothAvailable: boolean;
  dndEnabled?: boolean | null;
  brightnessPct?: number | null;
  audioMuted?: boolean | null;
  audioVolumePct?: number | null;
  micMuted?: boolean | null;
}

export interface MediaSessionInfo {
  app: string;
  name: string;
  title: string;
  playing: boolean;
  active: boolean;
}

export interface MediaNow {
  title: string;
  artist: string;
  album: string;
  app: string;
  appName?: string;
  status?: string;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  art: string | null;
  sessions?: MediaSessionInfo[];
}

export interface LyricLine {
  timeMs: number;
  text: string;
}

export interface MediaLyrics {
  trackKey: string;
  title: string;
  artist: string;
  synced: boolean;
  lines: LyricLine[];
  plain?: string | null;
  available: boolean;
}

export interface Volume {
  level: number;
  muted: boolean;
  micMuted?: boolean | null;
}
