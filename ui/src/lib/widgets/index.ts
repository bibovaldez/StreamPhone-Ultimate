import type { Component } from 'svelte';
import type { WidgetDef } from '../types';
import Ai from './Ai.svelte';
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
import Notificator from './Notificator.svelte';
import Processes from './Processes.svelte';
import System from './System.svelte';
import SystemMetrics from './SystemMetrics.svelte';
import Timer from './Timer.svelte';
import Todo from './Todo.svelte';
import TopCpu from './TopCpu.svelte';
import TopRam from './TopRam.svelte';
import Uptime from './Uptime.svelte';
import WifiSignal from './WifiSignal.svelte';

/** Widget registry: `type` in config.json → component. */
// Widgets get the page grid too; most ignore it.
export const widgets: Record<string, Component<{ def: WidgetDef; grid?: { cols: number; rows: number } }>> = {
  ai: Ai,
  battery: Battery,
  calendar: Calendar,
  clock: Clock,
  deck: Deck,
  discord: Discord,
  fans: FanSpeed,
  latency: Latency,
  media: Media,
  metrics: SystemMetrics,
  models: Models,
  notificator: Notificator,
  processes: Processes,
  system: System,
  timer: Timer,
  todo: Todo,
  'top-cpu': TopCpu,
  'top-ram': TopRam,
  uptime: Uptime,
  visualizer: AudioVisualizer,
  wifi: WifiSignal,
};
