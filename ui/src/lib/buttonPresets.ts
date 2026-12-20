import type { DeckButton } from './types';

export interface ButtonPreset {
  id: string;
  category: 'media' | 'apps' | 'controls';
  button: DeckButton;
}

export const BUTTON_PRESET_CATEGORIES: { id: 'all' | 'media' | 'apps' | 'controls'; label: string }[] = [
  { id: 'all', label: 'All' },
  { id: 'media', label: 'Media & Audio' },
  { id: 'apps', label: 'AI & Apps' },
  { id: 'controls', label: 'PC & Toggles' },
];

export const BUTTON_PRESETS: ButtonPreset[] = [
  // Media & Audio
  { id: 'play', category: 'media', button: { label: 'Play / Pause', icon: 'play', color: 'green', action: { do: 'media.play_pause' } } },
  { id: 'next', category: 'media', button: { label: 'Next', icon: 'skip-forward', color: 'cyan', action: { do: 'media.next' } } },
  { id: 'prev', category: 'media', button: { label: 'Previous', icon: 'skip-back', color: 'cyan', action: { do: 'media.prev' } } },
  { id: 'vol-up', category: 'media', button: { label: 'Vol +', icon: 'volume-2', color: 'blue', action: { do: 'audio.volume_up', step: 0.05 } } },
  { id: 'vol-dn', category: 'media', button: { label: 'Vol -', icon: 'volume-1', color: 'blue', action: { do: 'audio.volume_down', step: 0.05 } } },
  { id: 'mute', category: 'media', button: { label: 'Mute', icon: 'volume-x', color: 'orange', action: { do: 'audio.mute_toggle' } } },
  { id: 'mic', category: 'media', button: { label: 'Mic Mute', icon: 'mic-off', color: 'pink', action: { do: 'audio.mic_mute_toggle' } } },

  // AI & Apps (Chrome, Claude, Antigravity, Gemini, VS Code, Discord, Spotify, etc.)
  { id: 'chrome', category: 'apps', button: { label: 'Chrome', icon: 'googlechrome', color: 'cyan', action: { do: 'launch', target: 'chrome.exe' } } },
  { id: 'claude', category: 'apps', button: { label: 'Claude', icon: 'claude', color: 'orange', action: { do: 'launch', target: 'https://claude.ai' } } },
  { id: 'antigravity', category: 'apps', button: { label: 'Antigravity', icon: 'antigravity', color: 'cyan', action: { do: 'launch', target: '%LOCALAPPDATA%\\Programs\\Antigravity\\Antigravity.exe' } } },
  { id: 'gemini', category: 'apps', button: { label: 'Gemini', icon: 'gemini', color: 'purple', action: { do: 'launch', target: 'https://gemini.google.com' } } },
  { id: 'chatgpt', category: 'apps', button: { label: 'ChatGPT', icon: 'openai', color: 'mint', action: { do: 'launch', target: 'https://chatgpt.com' } } },
  { id: 'vscode', category: 'apps', button: { label: 'VS Code', icon: 'vscode', color: 'blue', action: { do: 'launch', target: '%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe' } } },
  { id: 'edge', category: 'apps', button: { label: 'Edge', icon: 'msedge', color: 'blue', action: { do: 'launch', target: 'msedge.exe' } } },
  { id: 'discord', category: 'apps', button: { label: 'Discord', icon: 'discord', color: 'indigo', action: { do: 'launch', target: 'discord:' } } },
  { id: 'spotify', category: 'apps', button: { label: 'Spotify', icon: 'spotify', color: 'green', action: { do: 'launch', target: 'spotify:' } } },
  { id: 'ytmusic', category: 'apps', button: { label: 'YT Music', icon: 'youtubemusic', color: 'red', action: { do: 'launch', target: 'https://music.youtube.com' } } },
  { id: 'slack', category: 'apps', button: { label: 'Slack', icon: 'slack', color: 'purple', action: { do: 'launch', target: 'slack:' } } },
  { id: 'teams', category: 'apps', button: { label: 'Teams', icon: 'teams', color: 'indigo', action: { do: 'launch', target: 'msteams:' } } },
  { id: 'whatsapp', category: 'apps', button: { label: 'WhatsApp', icon: 'whatsapp', color: 'green', action: { do: 'launch', target: 'whatsapp:' } } },
  { id: 'steam', category: 'apps', button: { label: 'Steam', icon: 'steam', color: 'purple', action: { do: 'launch', target: 'steam://open/main' } } },
  { id: 'obs', category: 'apps', button: { label: 'OBS', icon: 'obsstudio', color: 'pink', action: { do: 'launch', target: 'obs64.exe' } } },
  { id: 'terminal', category: 'apps', button: { label: 'Terminal', icon: 'terminal', color: 'graphite', action: { do: 'launch', target: 'wt.exe' } } },
  { id: 'files', category: 'apps', button: { label: 'Files', icon: 'folder', color: 'yellow', action: { do: 'launch', target: 'explorer.exe' } } },

  // PC & Quick Toggles
  { id: 'wifi', category: 'controls', button: { label: 'Wi-Fi', icon: 'wifi', color: 'cyan', action: { do: 'system.wifi_toggle' } } },
  { id: 'bt', category: 'controls', button: { label: 'Bluetooth', icon: 'bluetooth', color: 'blue', action: { do: 'system.bluetooth_toggle' } } },
  { id: 'dnd', category: 'controls', button: { label: 'Do Not Disturb', icon: 'bell-off', color: 'purple', action: { do: 'system.dnd_toggle' } } },
  { id: 'snip', category: 'controls', button: { label: 'Screenshot', icon: 'scissors', color: 'purple', action: { do: 'system.screenshot' } } },
  { id: 'taskmgr', category: 'controls', button: { label: 'Task Mgr', icon: 'activity', color: 'mint', action: { do: 'keys', combo: 'ctrl+shift+esc' } } },
  { id: 'desk-prev', category: 'controls', button: { label: 'Desktop ◀', icon: 'chevron-left', color: 'teal', action: { do: 'system.desktop_prev' } } },
  { id: 'desk-next', category: 'controls', button: { label: 'Desktop ▶', icon: 'chevron-right', color: 'teal', action: { do: 'system.desktop_next' } } },
  { id: 'lock', category: 'controls', button: { label: 'Lock PC', icon: 'lock', color: 'yellow', action: { do: 'system.lock' } } },
  { id: 'sleep', category: 'controls', button: { label: 'Sleep', icon: 'moon', color: 'indigo', confirm: true, action: { do: 'system.sleep' } } },
];
