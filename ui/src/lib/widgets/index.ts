import type { Component } from 'svelte';
import type { WidgetDef } from '../types';
import Ai from './Ai.svelte';
import AiQuota from './AiQuota.svelte';
import AudioVisualizer from './AudioVisualizer.svelte';
import Battery from './Battery.svelte';
import Calendar from './Calendar.svelte';
import Clock from './Clock.svelte';
import Deck from './Deck.svelte';
import Discord from './Discord.svelte';
import FanSpeed from './FanSpeed.svelte';
import Latency from './Latency.svelte';
import Media from './Media.svelte';
import Models from './Models.svelte';
import Notifications from './Notifications.svelte';
import Notificator from './Notificator.svelte';
import OnAir from './OnAir.svelte';
import Processes from './Processes.svelte';
import QuickControls from './QuickControls.svelte';
import Soundboard from './Soundboard.svelte';
import System from './System.svelte';
import SystemMetrics from './SystemMetrics.svelte';
import Taskbar from './Taskbar.svelte';
import Timer from './Timer.svelte';
import Todo from './Todo.svelte';
import TopCpu from './TopCpu.svelte';
import TopRam from './TopRam.svelte';
import Uptime from './Uptime.svelte';
import Weather from './Weather.svelte';
import WifiSignal from './WifiSignal.svelte';

/** Widget registry: `type` in config.json → component. */
// Widgets get the page grid too; most ignore it.
export const widgets: Record<string, Component<{ def: WidgetDef; grid?: { cols: number; rows: number } }>> = {
  ai: Ai,
  'ai-quota': AiQuota,
  battery: Battery,
  calendar: Calendar,
  clock: Clock,
  controls: QuickControls,
  deck: Deck,
  discord: Discord,
  fans: FanSpeed,
  latency: Latency,
  media: Media,
  metrics: SystemMetrics,
  models: Models,
  notifications: Notifications,
  notificator: Notificator,
  onair: OnAir,
  processes: Processes,
  soundboard: Soundboard,
  system: System,
  taskbar: Taskbar,
  timer: Timer,
  todo: Todo,
  'top-cpu': TopCpu,
  'top-ram': TopRam,
  uptime: Uptime,
  visualizer: AudioVisualizer,
  weather: Weather,
  wifi: WifiSignal,
};
