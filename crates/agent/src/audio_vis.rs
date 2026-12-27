//! Real-time Windows WASAPI audio loopback spectrum & waveform analyzer.
//!
//! Captures live output audio from the default Windows render endpoint in
//! shared loopback mode (`AUDCLNT_STREAMFLAGS_LOOPBACK`) ONLY while at least
//! one dashboard widget subscribes to `audio.spectrum`. Releases WASAPI
//! immediately when unused (0% CPU, 0 MB RAM idle).

use std::sync::Arc;
use std::time::Duration;

use crate::protocol::AudioSpectrum;
use crate::App;

pub const AUDIO_SPECTRUM: &str = "audio.spectrum";

pub fn spawn(app: Arc<App>) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(250)).await;
            if !app.hub.has_subscribers(AUDIO_SPECTRUM) {
                continue;
            }
            let app_bg = app.clone();
            let _ = tokio::task::spawn_blocking(move || run_capture_loop(&app_bg)).await;
        }
    });
}

/// Computes 24 logarithmic frequency bands via real Goertzel DFT + 32 waveform samples.
fn analyze_pcm(samples: &[f32], sample_rate: f32) -> AudioSpectrum {
    const BANDS: usize = 24;
    const WAVE_PTS: usize = 32;

    if samples.is_empty() {
        return AudioSpectrum {
            bars: vec![0.0; BANDS],
            wave: vec![0.0; WAVE_PTS],
            peak: 0.0,
            active: false,
        };
    }

    // Take up to last 1024 mono samples for crisp low-latency spectrum analysis.
    let n = samples.len().min(1024);
    let slice = &samples[samples.len() - n..];

    let mut sum_sq = 0.0f32;
    let mut peak = 0.0f32;
    for &s in slice {
        let a = s.abs();
        if a > peak {
            peak = a;
        }
        sum_sq += s * s;
    }
    let rms = (sum_sq / n as f32).sqrt();

    // Downsample waveform to 32 points.
    let mut wave = Vec::with_capacity(WAVE_PTS);
    for i in 0..WAVE_PTS {
        let idx = (i * n) / WAVE_PTS;
        wave.push((slice[idx].clamp(-1.0, 1.0) * 1000.0).round() / 1000.0);
    }

    // Logarithmic center frequencies from 55 Hz to 14,000 Hz.
    let f_min = 55.0f32;
    let f_max = (sample_rate * 0.44).clamp(2000.0, 14_000.0);
    let mut bars = Vec::with_capacity(BANDS);
    let n_f = n as f32;

    // Pre-apply Hann window once instead of recomputing cos() inside every frequency band.
    let two_pi_over_n = 2.0 * std::f32::consts::PI / n_f;
    let windowed: Vec<f32> = slice
        .iter()
        .enumerate()
        .map(|(i, &x)| x * (0.5 * (1.0 - (two_pi_over_n * i as f32).cos())))
        .collect();

    for b in 0..BANDS {
        let ratio = b as f32 / (BANDS - 1) as f32;
        let freq = f_min * (f_max / f_min).powf(ratio);
        let omega = 2.0 * std::f32::consts::PI * freq / sample_rate;
        let coeff = 2.0 * omega.cos();
        let mut s0;
        let mut s1 = 0.0f32;
        let mut s2 = 0.0f32;

        // Hann-windowed Goertzel filter.
        for &xw in &windowed {
            s0 = xw + coeff * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        let power = (s1 * s1 + s2 * s2 - coeff * s1 * s2).max(0.0);
        let mag = power.sqrt() / (n_f * 0.25);
        // Gentle perceptual compression so highs and lows both read clearly.
        let shaped = (mag * (1.4 + ratio * 2.4)).powf(0.65).clamp(0.0, 1.0);
        bars.push((shaped * 1000.0).round() / 1000.0);
    }

    AudioSpectrum {
        bars,
        wave,
        peak: (peak.max(rms).clamp(0.0, 1.0) * 1000.0).round() / 1000.0,
        active: peak > 0.002,
    }
}

#[cfg(windows)]
fn run_capture_loop(app: &App) {
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator,
        AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    unsafe {
        let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _com_guard = ComGuard(hr.is_ok());

        let Ok(enumerator): Result<IMMDeviceEnumerator, _> = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) else {
            return;
        };
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) else {
            return;
        };
        let Ok(client) = device.Activate::<IAudioClient>(CLSCTX_ALL, None) else {
            return;
        };
        let Ok(fmt_ptr) = client.GetMixFormat() else {
            return;
        };
        if fmt_ptr.is_null() {
            return;
        }
        let fmt: WAVEFORMATEX = *fmt_ptr;
        let sample_rate = fmt.nSamplesPerSec.max(8000) as f32;
        let channels = fmt.nChannels.max(1) as usize;
        let bits = fmt.wBitsPerSample;
        let format_tag = fmt.wFormatTag;

        // 60ms buffer in 100ns units.
        let init_res = client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK,
            600_000,
            0,
            fmt_ptr,
            None,
        );
        CoTaskMemFree(Some(fmt_ptr as *const _));
        if init_res.is_err() {
            return;
        }

        let Ok(capture) = client.GetService::<IAudioCaptureClient>() else {
            return;
        };
        if client.Start().is_err() {
            return;
        }

        let mut ring: Vec<f32> = Vec::with_capacity(2048);
        let mut idle_ticks = 0u32;

        'capture: while app.hub.has_subscribers(AUDIO_SPECTRUM) {
            std::thread::sleep(Duration::from_millis(45));
            let mut got_audio = false;

            loop {
                let packet_frames = match capture.GetNextPacketSize() {
                    Ok(n) => n,
                    Err(_) => {
                        // Default audio device switched or invalidated: exit so outer loop re-acquires it.
                        break 'capture;
                    }
                };
                if packet_frames == 0 {
                    break;
                }
                let mut data_ptr = std::ptr::null_mut();
                let mut num_frames = 0u32;
                let mut flags = 0u32;
                if capture.GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None).is_err() {
                    break 'capture;
                }

                let frames = num_frames as usize;
                // Bit 1 (0x2) = AUDCLNT_BUFFERFLAGS_SILENT
                let silent = (flags & 0x2) != 0 || data_ptr.is_null();
                if silent {
                    ring.extend(std::iter::repeat_n(0.0f32, frames.min(1024)));
                } else if bits == 32 && (format_tag == 3 || format_tag == 0xFFFE) {
                    // 32-bit IEEE float (standard Windows WASAPI mix format).
                    let floats = std::slice::from_raw_parts(data_ptr as *const f32, frames * channels);
                    for frame in floats.chunks_exact(channels) {
                        let mono: f32 = frame.iter().copied().sum::<f32>() / channels as f32;
                        ring.push(mono);
                    }
                    got_audio = true;
                } else if bits == 16 {
                    let ints = std::slice::from_raw_parts(data_ptr as *const i16, frames * channels);
                    for frame in ints.chunks_exact(channels) {
                        let mono: f32 = frame.iter().map(|&v| v as f32 / 32768.0).sum::<f32>() / channels as f32;
                        ring.push(mono);
                    }
                    got_audio = true;
                }

                let _ = capture.ReleaseBuffer(num_frames);
            }

            if ring.len() > 2048 {
                let drain = ring.len() - 1024;
                ring.drain(..drain);
            }

            if got_audio {
                idle_ticks = 0;
                let spec = analyze_pcm(&ring, sample_rate);
                app.hub.publish(AUDIO_SPECTRUM, &spec);
            } else {
                idle_ticks = idle_ticks.saturating_add(1);
                if idle_ticks == 3 {
                    ring.clear();
                    app.hub.publish(AUDIO_SPECTRUM, &analyze_pcm(&[], sample_rate));
                }
            }
        }

        let _ = client.Stop();
    }
}

#[cfg(not(windows))]
fn run_capture_loop(app: &App) {
    app.hub.publish(AUDIO_SPECTRUM, &analyze_pcm(&[], 48_000.0));
    std::thread::sleep(Duration::from_secs(1));
}
