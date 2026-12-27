import type { Config, PageDef, ProfileDef } from './types';

function clone<T>(v: T): T {
  return JSON.parse(JSON.stringify(v));
}

export const BUILTIN_PROFILES: ProfileDef[] = [
  {
    id: 'studio',
    name: 'StreamPhone Studio',
    icon: 'sparkles',
    theme: 'studio',
    pages: [
      {
        id: 'st-home',
        name: 'Home',
        category: 'Dashboards',
        widgets: [
          {
            id: 'st-clock',
            type: 'clock',
            x: 0,
            y: 0,
            w: 6,
            h: 4,
            config: {
              statusStrip: true,
              weather: true,
              hourlyWeather: true,
              showWorldClocks: true,
              worldClocks: [
                { label: 'NYC', tz: 'America/New_York' },
                { label: 'LDN', tz: 'Europe/London' },
                { label: 'TYO', tz: 'Asia/Tokyo' },
              ],
              seconds: true,
            },
          },
          {
            id: 'st-media',
            type: 'media',
            x: 6,
            y: 0,
            w: 6,
            h: 4,
            config: { variant: 'phonebox', showVisualizer: true, visualizerMode: 'bars', artBackground: true },
          },
          {
            id: 'st-metrics',
            type: 'metrics',
            x: 0,
            y: 4,
            w: 12,
            h: 2,
            config: { layout: 'row', sparklines: true, alerts: true },
          },
        ],
      },
      {
        id: 'st-controls',
        name: 'Quick Controls',
        category: 'Controls',
        widgets: [
          { id: 'st-onair', type: 'onair', x: 0, y: 0, w: 4, h: 3, config: { label: 'ON AIR' } },
          { id: 'st-ctrl', type: 'controls', x: 4, y: 0, w: 8, h: 3 },
          {
            id: 'st-deck',
            type: 'deck',
            x: 0,
            y: 3,
            w: 12,
            h: 3,
            config: {
              cols: 6,
              buttons: [
                { label: 'Chrome', icon: 'globe', color: 'cyan', action: { do: 'launch', target: 'chrome.exe' } },
                { label: 'VS Code', icon: 'code', color: 'blue', action: { do: 'launch', target: '%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe' } },
                { label: 'Discord', icon: 'message', color: 'indigo', action: { do: 'launch', target: 'discord:' } },
                { label: 'Spotify', icon: 'music', color: 'green', action: { do: 'launch', target: 'spotify:' } },
                { label: 'OBS', icon: 'video', color: 'pink', action: { do: 'launch', target: 'obs64.exe' } },
                { label: 'Screenshot', icon: 'scissors', color: 'orange', action: { do: 'system.screenshot' } },
              ],
            },
          },
        ],
      },
      {
        id: 'st-portrait',
        name: 'Portrait',
        category: 'Dashboards',
        grid: '6x12',
        widgets: [
          {
            id: 'stp-clock',
            type: 'clock',
            x: 0,
            y: 0,
            w: 6,
            h: 4,
            config: {
              statusStrip: true,
              weather: true,
              hourlyWeather: true,
              showWorldClocks: true,
              worldClocks: [
                { label: 'NYC', tz: 'America/New_York' },
                { label: 'LDN', tz: 'Europe/London' },
                { label: 'TYO', tz: 'Asia/Tokyo' },
              ],
              seconds: true,
            },
          },
          {
            id: 'stp-media',
            type: 'media',
            x: 0,
            y: 4,
            w: 6,
            h: 3,
            config: { variant: 'phonebox', showVisualizer: true, visualizerMode: 'bars', artBackground: true },
          },
          {
            id: 'stp-metrics',
            type: 'metrics',
            x: 0,
            y: 7,
            w: 6,
            h: 3,
            config: { layout: 'row', sparklines: true, alerts: true },
          },
          {
            id: 'stp-taskbar',
            type: 'taskbar',
            x: 0,
            y: 10,
            w: 6,
            h: 2,
            config: { layout: 'dock' },
          },
        ],
      },
    ],
  },
  {
    id: 'nookdeck',
    name: 'NookDeck',
    icon: 'layout-dashboard',
    theme: 'nookdeck',
    pages: [
      {
        id: 'nd-home',
        name: 'NookDeck Home',
        category: 'Dashboards',
        widgets: [
          {
            id: 'nd-clock',
            type: 'clock',
            x: 0,
            y: 0,
            w: 4,
            h: 2,
            config: { variant: 'nookdeck', seconds: true, label: 'CLOCK' },
          },
          {
            id: 'nd-ai-quota',
            type: 'ai-quota',
            x: 0,
            y: 2,
            w: 4,
            h: 2,
            config: { provider: 'claude', plan: 'Max 5x', window: '5 hours', usedPct: 34, resetsIn: '2h 10m' },
          },
          {
            id: 'nd-weather',
            type: 'weather',
            x: 4,
            y: 0,
            w: 3,
            h: 4,
            config: { variant: 'nookdeck', label: 'Home' },
          },
          {
            id: 'nd-media',
            type: 'media',
            x: 7,
            y: 0,
            w: 5,
            h: 4,
            config: { variant: 'nookdeck', showVisualizer: true },
          },
          {
            id: 'nd-metrics',
            type: 'metrics',
            x: 0,
            y: 4,
            w: 12,
            h: 2,
            config: { variant: 'nookdeck', layout: 'row', sparklines: true, alerts: true },
          },
        ],
      },
      {
        id: 'nd-studio',
        name: 'On Air & Deck',
        category: 'Controls',
        widgets: [
          { id: 'nd-onair', type: 'onair', x: 0, y: 0, w: 4, h: 3, config: { label: 'ON AIR' } },
          { id: 'nd-controls', type: 'controls', x: 4, y: 0, w: 8, h: 3 },
          {
            id: 'nd-deck',
            type: 'deck',
            x: 0,
            y: 3,
            w: 12,
            h: 3,
            config: {
              cols: 6,
              buttons: [
                { label: 'Chrome', icon: 'globe', color: 'cyan', action: { do: 'launch', target: 'chrome.exe' } },
                { label: 'VS Code', icon: 'code', color: 'blue', action: { do: 'launch', target: '%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe' } },
                { label: 'Discord', icon: 'message', color: 'indigo', action: { do: 'launch', target: 'discord:' } },
                { label: 'Spotify', icon: 'music', color: 'green', action: { do: 'launch', target: 'spotify:' } },
                { label: 'OBS', icon: 'video', color: 'pink', action: { do: 'launch', target: 'obs64.exe' } },
                { label: 'Screenshot', icon: 'scissors', color: 'orange', action: { do: 'system.screenshot' } },
              ],
            },
          },
        ],
      },
      {
        id: 'nd-portrait',
        name: 'Portrait Dashboard',
        category: 'Dashboards',
        grid: '6x12',
        widgets: [
          {
            id: 'ndp-clock',
            type: 'clock',
            x: 0,
            y: 0,
            w: 3,
            h: 2,
            config: { variant: 'nookdeck', seconds: true, label: 'CLOCK' },
          },
          {
            id: 'ndp-onair',
            type: 'onair',
            x: 3,
            y: 0,
            w: 3,
            h: 2,
            config: { label: 'ON AIR' },
          },
          {
            id: 'ndp-quota',
            type: 'ai-quota',
            x: 0,
            y: 2,
            w: 6,
            h: 2,
            config: { provider: 'claude', plan: 'Max 5x', window: '5 hours', usedPct: 34, resetsIn: '2h 10m' },
          },
          {
            id: 'ndp-weather',
            type: 'weather',
            x: 0,
            y: 4,
            w: 6,
            h: 3,
            config: { variant: 'nookdeck', label: 'Home' },
          },
          {
            id: 'ndp-media',
            type: 'media',
            x: 0,
            y: 7,
            w: 6,
            h: 3,
            config: { variant: 'nookdeck', showVisualizer: true },
          },
          {
            id: 'ndp-metrics',
            type: 'metrics',
            x: 0,
            y: 10,
            w: 6,
            h: 2,
            config: { variant: 'nookdeck', layout: 'row', sparklines: true },
          },
        ],
      },
    ],
  },
  {
    id: 'ultimate-hub',
    name: 'Ultimate All-in-One',
    icon: 'sparkles',
    theme: 'ultimate',
    pages: [
      {
        id: 'ult-home',
        name: 'Main Dashboard',
        category: 'Dashboards',
        widgets: [
          {
            id: 'ult-clock',
            type: 'clock',
            x: 0,
            y: 0,
            w: 5,
            h: 4,
            config: { statusStrip: true, weather: true, seconds: true },
          },
          {
            id: 'ult-media',
            type: 'media',
            x: 5,
            y: 0,
            w: 4,
            h: 4,
            config: { variant: 'phonebox', showVisualizer: true, visualizerMode: 'bars', artBackground: true },
          },
          { id: 'ult-sys', type: 'system', x: 9, y: 0, w: 3, h: 4 },
          {
            id: 'ult-deck',
            type: 'deck',
            x: 0,
            y: 4,
            w: 12,
            h: 2,
            config: {
              cols: 8,
              buttons: [
                { label: 'Chrome', icon: 'globe', color: 'cyan', action: { do: 'launch', target: 'chrome.exe' } },
                { label: 'Edge', icon: 'compass', color: 'blue', action: { do: 'launch', target: 'msedge.exe' } },
                { label: 'Discord', icon: 'message', color: 'indigo', action: { do: 'launch', target: 'discord:' } },
                { label: 'Spotify', icon: 'music', color: 'green', action: { do: 'launch', target: 'spotify:' } },
                { label: 'Steam', icon: 'gamepad', color: 'purple', action: { do: 'launch', target: 'steam://open/main' } },
                { label: 'VS Code', icon: 'code', color: 'blue', action: { do: 'launch', target: '%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe' } },
                { label: 'OBS', icon: 'video', color: 'pink', action: { do: 'launch', target: 'obs64.exe' } },
                { label: 'Files', icon: 'folder', color: 'yellow', action: { do: 'launch', target: 'explorer.exe' } },
              ],
            },
          },
        ],
      },
      {
        id: 'ult-media-studio',
        name: 'Visualizer & SFX',
        category: 'Media',
        widgets: [
          {
            id: 'ult-vis',
            type: 'visualizer',
            x: 0,
            y: 0,
            w: 7,
            h: 6,
            config: { mode: 'mirror', sensitivity: 1.25, coverBackground: true, miniMonitor: true },
          },
          {
            id: 'ult-sb',
            type: 'soundboard',
            x: 7,
            y: 0,
            w: 5,
            h: 6,
            config: { output: 'both', columns: 2 },
          },
        ],
      },
      {
        id: 'ult-dev',
        name: 'AI & Processes',
        category: 'Dashboards',
        widgets: [
          { id: 'ult-ai', type: 'ai', x: 0, y: 0, w: 5, h: 4 },
          { id: 'ult-procs', type: 'processes', x: 5, y: 0, w: 7, h: 4 },
          { id: 'ult-metrics', type: 'metrics', x: 0, y: 4, w: 12, h: 2, config: { layout: 'row', sparklines: true, alerts: true } },
        ],
      },
      {
        id: 'ult-controls',
        name: 'Quick Controls',
        category: 'Controls',
        widgets: [
          { id: 'ult-ctrl', type: 'controls', x: 0, y: 0, w: 7, h: 4 },
          { id: 'ult-notifs', type: 'notifications', x: 7, y: 0, w: 5, h: 4 },
          { id: 'ult-taskbar', type: 'taskbar', x: 0, y: 4, w: 12, h: 2, config: { layout: 'dock' } },
        ],
      },
    ],
  },
  {
    id: 'general',
    name: 'General PC',
    icon: 'monitor',
    theme: 'ultimate',
    pages: [
      {
        id: 'home',
        name: 'Home',
        widgets: [
          { id: 'home-clock', type: 'clock', x: 0, y: 0, w: 4, h: 4 },
          { id: 'home-media', type: 'media', x: 4, y: 0, w: 5, h: 4 },
          { id: 'home-system', type: 'system', x: 9, y: 0, w: 3, h: 4 },
          {
            id: 'home-deck',
            type: 'deck',
            x: 0,
            y: 4,
            w: 12,
            h: 2,
            config: {
              cols: 8,
              buttons: [
                { label: 'Chrome', icon: 'globe', color: 'cyan', action: { do: 'launch', target: 'chrome.exe' } },
                { label: 'Edge', icon: 'compass', color: 'blue', action: { do: 'launch', target: 'msedge.exe' } },
                { label: 'Discord', icon: 'message', color: 'indigo', action: { do: 'launch', target: 'discord:' } },
                { label: 'Spotify', icon: 'music', color: 'green', action: { do: 'launch', target: 'spotify:' } },
                { label: 'Steam', icon: 'gamepad', color: 'purple', action: { do: 'launch', target: 'steam://open/main' } },
                { label: 'VS Code', icon: 'code', color: 'blue', action: { do: 'launch', target: '%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe' } },
                { label: 'OBS', icon: 'video', color: 'pink', action: { do: 'launch', target: 'obs64.exe' } },
                { label: 'Files', icon: 'folder', color: 'yellow', action: { do: 'launch', target: 'explorer.exe' } },
              ],
            },
          },
        ],
      },
      {
        id: 'controls',
        name: 'Windows Controls',
        widgets: [
          {
            id: 'ctrl-deck',
            type: 'deck',
            x: 0,
            y: 0,
            w: 12,
            h: 6,
            config: {
              cols: 4,
              buttons: [
                { label: 'Vol Up', icon: 'volume-2', color: 'cyan', action: { do: 'audio.volume_up', step: 0.05 } },
                { label: 'Vol Down', icon: 'volume-1', color: 'blue', action: { do: 'audio.volume_down', step: 0.05 } },
                { label: 'Mute', icon: 'mute', color: 'orange', action: { do: 'audio.mute_toggle' } },
                { label: 'Mic Mute', icon: 'mic-off', color: 'pink', action: { do: 'audio.mic_mute_toggle' } },
                { label: 'Screenshot', icon: 'scissors', color: 'purple', action: { do: 'system.screenshot' } },
                { label: 'Desktop ◀', icon: 'chevron-left', color: 'teal', action: { do: 'system.desktop_prev' } },
                { label: 'Desktop ▶', icon: 'chevron-right', color: 'teal', action: { do: 'system.desktop_next' } },
                { label: 'Task Mgr', icon: 'activity', color: 'mint', action: { do: 'keys', combo: 'ctrl+shift+esc' } },
                { label: 'Settings', icon: 'settings', color: 'gray', action: { do: 'launch', target: 'ms-settings:' } },
                { label: 'Lock PC', icon: 'lock', color: 'yellow', action: { do: 'system.lock' } },
                { label: 'Sleep', icon: 'moon', color: 'indigo', confirm: true, action: { do: 'system.sleep' } },
                { label: 'Restart', icon: 'rotate-cw', color: 'orange', confirm: true, action: { do: 'system.restart' } },
                { label: 'Shutdown', icon: 'power', color: 'red', confirm: true, action: { do: 'system.shutdown' } },
                { label: 'Terminal', icon: 'terminal', color: 'graphite', action: { do: 'launch', target: 'wt.exe' } },
                { label: 'Files', icon: 'folder', color: 'yellow', action: { do: 'launch', target: 'explorer.exe' } },
                { label: 'Display Off', icon: 'monitor-off', color: 'gray', action: { do: 'display.off' } },
              ],
            },
          },
        ],
      },
    ],
  },
  {
    id: 'gaming',
    name: 'Gaming',
    icon: 'gamepad',
    theme: 'rgb-gaming',
    pages: [
      {
        id: 'gaming-main',
        name: 'Gaming Deck',
        widgets: [
          { id: 'gam-metrics', type: 'metrics', x: 0, y: 0, w: 5, h: 4 },
          { id: 'gam-media', type: 'media', x: 5, y: 0, w: 4, h: 4 },
          { id: 'gam-lat', type: 'latency', x: 9, y: 0, w: 3, h: 2 },
          { id: 'gam-fans', type: 'fans', x: 9, y: 2, w: 3, h: 2 },
          {
            id: 'gam-deck',
            type: 'deck',
            x: 0,
            y: 4,
            w: 12,
            h: 2,
            config: {
              cols: 6,
              buttons: [
                { label: 'Steam', icon: 'gamepad', color: 'purple', action: { do: 'launch', target: 'steam://open/main' } },
                { label: 'Discord', icon: 'message', color: 'indigo', action: { do: 'launch', target: 'discord:' } },
                { label: 'Mic Mute', icon: 'mic-off', color: 'red', action: { do: 'audio.mic_mute_toggle' } },
                { label: 'Clip / Overlay', icon: 'video', color: 'pink', action: { do: 'keys', combo: 'alt+f10' } },
                { label: 'Game Bar', icon: 'layers', color: 'cyan', action: { do: 'keys', combo: 'win+g' } },
                { label: 'Task Mgr', icon: 'activity', color: 'mint', action: { do: 'keys', combo: 'ctrl+shift+esc' } },
              ],
            },
          },
        ],
      },
    ],
  },
  {
    id: 'music',
    name: 'Music',
    icon: 'music',
    theme: 'amoled',
    pages: [
      {
        id: 'music-main',
        name: 'Music Studio',
        widgets: [
          { id: 'mus-media', type: 'media', x: 0, y: 0, w: 5, h: 4, config: { variant: 'phonebox', artBackground: true } },
          {
            id: 'mus-vis',
            type: 'visualizer',
            x: 5,
            y: 0,
            w: 7,
            h: 4,
            config: { mode: 'mirror', coverBackground: true, miniMonitor: true },
          },
          {
            id: 'mus-deck',
            type: 'deck',
            x: 0,
            y: 4,
            w: 12,
            h: 2,
            config: {
              cols: 6,
              buttons: [
                { label: 'Spotify', icon: 'music', color: 'green', action: { do: 'launch', target: 'spotify:' } },
                { label: 'YT Music', icon: 'play', color: 'red', action: { do: 'launch', target: 'https://music.youtube.com' } },
                { label: 'Prev', icon: 'skip-back', color: 'cyan', action: { do: 'media.prev' } },
                { label: 'Play / Pause', icon: 'play', color: 'blue', action: { do: 'media.play_pause' } },
                { label: 'Next', icon: 'skip-forward', color: 'cyan', action: { do: 'media.next' } },
                { label: 'Mute', icon: 'mute', color: 'orange', action: { do: 'audio.mute_toggle' } },
              ],
            },
          },
        ],
      },
    ],
  },
  {
    id: 'streaming',
    name: 'Streaming',
    icon: 'video',
    theme: 'cyberpunk',
    pages: [
      {
        id: 'stream-main',
        name: 'Stream Control',
        widgets: [
          {
            id: 'str-scenes',
            type: 'deck',
            x: 0,
            y: 0,
            w: 8,
            h: 4,
            config: {
              cols: 4,
              buttons: [
                { label: 'Main Cam', caption: 'SCENE', text: '1', color: 'cyan', action: { do: 'keys', combo: 'f13' } },
                { label: 'Screen', caption: 'SCENE', text: '2', color: 'blue', action: { do: 'keys', combo: 'f14' } },
                { label: 'BRB', text: 'BRB', color: 'yellow', action: { do: 'keys', combo: 'f15' } },
                { label: 'GO LIVE', text: 'LIVE', dot: 'red', look: 'tinted', color: 'red', confirm: true, action: { do: 'keys', combo: 'f16' } },
                { label: 'Mic Mute', icon: 'mic-off', color: 'pink', action: { do: 'audio.mic_mute_toggle' } },
                { label: 'Replay', icon: 'rotate-cw', color: 'purple', action: { do: 'keys', combo: 'f17' } },
                { label: 'OBS', icon: 'video', color: 'indigo', action: { do: 'launch', target: 'obs64.exe' } },
                { label: 'Discord', icon: 'message', color: 'blue', action: { do: 'launch', target: 'discord:' } },
              ],
            },
          },
          { id: 'str-sys', type: 'system', x: 8, y: 0, w: 4, h: 4 },
          { id: 'str-media', type: 'media', x: 0, y: 4, w: 12, h: 2 },
        ],
      },
    ],
  },
  {
    id: 'productivity',
    name: 'Productivity',
    icon: 'briefcase',
    theme: 'windows-dark',
    pages: [
      {
        id: 'prod-main',
        name: 'Focus Workspace',
        widgets: [
          { id: 'prod-timer', type: 'timer', x: 0, y: 0, w: 3, h: 6 },
          { id: 'prod-todo', type: 'todo', x: 3, y: 0, w: 4, h: 6 },
          { id: 'prod-cal', type: 'calendar', x: 7, y: 0, w: 5, h: 3 },
          { id: 'prod-proc', type: 'processes', x: 7, y: 3, w: 5, h: 3 },
        ],
      },
    ],
  },
  {
    id: 'video',
    name: 'Video Editing',
    icon: 'film',
    theme: 'minimal',
    pages: [
      {
        id: 'vid-main',
        name: 'Edit Suite',
        widgets: [
          {
            id: 'vid-deck',
            type: 'deck',
            x: 0,
            y: 0,
            w: 8,
            h: 6,
            config: {
              cols: 4,
              buttons: [
                { label: 'Cut / Razor', icon: 'scissors', color: 'red', action: { do: 'keys', combo: 'ctrl+k' } },
                { label: 'Undo', icon: 'undo', color: 'yellow', action: { do: 'keys', combo: 'ctrl+z' } },
                { label: 'Redo', icon: 'redo', color: 'orange', action: { do: 'keys', combo: 'ctrl+shift+z' } },
                { label: 'Save', icon: 'save', color: 'green', action: { do: 'keys', combo: 'ctrl+s' } },
                { label: 'Zoom In', icon: 'zoom-in', color: 'cyan', action: { do: 'keys', combo: 'plus' } },
                { label: 'Zoom Out', icon: 'zoom-out', color: 'blue', action: { do: 'keys', combo: 'minus' } },
                { label: 'Play / Pause', icon: 'play', color: 'purple', action: { do: 'keys', combo: 'space' } },
                { label: 'Export', icon: 'download', color: 'pink', action: { do: 'keys', combo: 'ctrl+m' } },
              ],
            },
          },
          { id: 'vid-sys', type: 'system', x: 8, y: 0, w: 4, h: 6 },
        ],
      },
    ],
  },
  {
    id: 'coding',
    name: 'Coding',
    icon: 'code',
    theme: 'amoled',
    pages: [
      {
        id: 'code-main',
        name: 'Dev Command',
        widgets: [
          { id: 'code-ai', type: 'ai', x: 0, y: 0, w: 4, h: 4 },
          { id: 'code-models', type: 'models', x: 4, y: 0, w: 4, h: 4 },
          { id: 'code-sys', type: 'system', x: 8, y: 0, w: 4, h: 4 },
          {
            id: 'code-deck',
            type: 'deck',
            x: 0,
            y: 4,
            w: 12,
            h: 2,
            config: {
              cols: 6,
              buttons: [
                { label: 'VS Code', icon: 'code', color: 'blue', action: { do: 'launch', target: '%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe' } },
                { label: 'Terminal', icon: 'terminal', color: 'graphite', action: { do: 'launch', target: 'wt.exe' } },
                { label: 'Command Pal', icon: 'search', color: 'cyan', action: { do: 'keys', combo: 'ctrl+shift+p' } },
                { label: 'Format', icon: 'sparkles', color: 'purple', action: { do: 'keys', combo: 'shift+alt+f' } },
                { label: 'Run / Debug', icon: 'play', color: 'green', action: { do: 'keys', combo: 'f5' } },
                { label: 'Files', icon: 'folder', color: 'yellow', action: { do: 'launch', target: 'explorer.exe' } },
              ],
            },
          },
        ],
      },
    ],
  },
  {
    id: 'phonebox',
    name: 'PhoneBox Desk',
    icon: 'layout-dashboard',
    theme: 'amoled',
    pages: [
      {
        id: 'pb-overview',
        name: 'PhoneBox Dashboard',
        category: 'Dashboards',
        widgets: [
          {
            id: 'pb-clock',
            type: 'clock',
            x: 0,
            y: 0,
            w: 6,
            h: 4,
            config: { statusStrip: true, weather: true, seconds: true, frameless: true },
          },
          {
            id: 'pb-media',
            type: 'media',
            x: 6,
            y: 0,
            w: 6,
            h: 4,
            config: { variant: 'phonebox', showVisualizer: true, visualizerMode: 'bars', artBackground: true },
          },
          {
            id: 'pb-metrics',
            type: 'metrics',
            x: 0,
            y: 4,
            w: 12,
            h: 2,
            config: { layout: 'row', sparklines: true, alerts: true },
          },
        ],
      },
      {
        id: 'pb-notifications',
        name: 'Notifications',
        category: 'Dashboards',
        widgets: [
          { id: 'pb-notif-feed', type: 'notifications', x: 0, y: 0, w: 7, h: 6 },
          { id: 'pb-notif-ctrl', type: 'controls', x: 7, y: 0, w: 5, h: 3 },
          { id: 'pb-notif-clock', type: 'clock', x: 7, y: 3, w: 5, h: 3, config: { seconds: true, date: true } },
        ],
      },
      {
        id: 'pb-controls',
        name: 'Quick Controls',
        category: 'Controls',
        widgets: [
          { id: 'pb-ctrl-panel', type: 'controls', x: 0, y: 0, w: 7, h: 6 },
          { id: 'pb-ctrl-metrics', type: 'metrics', x: 7, y: 0, w: 5, h: 4, config: { layout: 'quad' } },
          { id: 'pb-ctrl-battery', type: 'battery', x: 7, y: 4, w: 5, h: 2 },
        ],
      },
    ],
  },
];

/** Ensures `config.profiles` is populated with all built-in profiles while preserving the current pages. */
export function ensureProfiles(config: Config): ProfileDef[] {
  const existing = config.profiles ? clone(config.profiles) : [];
  const activeId = config.activeProfile ?? 'general';

  // Seed missing built-in profiles without overwriting user-edited ones.
  for (const bp of BUILTIN_PROFILES) {
    if (!existing.some((p) => p.id === bp.id)) {
      existing.push(
        bp.id === activeId && config.pages.length > 0
          ? { ...clone(bp), pages: clone(config.pages), theme: config.theme ?? bp.theme }
          : clone(bp),
      );
    }
  }
  return existing;
}

/** Switches the active profile, persisting the current profile's pages first. */
export function switchProfile(config: Config, targetId: string): Config {
  const profiles = ensureProfiles(config);
  const currentId = config.activeProfile ?? 'general';
  const curIdx = profiles.findIndex((p) => p.id === currentId);
  if (curIdx >= 0) {
    profiles[curIdx] = { ...profiles[curIdx], pages: clone(config.pages), theme: config.theme };
  }
  const target = profiles.find((p) => p.id === targetId);
  if (!target) return config;

  return {
    ...config,
    profiles,
    activeProfile: target.id,
    theme: target.theme ?? config.theme,
    pages: clone(target.pages),
  };
}

/** Creates a new custom profile cloned from the current pages (or empty). */
export function createCustomProfile(config: Config, name: string): Config {
  const profiles = ensureProfiles(config);
  const id = `custom-${Date.now().toString(36)}`;
  const pages: PageDef[] = [
    {
      id: `${id}-home`,
      name: 'Home',
      widgets: [
        { id: `${id}-clock`, type: 'clock', x: 0, y: 0, w: 4, h: 4 },
        { id: `${id}-media`, type: 'media', x: 4, y: 0, w: 5, h: 4 },
        { id: `${id}-sys`, type: 'system', x: 9, y: 0, w: 3, h: 4 },
      ],
    },
  ];
  const next: ProfileDef = { id, name: name.trim() || 'Custom Profile', theme: config.theme ?? 'ultimate', pages };
  profiles.push(next);
  return switchProfile({ ...config, profiles }, id);
}

/** Deletes a custom profile (built-in General PC cannot be deleted). */
export function deleteCustomProfile(config: Config, id: string): Config {
  if (id === 'general') return config;
  const profiles = ensureProfiles(config).filter((p) => p.id !== id);
  const nextConfig = { ...config, profiles };
  if (config.activeProfile === id) {
    return switchProfile(nextConfig, 'general');
  }
  return nextConfig;
}

export function exportConfigJson(config: Config): string {
  const profiles = ensureProfiles(config);
  return JSON.stringify({ ...config, profiles }, null, 2);
}

export function importConfigJson(raw: string, current: Config): Config | null {
  try {
    const parsed = JSON.parse(raw) as Partial<Config>;
    if (!Array.isArray(parsed.pages) || parsed.pages.length === 0) return null;
    return {
      ...current,
      ...parsed,
      port: current.port,
      wireless: current.wireless,
    };
  } catch {
    return null;
  }
}
