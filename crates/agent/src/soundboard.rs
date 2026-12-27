//! Soundboard engine: plays local MP3/WAV sound effects on the PC speakers,
//! synthesizes built-in preset WAVs for zero-setup offline playback, and
//! browses/imports sound effects from MyInstants.com.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::Serialize;

const MAX_SOUND_BYTES: u64 = 5 * 1024 * 1024;
static NEXT_SLOT: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MyInstantItem {
    pub title: String,
    pub mp3_url: String,
    pub color: String,
}

/// Play a local asset file (inside `assets_dir`) or a built-in preset on PC speakers.
pub fn play(assets_dir: &Path, file: Option<&str>, preset: Option<&str>, volume: f32) -> Result<()> {
    let vol = volume.clamp(0.0, 1.0);
    if let Some(rel) = file.filter(|s| !s.trim().is_empty()) {
        let Some(safe) = crate::server::safe_relative(rel) else {
            bail!("invalid sound file path");
        };
        if crate::server::asset_kind(rel) != Some("audio") {
            bail!("not an audio file");
        }
        let full = assets_dir.join(safe);
        if full.is_file() {
            return play_path(&full, vol);
        }
        // Check bundled MP3s embedded in ui/dist/sfx/...
        if let Some(bytes) = crate::server::embedded_bytes(rel) {
            let dir = std::env::temp_dir().join("streamphone_sfx_bundled");
            fs::create_dir_all(&dir)?;
            let fname = safe
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("clip.mp3");
            let cached = dir.join(fname);
            if !cached.is_file() {
                fs::write(&cached, &bytes)?;
            }
            return play_path(&cached, vol);
        }
        bail!("sound file not found: {rel}");
    }

    if let Some(preset_id) = preset.filter(|s| !s.trim().is_empty()) {
        let wav = ensure_preset_wav(preset_id)?;
        return play_path(&wav, vol);
    }

    bail!("sound.play requires either file or preset")
}

#[cfg(windows)]
mod mci_worker {
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::sync::OnceLock;

    use anyhow::{bail, Context, Result};

    const SLOTS: usize = 8;

    enum MciCmd {
        Play {
            path: PathBuf,
            volume: f32,
            reply: mpsc::SyncSender<Result<()>>,
        },
        StopAll {
            reply: mpsc::SyncSender<Result<()>>,
        },
    }

    static TX: OnceLock<mpsc::Sender<MciCmd>> = OnceLock::new();

    fn sender() -> &'static mpsc::Sender<MciCmd> {
        TX.get_or_init(|| {
            let (tx, rx) = mpsc::channel::<MciCmd>();
            std::thread::Builder::new()
                .name("sp-mci".to_owned())
                .spawn(move || {
                    let mut next_slot: usize = 0;
                    while let Ok(cmd) = rx.recv() {
                        match cmd {
                            MciCmd::Play { path, volume, reply } => {
                                let res = play_on_thread(&path, volume, &mut next_slot);
                                let _ = reply.send(res);
                            }
                            MciCmd::StopAll { reply } => {
                                stop_all_on_thread();
                                let _ = reply.send(Ok(()));
                            }
                        }
                    }
                })
                .expect("failed to spawn MCI audio thread");
            tx
        })
    }

    pub fn play(path: PathBuf, volume: f32) -> Result<()> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        sender()
            .send(MciCmd::Play { path, volume, reply: reply_tx })
            .map_err(|_| anyhow::anyhow!("MCI audio worker stopped"))?;
        reply_rx.recv().map_err(|_| anyhow::anyhow!("MCI audio worker dropped reply"))?
    }

    pub fn stop_all() -> Result<()> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        sender()
            .send(MciCmd::StopAll { reply: reply_tx })
            .map_err(|_| anyhow::anyhow!("MCI audio worker stopped"))?;
        reply_rx.recv().map_err(|_| anyhow::anyhow!("MCI audio worker dropped reply"))?
    }

    fn stop_all_on_thread() {
        for i in 0..SLOTS {
            let alias = format!("sp_snd_{i}");
            let _ = mci_cmd(&format!("stop {alias}"));
            let _ = mci_cmd(&format!("close {alias}"));
        }
    }

    fn play_on_thread(path: &std::path::Path, volume: f32, next_slot: &mut usize) -> Result<()> {
        let slot = *next_slot % SLOTS;
        *next_slot = next_slot.wrapping_add(1);
        let alias = format!("sp_snd_{slot}");
        let _ = mci_cmd(&format!("stop {alias}"));
        let _ = mci_cmd(&format!("close {alias}"));

        let path_str = path.to_string_lossy().replace('"', "");
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let media_type = if ext == "wav" { "waveaudio" } else { "mpegvideo" };

        let open_cmd = format!("open \"{path_str}\" type {media_type} alias {alias}");
        if mci_cmd(&open_cmd).is_err() {
            mci_cmd(&format!("open \"{path_str}\" alias {alias}"))
                .with_context(|| format!("failed to open audio file {path_str}"))?;
        }

        let vol_1000 = (volume.clamp(0.0, 1.0) * 1000.0).round() as u32;
        let _ = mci_cmd(&format!("setaudio {alias} volume to {vol_1000}"));
        mci_cmd(&format!("play {alias} from 0"))
            .with_context(|| format!("failed to play audio file {path_str}"))?;
        Ok(())
    }

    #[link(name = "winmm")]
    extern "system" {
        fn mciSendStringW(
            lpsz_command: *const u16,
            lpsz_return_string: *mut u16,
            cch_return: u32,
            hwnd_callback: usize,
        ) -> u32;
    }

    fn mci_cmd(cmd: &str) -> Result<()> {
        let wide: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
        let code = unsafe { mciSendStringW(wide.as_ptr(), std::ptr::null_mut(), 0, 0) };
        if code == 0 {
            Ok(())
        } else {
            bail!("MCI error {code} for `{cmd}`")
        }
    }
}

/// Stop all currently playing soundboard clips on the PC.
pub fn stop_all() -> Result<()> {
    #[cfg(windows)]
    {
        mci_worker::stop_all()
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

#[cfg(windows)]
fn play_path(path: &Path, volume: f32) -> Result<()> {
    mci_worker::play(path.to_path_buf(), volume)
}

#[cfg(not(windows))]
fn play_path(_path: &Path, _volume: f32) -> Result<()> {
    Ok(())
}

// ---------------------------------------------------------------------------
// Built-in PCM WAV synthesizer (zero dependencies, cached in %TEMP%)
// ---------------------------------------------------------------------------

fn ensure_preset_wav(preset: &str) -> Result<PathBuf> {
    let clean: String = preset
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if clean.is_empty() {
        bail!("invalid preset id");
    }
    let dir = std::env::temp_dir().join("streamphone_sfx_v1");
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{clean}.wav"));
    if path.is_file() {
        return Ok(path);
    }
    let samples = synth_preset(&clean);
    let wav = encode_wav_16bit(&samples, 22050);
    fs::write(&path, wav)?;
    Ok(path)
}

fn encode_wav_16bit(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        let clamped = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&clamped.to_le_bytes());
    }
    out
}

fn synth_preset(id: &str) -> Vec<f32> {
    let sr = 22050.0_f32;
    let tau = std::f32::consts::TAU;
    let mut rng: u32 = 0x1234_5678;
    let mut noise = || -> f32 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        ((rng >> 16) as f32 / 32768.0) - 1.0
    };

    let saw = |phase: f32| -> f32 { 2.0 * (phase - (phase + 0.5).floor()) };

    match id {
        "airhorn" => {
            let dur = 1.05_f32;
            let n = (sr * dur) as usize;
            let mut buf = vec![0.0; n];
            let freqs = [392.0_f32, 493.88, 587.33, 783.99];
            for (i, out) in buf.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let env = if t < 0.02 {
                    t / 0.02
                } else if t < 0.85 {
                    1.0
                } else {
                    ((dur - t) / 0.2).max(0.0)
                };
                let vibrato = 1.0 + 0.008 * (tau * 18.0 * t).sin();
                let mut sum = 0.0;
                for &f in &freqs {
                    sum += saw(f * vibrato * t);
                }
                *out = (sum * 0.22 * env).tanh();
            }
            buf
        }
        "vine-boom" | "bruh" => {
            let dur = 1.1_f32;
            let n = (sr * dur) as usize;
            let mut buf = vec![0.0; n];
            let mut phase = 0.0_f32;
            let start_f = if id == "bruh" { 130.0 } else { 150.0 };
            let end_f = if id == "bruh" { 42.0 } else { 32.0 };
            for (i, out) in buf.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let f = end_f + (start_f - end_f) * (-t * 6.5).exp();
                phase += f / sr;
                let env = if t < 0.008 { t / 0.008 } else { (-t * 3.1).exp() };
                let hit = if t < 0.04 { noise() * (1.0 - t / 0.04) * 0.55 } else { 0.0 };
                *out = ((tau * phase).sin() * 1.35 * env + hit).tanh();
            }
            buf
        }
        "sad-trombone" => {
            let notes = [(293.66_f32, 0.0_f32, 0.34_f32), (277.18, 0.36, 0.34), (261.63, 0.72, 0.34), (246.94, 1.08, 0.75)];
            let dur = 1.9_f32;
            let mut buf = vec![0.0; (sr * dur) as usize];
            for (idx, &(f0, start, len)) in notes.iter().enumerate() {
                let s0 = (start * sr) as usize;
                let s1 = ((start + len) * sr).min(buf.len() as f32) as usize;
                let mut ph = 0.0_f32;
                for (j, sample) in buf[s0..s1].iter_mut().enumerate() {
                    let t = j as f32 / sr;
                    let f = if idx == 3 { f0 * (1.0 - 0.14 * (t / len)) } else { f0 };
                    ph += f / sr;
                    let env = (t / 0.03).min(1.0) * ((len - t) / 0.08).clamp(0.0, 1.0);
                    *sample += (saw(ph) * 0.45 + (tau * ph).sin() * 0.55) * 0.55 * env;
                }
            }
            buf
        }
        "rimshot" => {
            let dur = 1.0_f32;
            let mut buf = vec![0.0; (sr * dur) as usize];
            // Ba (tom) -> Dum (tom) -> Tss (cymbal)
            for &(start, f0) in &[(0.0_f32, 190.0_f32), (0.20, 135.0)] {
                let s0 = (start * sr) as usize;
                for j in 0..(0.18 * sr) as usize {
                    if s0 + j >= buf.len() { break; }
                    let t = j as f32 / sr;
                    let f = f0 * (-t * 7.0).exp().max(0.45);
                    buf[s0 + j] += (tau * f * t).sin() * (-t * 14.0).exp() * 0.8 + noise() * (-t * 28.0).exp() * 0.35;
                }
            }
            let c0 = (0.42 * sr) as usize;
            for j in 0..(0.55 * sr) as usize {
                if c0 + j >= buf.len() { break; }
                let t = j as f32 / sr;
                buf[c0 + j] += noise() * (-t * 6.0).exp() * 0.55;
            }
            buf
        }
        "cash" => {
            let dur = 0.85_f32;
            let mut buf = vec![0.0; (sr * dur) as usize];
            for (i, out) in buf.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let mut v = 0.0;
                if t < 0.12 {
                    v += noise() * (-t * 25.0).exp() * 0.35;
                }
                if t >= 0.10 {
                    let tb = t - 0.10;
                    v += ((tau * 2093.0 * tb).sin() * 0.5 + (tau * 2637.0 * tb).sin() * 0.45) * (-tb * 5.2).exp();
                }
                *out = v.clamp(-1.0, 1.0);
            }
            buf
        }
        "error" => {
            let dur = 0.55_f32;
            let mut buf = vec![0.0; (sr * dur) as usize];
            for (i, out) in buf.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let f = if t < 0.22 { 220.0 } else { 155.56 };
                let env = if t < 0.01 { t / 0.01 } else if t > 0.45 { (dur - t) / 0.1 } else { 1.0 };
                *out = (saw(f * t) * 0.45 + (tau * f * t).sin() * 0.35) * env.max(0.0);
            }
            buf
        }
        "victory" => {
            let notes = [(523.25_f32, 0.0_f32, 0.14_f32), (659.25, 0.14, 0.14), (783.99, 0.28, 0.14), (1046.5, 0.42, 0.52)];
            let mut buf = vec![0.0; (sr * 1.05) as usize];
            for &(f, start, len) in &notes {
                let s0 = (start * sr) as usize;
                let s1 = ((start + len) * sr).min(buf.len() as f32) as usize;
                for (j, sample) in buf[s0..s1].iter_mut().enumerate() {
                    let t = j as f32 / sr;
                    let env = (t / 0.015).min(1.0) * ((len - t) / 0.07).clamp(0.0, 1.0);
                    *sample += ((tau * f * t).sin() * 0.6 + saw(f * t) * 0.25) * env;
                }
            }
            buf
        }
        "laser" => {
            let dur = 0.42_f32;
            let mut buf = vec![0.0; (sr * dur) as usize];
            let mut ph = 0.0_f32;
            for (i, out) in buf.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let f = 1800.0 * (-t * 8.5).exp() + 180.0;
                ph += f / sr;
                *out = (tau * ph).sin() * (1.0 - t / dur) * 0.75;
            }
            buf
        }
        "drumroll" => {
            let dur = 1.4_f32;
            let mut buf = vec![0.0; (sr * dur) as usize];
            for (i, out) in buf.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let hit = ((t * 19.0).fract() < 0.28) as i32 as f32;
                let swell = 0.25 + 0.75 * (t / dur);
                *out = noise() * (0.25 + 0.75 * hit) * swell * 0.55;
            }
            buf
        }
        "applause" => {
            let dur = 1.5_f32;
            let mut buf = vec![0.0; (sr * dur) as usize];
            for (i, out) in buf.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let env = (t / 0.18).min(1.0) * ((dur - t) / 0.45).clamp(0.0, 1.0);
                let flutter = 0.65 + 0.35 * (tau * 13.0 * t).sin() * (tau * 21.0 * t).cos();
                *out = noise() * env * flutter * 0.5;
            }
            buf
        }
        _ => {
            // Crisp Apple-style ding / chime fallback
            let dur = 0.65_f32;
            let mut buf = vec![0.0; (sr * dur) as usize];
            for (i, out) in buf.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let env = (t / 0.01).min(1.0) * (-t * 6.5).exp();
                *out = ((tau * 880.0 * t).sin() * 0.55 + (tau * 1318.5 * t).sin() * 0.35) * env;
            }
            buf
        }
    }
}

// ---------------------------------------------------------------------------
// MyInstants.com browser & MP3 importer
// ---------------------------------------------------------------------------

#[cfg(feature = "https")]
pub fn browse_myinstants(query: Option<&str>, region: Option<&str>) -> Result<Vec<MyInstantItem>> {
    let url = match query.map(str::trim).filter(|q| !q.is_empty()) {
        Some(q) => format!("https://www.myinstants.com/en/search/?name={}", url_encode(q)),
        None => {
            let reg = region
                .map(str::trim)
                .filter(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_alphabetic()))
                .unwrap_or("tr");
            format!("https://www.myinstants.com/en/categories/sound%20effects/{reg}/")
        }
    };

    let resp = ureq::get(&url)
        .timeout(Duration::from_secs(10))
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) StreamPhone/2.0")
        .set("Accept", "text/html,application/xhtml+xml")
        .call()
        .with_context(|| format!("failed to fetch {url}"))?;

    let mut html = String::new();
    resp.into_reader().take(1_500_000).read_to_string(&mut html)?;
    Ok(parse_myinstants_html(&html))
}

#[cfg(not(feature = "https"))]
pub fn browse_myinstants(_query: Option<&str>, _region: Option<&str>) -> Result<Vec<MyInstantItem>> {
    bail!("HTTPS feature is disabled in this build")
}

#[cfg(feature = "https")]
pub fn import_sound(assets_dir: &Path, raw_url: &str, custom_name: Option<&str>) -> Result<(String, String)> {
    let trimmed = raw_url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        bail!("URL must start with https:// or http://");
    }

    let mut mp3_url = trimmed.to_owned();
    let mut inferred_title = custom_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    // If user pasted a MyInstants instant page URL instead of direct .mp3, extract the .mp3 URL.
    let lower = trimmed.to_ascii_lowercase();
    let is_direct_audio = lower.contains(".mp3") || lower.contains(".wav") || lower.contains(".ogg") || lower.contains(".m4a");
    if !is_direct_audio && lower.contains("myinstants.com") {
        let resp = ureq::get(trimmed)
            .timeout(Duration::from_secs(10))
            .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) StreamPhone/2.0")
            .call()
            .with_context(|| format!("failed to fetch MyInstants page {trimmed}"))?;
        let mut html = String::new();
        resp.into_reader().take(1_000_000).read_to_string(&mut html)?;
        let items = parse_myinstants_html(&html);
        if let Some(first) = items.into_iter().next() {
            mp3_url = first.mp3_url;
            if inferred_title.is_none() {
                inferred_title = Some(first.title);
            }
        } else if let Some(found) = extract_first_media_mp3(&html) {
            mp3_url = found;
        } else {
            bail!("could not find an MP3 sound on that MyInstants page");
        }
    }

    let resp = ureq::get(&mp3_url)
        .timeout(Duration::from_secs(15))
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) StreamPhone/2.0")
        .call()
        .with_context(|| format!("failed to download sound from {mp3_url}"))?;

    let mut bytes = Vec::new();
    resp.into_reader()
        .take(MAX_SOUND_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.is_empty() {
        bail!("downloaded audio file was empty");
    }
    if bytes.len() as u64 > MAX_SOUND_BYTES {
        bail!("audio file exceeds 5 MB limit");
    }

    let ext = if mp3_url.to_ascii_lowercase().contains(".wav") {
        "wav"
    } else if mp3_url.to_ascii_lowercase().contains(".ogg") {
        "ogg"
    } else if mp3_url.to_ascii_lowercase().contains(".m4a") {
        "m4a"
    } else {
        "mp3"
    };

    let base_name = inferred_title
        .clone()
        .or_else(|| {
            mp3_url
                .split('/')
                .next_back()
                .map(|s| s.split('?').next().unwrap_or(s))
                .map(|s| s.trim_end_matches(&format!(".{ext}")).replace(['-', '_'], " "))
        })
        .unwrap_or_else(|| "Sound".to_owned());

    let slug = sanitize_slug(&base_name);
    let sounds_dir = assets_dir.join("sounds");
    fs::create_dir_all(&sounds_dir)?;
    let filename = format!("{slug}.{ext}");
    fs::write(sounds_dir.join(&filename), &bytes)?;

    Ok((format!("sounds/{filename}"), base_name))
}

#[cfg(not(feature = "https"))]
pub fn import_sound(_assets_dir: &Path, _raw_url: &str, _custom_name: Option<&str>) -> Result<(String, String)> {
    bail!("HTTPS feature is disabled in this build")
}

fn sanitize_slug(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
        if out.len() >= 48 {
            break;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        format!("sfx-{}", NEXT_SLOT.fetch_add(1, Ordering::Relaxed))
    } else {
        trimmed.to_owned()
    }
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn extract_first_media_mp3(html: &str) -> Option<String> {
    let idx = html.find("/media/sounds/")?;
    let rest = &html[idx..];
    let end = rest.find(|c: char| matches!(c, '\'' | '"' | ')' | ' ' | '<' | '>'))?;
    let path = &rest[..end];
    if path.to_ascii_lowercase().ends_with(".mp3") {
        Some(format!("https://www.myinstants.com{path}"))
    } else {
        None
    }
}

pub fn parse_myinstants_html(html: &str) -> Vec<MyInstantItem> {
    let palette = [
        "#ef4444", "#f97316", "#eab308", "#22c55e", "#06b6d4", "#3b82f6", "#8b5cf6", "#ec4899",
    ];
    let mut items = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut pos = 0;

    while let Some(rel) = html[pos..].find("play('/media/sounds/") {
        let start = pos + rel + "play('".len();
        let rest = &html[start..];
        let Some(end_quote) = rest.find('\'') else {
            break;
        };
        let media_path = &rest[..end_quote];
        pos = start + end_quote;

        if !media_path.starts_with("/media/sounds/") {
            continue;
        }
        let mp3_url = format!("https://www.myinstants.com{media_path}");
        if !seen.insert(mp3_url.clone()) {
            continue;
        }

        // Look around the play() call (up to 400 bytes after) for title="..."
        let window_end = (pos + 420).min(html.len());
        let window = &html[pos..window_end];
        let title = extract_attr(window, "title=\"")
            .map(|t| {
                t.strip_prefix("Play ")
                    .unwrap_or(&t)
                    .strip_suffix(" sound")
                    .unwrap_or(&t)
                    .trim()
                    .to_owned()
            })
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| {
                media_path
                    .trim_start_matches("/media/sounds/")
                    .trim_end_matches(".mp3")
                    .replace(['-', '_'], " ")
            });

        // Look back up to 260 bytes for background-color:#...
        let back_start = pos.saturating_sub(260);
        let back = &html[back_start..pos];
        let color = extract_hex_color(back)
            .unwrap_or_else(|| palette[items.len() % palette.len()].to_owned());

        items.push(MyInstantItem {
            title: decode_html_entities(&title),
            mp3_url,
            color,
        });
        if items.len() >= 40 {
            break;
        }
    }
    items
}

fn extract_attr(s: &str, key: &str) -> Option<String> {
    let idx = s.find(key)?;
    let rest = &s[idx + key.len()..];
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

fn extract_hex_color(s: &str) -> Option<String> {
    let idx = s.rfind("background-color:")?;
    let rest = s[idx + "background-color:".len()..].trim_start();
    if let Some(hex) = rest.strip_prefix('#') {
        let code: String = hex.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        if code.len() == 6 || code.len() == 3 {
            return Some(format!("#{code}"));
        }
    }
    None
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_myinstants_buttons() {
        let sample = r#"
        <div class="instant">
          <div class="small-button-background" style="background-color:#FF0000;"></div>
          <button class="small-button" onclick="play('/media/sounds/vine-boom.mp3', 'loader', '1')" title="Play Vine Boom sound" type="button"></button>
        </div>
        <div class="instant">
          <div class="small-button-background" style="background-color:#00FF00;"></div>
          <button class="small-button" onclick="play('/media/sounds/bruh.mp3', 'loader', '2')" title="Play Bruh &amp; Bass sound" type="button"></button>
        </div>
        "#;
        let items = parse_myinstants_html(sample);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "Vine Boom");
        assert_eq!(items[0].mp3_url, "https://www.myinstants.com/media/sounds/vine-boom.mp3");
        assert_eq!(items[0].color, "#FF0000");
        assert_eq!(items[1].title, "Bruh & Bass");
    }

    #[test]
    fn synthesizes_valid_wav_header() {
        let samples = synth_preset("airhorn");
        let wav = encode_wav_16bit(&samples, 22050);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert!(wav.len() > 1000);
    }
}
