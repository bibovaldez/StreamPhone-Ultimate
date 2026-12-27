// Soundboard presets and client-side Web Audio + HTML5 Audio playback engine.
// Works offline with rich built-in synthesized SFX, and plays downloaded
// MyInstants / custom MP3/WAV files from `/user/sounds/...`.

import { assetUrl } from './theme';

export type SoundOutput = 'pc' | 'phone' | 'both';

export interface SoundPad {
  id: string;
  label: string;
  color: string;
  emoji?: string;
  /** Built-in synth preset ID (works offline on both PC and Phone). */
  preset?: string;
  /** Downloaded or uploaded local audio asset, e.g. `sounds/vine-boom.mp3`. */
  file?: string;
  /** Optional direct preview URL (e.g. from MyInstants browser before downloading). */
  url?: string;
}

export interface MyInstantItem {
  title: string;
  mp3Url: string;
  color: string;
}

/** Prebuilt real MP3 sound effects bundled with StreamPhone Ultimate. */
export const DEFAULT_SOUND_PADS: SoundPad[] = [
  { id: 'dj-airhorn', label: 'DJ Airhorn', color: '#ef4444', emoji: '📢', file: 'sfx/dj-airhorn.mp3' },
  { id: 'drum-roll', label: 'Drum Roll', color: '#eab308', emoji: '🥁', file: 'sfx/drum-roll.mp3' },
  { id: 'fahhhhh', label: 'Fahhhhh', color: '#f97316', emoji: '😱', file: 'sfx/fahhhhh.mp3' },
  { id: 'huss-phonk', label: 'Huss Phonk', color: '#8b5cf6', emoji: '🔥', file: 'sfx/huss-phonk.mp3' },
  { id: 'anime-wow', label: 'Anime Wow', color: '#ec4899', emoji: '✨', file: 'sfx/anime-wow.mp3' },
];

let audioCtx: AudioContext | null = null;
const activeAudios = new Set<HTMLAudioElement>();
const padStoppers = new Map<string, () => void>();

if (typeof document !== 'undefined') {
  document.addEventListener('visibilitychange', () => {
    if (document.hidden && audioCtx && audioCtx.state === 'running') {
      audioCtx.suspend().catch(() => {});
    }
  });
}

function ensureAudioContext(): AudioContext | null {
  if (typeof window === 'undefined') return null;
  const Ctor = window.AudioContext || (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!Ctor) return null;
  if (!audioCtx) {
    try {
      audioCtx = new Ctor();
    } catch {
      return null;
    }
  }
  if (audioCtx.state === 'suspended') {
    audioCtx.resume().catch(() => {});
  }
  return audioCtx;
}

export function stopLocalPad(padId: string) {
  const stop = padStoppers.get(padId);
  if (stop) {
    padStoppers.delete(padId);
    stop();
  }
}

export function stopLocalSounds() {
  for (const stop of padStoppers.values()) {
    try {
      stop();
    } catch {
      /* ignore */
    }
  }
  padStoppers.clear();
  for (const el of activeAudios) {
    try {
      el.pause();
      el.currentTime = 0;
    } catch {
      /* ignore */
    }
  }
  activeAudios.clear();
}

export function playLocalUrl(src: string, volume = 0.85, onEnd?: () => void): HTMLAudioElement | null {
  if (typeof Audio === 'undefined') {
    onEnd?.();
    return null;
  }
  const el = new Audio(src);
  el.volume = Math.max(0, Math.min(1, volume));
  activeAudios.add(el);
  let finished = false;
  const cleanup = () => {
    if (finished) return;
    finished = true;
    activeAudios.delete(el);
    try {
      el.removeAttribute('src');
      el.load();
    } catch {
      /* ignore */
    }
    onEnd?.();
  };
  el.addEventListener('ended', cleanup, { once: true });
  el.addEventListener('error', cleanup, { once: true });
  el.play().catch(cleanup);
  return el;
}

export function playLocalPad(pad: SoundPad, volume = 0.85, onEnd?: () => void): () => void {
  stopLocalPad(pad.id);
  let stopped = false;
  const finish = () => {
    if (stopped) return;
    stopped = true;
    if (padStoppers.get(pad.id) === stop) padStoppers.delete(pad.id);
    onEnd?.();
  };

  let el: HTMLAudioElement | null = null;
  let synthTimer: ReturnType<typeof setTimeout> | null = null;

  const stop = () => {
    if (synthTimer) {
      clearTimeout(synthTimer);
      synthTimer = null;
    }
    if (el) {
      try {
        el.pause();
        el.currentTime = 0;
      } catch {
        /* ignore */
      }
      activeAudios.delete(el);
      el = null;
    }
    finish();
  };

  padStoppers.set(pad.id, stop);

  if (pad.file) {
    const src = pad.file.startsWith('sfx/') ? `/${pad.file}` : assetUrl(pad.file);
    el = playLocalUrl(src, volume, finish);
    return stop;
  }
  if (pad.url) {
    el = playLocalUrl(pad.url, volume, finish);
    return stop;
  }

  const durMs = playSynthPreset(pad.preset || 'ding', volume);
  synthTimer = setTimeout(finish, durMs);
  return stop;
}

/** Synthesize crisp instant SFX directly in the browser/WebView with zero latency. Returns approx duration in ms. */
export function playSynthPreset(preset: string, volume = 0.85): number {
  const ctx = ensureAudioContext();
  if (!ctx) return 500;
  const vol = Math.max(0.05, Math.min(1, volume));
  const now = ctx.currentTime;

  const makeNoise = (dur: number) => {
    const bufferSize = Math.max(1, Math.floor(ctx.sampleRate * dur));
    const buffer = ctx.createBuffer(1, bufferSize, ctx.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < bufferSize; i++) data[i] = Math.random() * 2 - 1;
    const src = ctx.createBufferSource();
    src.buffer = buffer;
    return src;
  };

  switch (preset) {
    case 'airhorn': {
      const freqs = [392, 493.88, 587.33, 783.99];
      const master = ctx.createGain();
      master.gain.setValueAtTime(0.001, now);
      master.gain.linearRampToValueAtTime(vol * 0.45, now + 0.02);
      master.gain.setValueAtTime(vol * 0.45, now + 0.78);
      master.gain.exponentialRampToValueAtTime(0.001, now + 1.0);
      master.connect(ctx.destination);
      for (const f of freqs) {
        const osc = ctx.createOscillator();
        osc.type = 'sawtooth';
        osc.frequency.setValueAtTime(f, now);
        osc.connect(master);
        osc.start(now);
        osc.stop(now + 1.02);
      }
      break;
    }
    case 'vine-boom':
    case 'bruh': {
      const osc = ctx.createOscillator();
      const g = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(preset === 'bruh' ? 128 : 155, now);
      osc.frequency.exponentialRampToValueAtTime(preset === 'bruh' ? 42 : 30, now + 0.55);
      g.gain.setValueAtTime(0.001, now);
      g.gain.linearRampToValueAtTime(vol * 0.9, now + 0.01);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.95);
      osc.connect(g);
      g.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 1.0);
      break;
    }
    case 'sad-trombone': {
      const notes = [
        [293.66, 0, 0.34],
        [277.18, 0.36, 0.34],
        [261.63, 0.72, 0.34],
        [246.94, 1.08, 0.72],
      ];
      notes.forEach(([f, st, dur], i) => {
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = 'sawtooth';
        osc.frequency.setValueAtTime(f, now + st);
        if (i === 3) osc.frequency.linearRampToValueAtTime(f * 0.85, now + st + dur);
        const filt = ctx.createBiquadFilter();
        filt.type = 'lowpass';
        filt.frequency.setValueAtTime(950, now + st);
        g.gain.setValueAtTime(0.001, now + st);
        g.gain.linearRampToValueAtTime(vol * 0.36, now + st + 0.03);
        g.gain.exponentialRampToValueAtTime(0.001, now + st + dur);
        osc.connect(filt);
        filt.connect(g);
        g.connect(ctx.destination);
        osc.start(now + st);
        osc.stop(now + st + dur + 0.03);
      });
      break;
    }
    case 'rimshot': {
      [
        [0, 190],
        [0.2, 135],
      ].forEach(([st, f]) => {
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.frequency.setValueAtTime(f, now + st);
        osc.frequency.exponentialRampToValueAtTime(f * 0.45, now + st + 0.14);
        g.gain.setValueAtTime(vol * 0.65, now + st);
        g.gain.exponentialRampToValueAtTime(0.001, now + st + 0.16);
        osc.connect(g);
        g.connect(ctx.destination);
        osc.start(now + st);
        osc.stop(now + st + 0.18);
      });
      const n = makeNoise(0.55);
      const hp = ctx.createBiquadFilter();
      hp.type = 'highpass';
      hp.frequency.setValueAtTime(4200, now + 0.42);
      const ng = ctx.createGain();
      ng.gain.setValueAtTime(vol * 0.45, now + 0.42);
      ng.gain.exponentialRampToValueAtTime(0.001, now + 0.95);
      n.connect(hp);
      hp.connect(ng);
      ng.connect(ctx.destination);
      n.start(now + 0.42);
      break;
    }
    case 'cash': {
      [2093, 2637].forEach((f, i) => {
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = 'sine';
        osc.frequency.setValueAtTime(f, now + 0.08 + i * 0.04);
        g.gain.setValueAtTime(vol * 0.38, now + 0.08 + i * 0.04);
        g.gain.exponentialRampToValueAtTime(0.001, now + 0.78);
        osc.connect(g);
        g.connect(ctx.destination);
        osc.start(now + 0.08 + i * 0.04);
        osc.stop(now + 0.8);
      });
      break;
    }
    case 'error': {
      [
        [220, 0, 0.2],
        [155.56, 0.22, 0.3],
      ].forEach(([f, st, dur]) => {
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = 'sawtooth';
        osc.frequency.setValueAtTime(f, now + st);
        g.gain.setValueAtTime(vol * 0.35, now + st);
        g.gain.exponentialRampToValueAtTime(0.001, now + st + dur);
        osc.connect(g);
        g.connect(ctx.destination);
        osc.start(now + st);
        osc.stop(now + st + dur + 0.02);
      });
      break;
    }
    case 'victory': {
      [
        [523.25, 0, 0.14],
        [659.25, 0.14, 0.14],
        [783.99, 0.28, 0.14],
        [1046.5, 0.42, 0.5],
      ].forEach(([f, st, dur]) => {
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = 'triangle';
        osc.frequency.setValueAtTime(f, now + st);
        g.gain.setValueAtTime(vol * 0.42, now + st);
        g.gain.exponentialRampToValueAtTime(0.001, now + st + dur);
        osc.connect(g);
        g.connect(ctx.destination);
        osc.start(now + st);
        osc.stop(now + st + dur + 0.02);
      });
      break;
    }
    case 'laser': {
      const osc = ctx.createOscillator();
      const g = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(1900, now);
      osc.frequency.exponentialRampToValueAtTime(160, now + 0.38);
      g.gain.setValueAtTime(vol * 0.45, now);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.4);
      osc.connect(g);
      g.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.42);
      break;
    }
    case 'drumroll':
    case 'applause': {
      const dur = 1.3;
      const n = makeNoise(dur);
      const bp = ctx.createBiquadFilter();
      bp.type = 'bandpass';
      bp.frequency.setValueAtTime(preset === 'applause' ? 1400 : 650, now);
      const g = ctx.createGain();
      g.gain.setValueAtTime(0.01, now);
      g.gain.linearRampToValueAtTime(vol * 0.45, now + (preset === 'drumroll' ? 1.05 : 0.2));
      g.gain.exponentialRampToValueAtTime(0.001, now + dur);
      n.connect(bp);
      bp.connect(g);
      g.connect(ctx.destination);
      n.start(now);
      break;
    }
    default: {
      [880, 1318.5].forEach((f, i) => {
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = 'sine';
        osc.frequency.setValueAtTime(f, now + i * 0.05);
        g.gain.setValueAtTime(vol * 0.4, now + i * 0.05);
        g.gain.exponentialRampToValueAtTime(0.001, now + 0.55);
        osc.connect(g);
        g.connect(ctx.destination);
        osc.start(now + i * 0.05);
        osc.stop(now + 0.58);
      });
      return 620;
    }
  }
  return preset === 'sad-trombone' ? 1850 : preset === 'drumroll' || preset === 'applause' ? 1350 : 1050;
}
