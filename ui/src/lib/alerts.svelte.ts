import { buzz } from './conn.svelte';

export type AlertLevel = 'info' | 'ok' | 'warn' | 'bad';
export type ToneKind = 'chime' | 'cyber' | 'bell' | 'alert' | 'alarm';

export interface AlertItem {
  id: number;
  title: string;
  body: string;
  level: AlertLevel;
  source: string;
  ts: number;
}

interface AlertPrefs {
  soundEnabled: boolean;
  metricsAlertsEnabled: boolean;
  tone: ToneKind;
  volume: number;
  vibrate: boolean;
  cpuThreshold: number;
  ramThreshold: number;
  gpuTempThreshold: number;
  pingThreshold: number;
  batteryLowThreshold: number;
}

const PREFS_KEY = 'streamphone.alerts.v1';

const DEFAULT_PREFS: AlertPrefs = {
  soundEnabled: true,
  metricsAlertsEnabled: true,
  tone: 'chime',
  volume: 0.75,
  vibrate: true,
  cpuThreshold: 90,
  ramThreshold: 90,
  gpuTempThreshold: 85,
  pingThreshold: 150,
  batteryLowThreshold: 15,
};

function loadPrefs(): AlertPrefs {
  try {
    const raw = localStorage.getItem(PREFS_KEY);
    if (!raw) return { ...DEFAULT_PREFS };
    return { ...DEFAULT_PREFS, ...JSON.parse(raw) };
  } catch {
    return { ...DEFAULT_PREFS };
  }
}

class AlertEngine {
  prefs = $state<AlertPrefs>(loadPrefs());
  toasts = $state<AlertItem[]>([]);
  history = $state<AlertItem[]>([]);
  private nextId = 1;
  private cooldowns = new Map<string, number>();
  private ctx: AudioContext | null = null;
  private activeOscs = new Set<OscillatorNode>();

  constructor() {
    if (typeof window !== 'undefined') {
      const unlock = () => {
        this.ensureAudio();
      };
      window.addEventListener('pointerdown', unlock, { passive: true, once: true });
      window.addEventListener('touchstart', unlock, { passive: true, once: true });
    }
  }

  private ensureAudio(): AudioContext | null {
    if (typeof window === 'undefined') return null;
    const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return null;
    if (!this.ctx) {
      try {
        this.ctx = new AudioCtx();
      } catch {
        return null;
      }
    }
    if (this.ctx.state === 'suspended') {
      this.ctx.resume().catch(() => {});
    }
    return this.ctx;
  }

  stopTone() {
    for (const osc of this.activeOscs) {
      try {
        osc.stop();
        osc.disconnect();
      } catch {
        /* ignore */
      }
    }
    this.activeOscs.clear();
  }

  updatePrefs(patch: Partial<AlertPrefs>) {
    this.prefs = { ...this.prefs, ...patch };
    if (patch.soundEnabled === false || patch.metricsAlertsEnabled === false) {
      this.stopTone();
    }
    if (patch.metricsAlertsEnabled === false) {
      this.toasts = this.toasts.filter((t) => t.source !== 'CPU/GPU/RAM/Net');
    }
    try {
      localStorage.setItem(PREFS_KEY, JSON.stringify(this.prefs));
    } catch {
      /* ignore private storage */
    }
  }

  playTone(kind?: ToneKind) {
    const ctx = this.ensureAudio();
    if (!ctx) return;
    const tone = kind ?? this.prefs.tone;
    const vol = Math.max(0.05, Math.min(1, this.prefs.volume));
    const now = ctx.currentTime;

    const note = (freq: number, start: number, dur: number, type: OscillatorType = 'sine', gainScale = 1) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = type;
      osc.frequency.setValueAtTime(freq, now + start);
      gain.gain.setValueAtTime(0.0001, now + start);
      gain.gain.exponentialRampToValueAtTime(vol * 0.32 * gainScale, now + start + 0.015);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + start + dur);
      osc.connect(gain);
      gain.connect(ctx.destination);
      this.activeOscs.add(osc);
      osc.onended = () => this.activeOscs.delete(osc);
      osc.start(now + start);
      osc.stop(now + start + dur + 0.02);
    };

    switch (tone) {
      case 'cyber':
        note(784, 0, 0.14, 'triangle', 0.9);
        note(1174.66, 0.09, 0.22, 'sine', 1);
        note(1568, 0.19, 0.28, 'sine', 0.85);
        break;
      case 'bell':
        note(1046.5, 0, 0.55, 'sine', 1);
        note(2093, 0, 0.35, 'sine', 0.35);
        break;
      case 'alert':
        note(880, 0, 0.13, 'square', 0.55);
        note(880, 0.18, 0.16, 'square', 0.55);
        break;
      case 'alarm':
        note(987.77, 0, 0.12, 'sawtooth', 0.55);
        note(1318.5, 0.14, 0.12, 'sawtooth', 0.55);
        note(987.77, 0.28, 0.18, 'sawtooth', 0.6);
        break;
      case 'chime':
      default:
        note(1046.5, 0, 0.22, 'sine', 1);
        note(1318.51, 0.12, 0.34, 'sine', 0.95);
        break;
    }
  }

  push(opts: {
    title: string;
    body: string;
    level?: AlertLevel;
    source?: string;
    key?: string;
    cooldownMs?: number;
    tone?: ToneKind;
    silent?: boolean;
  }) {
    const now = Date.now();
    if (opts.key) {
      const last = this.cooldowns.get(opts.key) ?? 0;
      if (now - last < (opts.cooldownMs ?? 30_000)) return;
      this.cooldowns.set(opts.key, now);
    }

    const item: AlertItem = {
      id: this.nextId++,
      title: opts.title,
      body: opts.body,
      level: opts.level ?? 'info',
      source: opts.source ?? 'System',
      ts: now,
    };

    this.toasts = [item, ...this.toasts].slice(0, 4);
    this.history = [item, ...this.history].slice(0, 40);

    if (!opts.silent && this.prefs.soundEnabled) {
      this.playTone(opts.tone);
    }
    if (!opts.silent && this.prefs.vibrate) {
      buzz(opts.level === 'bad' ? 50 : 22);
    }

    setTimeout(() => this.dismiss(item.id), 5500);
  }

  dismiss(id: number) {
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }

  clearHistory() {
    this.history = [];
  }
}

export const alerts = new AlertEngine();
