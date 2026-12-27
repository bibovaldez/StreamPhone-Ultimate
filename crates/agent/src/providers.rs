//! Background loops that feed the hub. Each one idles while its topic has no
//! subscribers, so an unused widget costs nothing.

use std::collections::hash_map::DefaultHasher;
use std::collections::VecDeque;
use std::hash::{Hash, Hasher};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sysinfo::{Components, Disks, Networks, System};
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use crate::platform;
use crate::protocol::{DiskStats, LatencyStats, OnAirState, SystemStats, TelemetryHistory};
use crate::App;

pub const SYSTEM_STATS: &str = "system.stats";
pub const SYSTEM_LATENCY: &str = "system.latency";
pub const SYSTEM_WIFI: &str = "system.wifi";
pub const SYSTEM_FANS: &str = "system.fans";
pub const SYSTEM_NOTIFY: &str = "system.notify";
pub const SYSTEM_CONTROLS: &str = "system.controls";
pub const SYSTEM_WINDOWS: &str = "system.windows";
pub const SYSTEM_ONAIR: &str = "system.onair";
pub const MEDIA_NOW: &str = "media.now";
pub const AUDIO_VOLUME: &str = "audio.volume";

/// Fixed-capacity rolling ring buffer for sparkline telemetry history.
#[derive(Debug, Clone)]
pub struct StatsHistory {
    cpu: VecDeque<f32>,
    gpu: VecDeque<f32>,
    ram: VecDeque<f32>,
    net_rx: VecDeque<f32>,
    net_tx: VecDeque<f32>,
}

impl StatsHistory {
    pub const CAPACITY: usize = 60;

    pub fn new() -> Self {
        Self {
            cpu: VecDeque::with_capacity(Self::CAPACITY),
            gpu: VecDeque::with_capacity(Self::CAPACITY),
            ram: VecDeque::with_capacity(Self::CAPACITY),
            net_rx: VecDeque::with_capacity(Self::CAPACITY),
            net_tx: VecDeque::with_capacity(Self::CAPACITY),
        }
    }

    fn push_ring(buf: &mut VecDeque<f32>, val: f32) {
        if buf.len() >= Self::CAPACITY {
            buf.pop_front();
        }
        buf.push_back(if val.is_finite() { val } else { 0.0 });
    }

    pub fn push(&mut self, cpu: f32, gpu: f32, ram: f32, net_rx: f32, net_tx: f32) {
        Self::push_ring(&mut self.cpu, cpu);
        Self::push_ring(&mut self.gpu, gpu);
        Self::push_ring(&mut self.ram, ram);
        Self::push_ring(&mut self.net_rx, net_rx);
        Self::push_ring(&mut self.net_tx, net_tx);
    }

    pub fn clear(&mut self) {
        self.cpu.clear();
        self.gpu.clear();
        self.ram.clear();
        self.net_rx.clear();
        self.net_tx.clear();
    }

    pub fn snapshot(&self) -> TelemetryHistory {
        TelemetryHistory {
            cpu: self.cpu.iter().copied().collect(),
            gpu: self.gpu.iter().copied().collect(),
            ram: self.ram.iter().copied().collect(),
            net_rx: self.net_rx.iter().copied().collect(),
            net_tx: self.net_tx.iter().copied().collect(),
        }
    }
}

pub fn spawn(app: Arc<App>) {
    tokio::spawn(system_loop(app.clone()));
    tokio::spawn(media_loop(app.clone()));
    tokio::spawn(latency_loop(app.clone()));
    tokio::spawn(wifi_loop(app.clone()));
    tokio::spawn(fans_loop(app.clone()));
    tokio::spawn(controls_loop(app.clone()));
    tokio::spawn(windows_loop(app.clone()));
    tokio::spawn(onair_loop(app));
}

async fn system_loop(app: Arc<App>) {
    // Lazy-allocate OS collectors only while a phone subscribes so idle background RAM stays minimal.
    let mut collectors: Option<(System, Networks, Disks, Components)> = None;
    let mut last = Instant::now();
    let mut warm = false;
    let mut slow_tick: u32 = 0;
    let mut cached_gpu = None;
    let mut cached_battery = None;
    let mut history = StatsHistory::new();
    let hostname = System::host_name();

    loop {
        let interval_ms = app
            .config
            .read()
            .unwrap()
            .extra
            .get("statsIntervalMs")
            .and_then(|v| v.as_u64())
            .unwrap_or(1000)
            .clamp(250, 10_000);
        sleep(Duration::from_millis(interval_ms)).await;

        if !app.hub.has_subscribers(SYSTEM_STATS) {
            if warm || collectors.is_some() {
                warm = false;
                collectors = None;
                cached_gpu = None;
                cached_battery = None;
                history.clear();
            }
            continue;
        }

        let (sys, networks, disks, components) = collectors.get_or_insert_with(|| {
            (
                System::new(),
                Networks::new_with_refreshed_list(),
                Disks::new_with_refreshed_list(),
                Components::new_with_refreshed_list(),
            )
        });

        sys.refresh_cpu_usage();
        sys.refresh_memory();
        networks.refresh(true);
        let elapsed = last.elapsed().as_secs_f64().max(0.001);
        last = Instant::now();

        // CPU usage and network rates are deltas: the first sample after a
        // pause has nothing to compare against, so skip it.
        if !warm {
            warm = true;
            continue;
        }

        // Refresh slower sensors (disks, temps, GPU, battery) every 2nd tick to keep CPU overhead tiny.
        if slow_tick.is_multiple_of(2) {
            disks.refresh(true);
            components.refresh(true);
            cached_battery = spawn_blocking(platform::battery_stats).await.ok().flatten();
            cached_gpu = spawn_blocking(platform::gpu_stats).await.ok().flatten();
        }
        slow_tick = slow_tick.wrapping_add(1);

        let mut rx = 0u64;
        let mut tx = 0u64;
        let mut active_net: Option<(String, u64)> = None;
        for (name, n) in &*networks {
            let r = n.received();
            let t = n.transmitted();
            rx += r;
            tx += t;
            let traffic = r + t;
            let has_ip = n.ip_networks().iter().any(|ip| !ip.addr.is_loopback());
            if has_ip && active_net.as_ref().is_none_or(|(_, best)| traffic > *best) {
                active_net = Some((name.clone(), traffic));
            }
        }

        // Real CPU temperature if hardware exposes it via OS thermal sensors; otherwise None.
        let cpu_temp_c = components
            .iter()
            .find(|c| {
                let l = c.label().to_ascii_lowercase();
                l.contains("cpu")
                    || l.contains("package")
                    || l.contains("core")
                    || l.contains("tctl")
                    || l.contains("tdie")
                    || l.contains("ccd")
            })
            .and_then(|c| c.temperature())
            .filter(|t| *t > 0.0 && *t < 150.0)
            .map(|t| (t * 10.0).round() / 10.0);

        let disk_list: Vec<DiskStats> = disks
            .iter()
            .filter(|d| d.total_space() > 0)
            .take(6)
            .map(|d| {
                let total = d.total_space();
                let used = total.saturating_sub(d.available_space());
                DiskStats {
                    name: d.name().to_string_lossy().into_owned(),
                    mount: d.mount_point().to_string_lossy().into_owned(),
                    used,
                    total,
                }
            })
            .collect();

        let cpu_pct = (sys.global_cpu_usage() * 10.0).round() / 10.0;
        let mem_used = sys.used_memory();
        let mem_total = sys.total_memory();
        let ram_pct = if mem_total > 0 {
            (((mem_used as f64 / mem_total as f64) * 1000.0).round() / 10.0) as f32
        } else {
            0.0
        };
        let gpu_pct = cached_gpu.as_ref().and_then(|g| g.usage_pct).unwrap_or(0.0);
        let net_rx = (rx as f64 / elapsed) as u64;
        let net_tx = (tx as f64 / elapsed) as u64;
        history.push(cpu_pct, gpu_pct, ram_pct, net_rx as f32, net_tx as f32);
        let net_latency_ms = *app.latest_ping_ms.lock().unwrap();

        app.hub.publish(
            SYSTEM_STATS,
            &SystemStats {
                hostname: hostname.clone(),
                cpu: cpu_pct,
                cpu_temp_c,
                mem_used,
                mem_total,
                mem_available: sys.available_memory(),
                net_rx,
                net_tx,
                net_connected: active_net.is_some(),
                net_name: active_net.map(|(n, _)| n),
                net_latency_ms,
                gpu: cached_gpu.clone(),
                disks: disk_list,
                battery: cached_battery.clone(),
                uptime_secs: System::uptime(),
                history: history.snapshot(),
            },
        );
    }
}

async fn media_loop(app: Arc<App>) {
    let mut track_key = String::new();
    let mut art_id: Option<String> = None;
    let mut art_retries = 0u8;
    let mut lyrics_key = String::new();

    loop {
        // Wake early after an action so the phone sees its effect right away.
        tokio::select! {
            _ = sleep(Duration::from_secs(1)) => {}
            _ = app.kick.notified() => sleep(Duration::from_millis(120)).await,
        }

        if app.hub.has_subscribers(AUDIO_VOLUME) {
            match spawn_blocking(platform::volume).await {
                Ok(Ok(volume)) => app.hub.publish(AUDIO_VOLUME, &Some(volume)),
                _ => app.hub.publish(AUDIO_VOLUME, &None::<()>),
            }
        }

        let need_media = app.hub.has_subscribers(MEDIA_NOW);
        let need_lyrics = app.hub.has_subscribers(crate::lyrics::MEDIA_LYRICS);

        if !need_media && !need_lyrics {
            if art_id.is_some() {
                track_key.clear();
                art_id = None;
                *app.art.lock().unwrap() = None;
            }
            lyrics_key.clear();
            continue;
        }
        let mut media = match spawn_blocking(platform::media_now).await {
            Ok(Ok(media)) => media,
            Ok(Err(err)) => {
                tracing::debug!("media: {err:#}");
                None
            }
            Err(_) => None,
        };

        if let Some(now) = media.as_mut() {
            let key = format!("{}\u{1f}{}\u{1f}{}\u{1f}{}", now.app, now.title, now.artist, now.album);
            if key != track_key {
                track_key = key;
                art_id = None;
                art_retries = 5;
            }
            // Players often publish the cover a moment after the title changes.
            if need_media && art_id.is_none() && art_retries > 0 {
                art_retries -= 1;
                if let Ok(Ok(Some(bytes))) = spawn_blocking(platform::media_art).await {
                    let mut hasher = DefaultHasher::new();
                    track_key.hash(&mut hasher);
                    bytes.len().hash(&mut hasher);
                    let id = format!("{:016x}", hasher.finish());
                    *app.art.lock().unwrap() = Some((id.clone(), bytes));
                    art_id = Some(id);
                }
            }
            now.art = art_id.clone();

            if need_lyrics && lyrics_key != track_key && !now.title.trim().is_empty() {
                lyrics_key = track_key.clone();
                let app_clone = app.clone();
                let fetch_key = track_key.clone();
                let title = now.title.clone();
                let artist = now.artist.clone();
                let dur = now.duration_ms;
                tokio::spawn(async move {
                    let res = spawn_blocking(move || crate::lyrics::fetch_blocking(&fetch_key, &title, &artist, dur))
                        .await
                        .unwrap_or_else(|_| crate::lyrics::empty("", "", ""));
                    app_clone.hub.publish(crate::lyrics::MEDIA_LYRICS, &res);
                });
            }
        } else {
            if art_id.is_some() {
                *app.art.lock().unwrap() = None;
            }
            track_key.clear();
            art_id = None;
            if need_lyrics && !lyrics_key.is_empty() {
                lyrics_key.clear();
                app.hub.publish(crate::lyrics::MEDIA_LYRICS, &crate::lyrics::empty("", "", ""));
            }
        }

        if need_media {
            app.hub.publish(MEDIA_NOW, &media);
        }
    }
}

/// Real internet TCP latency monitor (measures real RTT to Cloudflare 1.1.1.1:443 / Google 8.8.8.8:443).
async fn latency_loop(app: Arc<App>) {
    let mut window: VecDeque<Option<f32>> = VecDeque::with_capacity(20);
    loop {
        sleep(Duration::from_secs(2)).await;
        let sub_latency = app.hub.has_subscribers(SYSTEM_LATENCY);
        let sub_stats = app.hub.has_subscribers(SYSTEM_STATS);
        if !sub_latency && !sub_stats {
            window.clear();
            *app.latest_ping_ms.lock().unwrap() = None;
            continue;
        }
        let target = app
            .config
            .read()
            .unwrap()
            .extra
            .get("pingTarget")
            .and_then(|v| v.as_str())
            .unwrap_or("1.1.1.1:443")
            .to_owned();
        let probe_target = target.clone();
        let sample = spawn_blocking(move || {
            let addr = probe_target.parse::<std::net::SocketAddr>().ok().or_else(|| "1.1.1.1:443".parse().ok())?;
            let start = Instant::now();
            match TcpStream::connect_timeout(&addr, Duration::from_millis(1800)) {
                Ok(_) => Some((start.elapsed().as_secs_f32() * 10000.0).round() / 10.0),
                Err(_) => None,
            }
        })
        .await
        .ok()
        .flatten();

        *app.latest_ping_ms.lock().unwrap() = sample;
        if !sub_latency {
            continue;
        }

        if window.len() >= 20 {
            window.pop_front();
        }
        window.push_back(sample);

        let ok_vals: Vec<f32> = window.iter().filter_map(|&v| v).collect();
        let total = window.len().max(1) as f32;
        let loss_pct = (((window.len() - ok_vals.len()) as f32 / total) * 1000.0).round() / 10.0;
        let min_ms = ok_vals.iter().copied().reduce(f32::min);
        let avg_ms = if ok_vals.is_empty() {
            None
        } else {
            Some(((ok_vals.iter().sum::<f32>() / ok_vals.len() as f32) * 10.0).round() / 10.0)
        };
        let jitter_ms = if ok_vals.len() >= 2 {
            let diffs: f32 = ok_vals.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
            Some(((diffs / (ok_vals.len() - 1) as f32) * 10.0).round() / 10.0)
        } else {
            None
        };
        let quality = match sample {
            None => "Offline",
            Some(ms) if ms < 35.0 && loss_pct == 0.0 => "Excellent",
            Some(ms) if ms < 80.0 && loss_pct < 5.0 => "Good",
            Some(ms) if ms < 150.0 => "Fair",
            Some(_) => "Poor",
        }
        .to_owned();

        app.hub.publish(
            SYSTEM_LATENCY,
            &LatencyStats {
                host: target.split(':').next().unwrap_or("1.1.1.1").to_owned(),
                ping_ms: sample,
                min_ms,
                avg_ms,
                jitter_ms,
                loss_pct,
                quality,
                online: sample.is_some(),
            },
        );
    }
}

/// Real Windows Wi-Fi signal monitor (`netsh wlan show interfaces`), polled only while subscribed.
async fn wifi_loop(app: Arc<App>) {
    loop {
        sleep(Duration::from_secs(3)).await;
        if !app.hub.has_subscribers(SYSTEM_WIFI) {
            continue;
        }
        if let Ok(stats) = spawn_blocking(platform::wifi_stats).await {
            app.hub.publish(SYSTEM_WIFI, &stats);
        }
    }
}

/// Real fan speed monitor (NVIDIA / LibreHardwareMonitor / OpenHardwareMonitor / Win32_Fan), polled only while subscribed.
async fn fans_loop(app: Arc<App>) {
    loop {
        sleep(Duration::from_secs(4)).await;
        if !app.hub.has_subscribers(SYSTEM_FANS) {
            continue;
        }
        if let Ok(fans) = spawn_blocking(platform::fan_stats).await {
            app.hub.publish(SYSTEM_FANS, &fans);
        }
    }
}

/// Live system quick-control states (Wi-Fi, Bluetooth, DND, Brightness, Audio), polled while subscribed.
async fn controls_loop(app: Arc<App>) {
    loop {
        tokio::select! {
            _ = sleep(Duration::from_secs(2)) => {}
            _ = app.kick.notified() => sleep(Duration::from_millis(100)).await,
        }
        if !app.hub.has_subscribers(SYSTEM_CONTROLS) {
            continue;
        }
        if let Ok(state) = spawn_blocking(platform::controls_state).await {
            app.hub.publish(SYSTEM_CONTROLS, &state);
        }
    }
}

/// Real Windows taskbar running windows list, polled only while a Taskbar widget is visible.
async fn windows_loop(app: Arc<App>) {
    loop {
        tokio::select! {
            _ = sleep(Duration::from_millis(1200)) => {}
            _ = app.kick.notified() => sleep(Duration::from_millis(140)).await,
        }
        if !app.hub.has_subscribers(SYSTEM_WINDOWS) {
            continue;
        }
        if let Ok(list) = spawn_blocking(platform::running_windows).await {
            app.hub.publish(SYSTEM_WINDOWS, &list);
        }
    }
}

/// Checks Windows CapabilityAccessManager registry keys to see if any app is
/// actively using the microphone or webcam (`LastUsedTimeStop == 0`).
#[cfg(windows)]
fn detect_mic_cam_in_use() -> (bool, bool) {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_QWORD,
        REG_VALUE_TYPE,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn key_has_active_session(root: HKEY) -> bool {
        let mut idx = 0u32;
        let mut name_buf = [0u16; 256];
        loop {
            let mut len = name_buf.len() as u32;
            let err = RegEnumKeyExW(
                root,
                idx,
                windows::core::PWSTR(name_buf.as_mut_ptr()),
                &mut len,
                None,
                windows::core::PWSTR::null(),
                None,
                None,
            );
            if err.is_err() {
                break;
            }
            idx += 1;
            let sub_name = String::from_utf16_lossy(&name_buf[..len as usize]);
            let mut sub_key = HKEY::default();
            let sub_w = wide(&sub_name);
            if RegOpenKeyExW(root, PCWSTR(sub_w.as_ptr()), 0, KEY_READ, &mut sub_key).is_ok() {
                let active = if sub_name.eq_ignore_ascii_case("NonPackaged") {
                    key_has_active_session(sub_key)
                } else {
                    let mut val_type = REG_VALUE_TYPE::default();
                    let mut data = [0u8; 8];
                    let mut data_len = 8u32;
                    let start_w = wide("LastUsedTimeStart");
                    let stop_w = wide("LastUsedTimeStop");
                    let has_start = RegQueryValueExW(
                        sub_key,
                        PCWSTR(start_w.as_ptr()),
                        None,
                        Some(&mut val_type),
                        Some(data.as_mut_ptr()),
                        Some(&mut data_len),
                    )
                    .is_ok()
                        && val_type == REG_QWORD
                        && u64::from_le_bytes(data) > 0;
                    let mut stop_data = [0u8; 8];
                    let mut stop_len = 8u32;
                    let stop_zero = has_start
                        && RegQueryValueExW(
                            sub_key,
                            PCWSTR(stop_w.as_ptr()),
                            None,
                            Some(&mut val_type),
                            Some(stop_data.as_mut_ptr()),
                            Some(&mut stop_len),
                        )
                        .is_ok()
                        && val_type == REG_QWORD
                        && u64::from_le_bytes(stop_data) == 0;
                    stop_zero
                };
                let _ = RegCloseKey(sub_key);
                if active {
                    return true;
                }
            }
        }
        false
    }

    fn check_store(subpath: &str) -> bool {
        let path_w = wide(subpath);
        let mut hkey = HKEY::default();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(path_w.as_ptr()), 0, KEY_READ, &mut hkey).is_err() {
                return false;
            }
            let active = key_has_active_session(hkey);
            let _ = RegCloseKey(hkey);
            active
        }
    }

    let mic = check_store(r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone");
    let cam = check_store(r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam");
    (mic, cam)
}

#[cfg(not(windows))]
fn detect_mic_cam_in_use() -> (bool, bool) {
    (false, false)
}

pub fn publish_onair(app: &App, mic_in_use: bool, cam_in_use: bool) {
    let manual = app.onair.lock().unwrap().clone();
    let updated_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    let state = OnAirState {
        active: manual.active || mic_in_use || cam_in_use,
        manual: manual.active,
        mic_in_use,
        cam_in_use,
        label: manual.label,
        updated_at,
    };
    app.hub.publish(SYSTEM_ONAIR, &state);
}

/// Live ON AIR indicator (manual toggle + automatic Windows mic/camera usage detection).
async fn onair_loop(app: Arc<App>) {
    let mut last_state: Option<(bool, bool, bool, String)> = None;
    loop {
        if app.hub.has_subscribers(SYSTEM_ONAIR) {
            let (mic, cam) = spawn_blocking(detect_mic_cam_in_use).await.unwrap_or((false, false));
            let manual = app.onair.lock().unwrap().clone();
            let key = (manual.active, mic, cam, manual.label.clone());
            if last_state.as_ref() != Some(&key) {
                last_state = Some(key);
                publish_onair(&app, mic, cam);
            }
        } else {
            last_state = None;
        }
        tokio::select! {
            _ = sleep(Duration::from_millis(2200)) => {}
            _ = app.kick.notified() => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_history_caps_at_60_and_preserves_fifo_order() {
        let mut h = StatsHistory::new();
        for i in 0..75 {
            let v = i as f32;
            h.push(v, v * 0.5, v + 1.0, v * 100.0, v * 50.0);
        }
        let snap = h.snapshot();
        assert_eq!(snap.cpu.len(), StatsHistory::CAPACITY);
        assert_eq!(snap.gpu.len(), StatsHistory::CAPACITY);
        assert_eq!(snap.ram.len(), StatsHistory::CAPACITY);
        assert_eq!(snap.net_rx.len(), StatsHistory::CAPACITY);
        assert_eq!(snap.net_tx.len(), StatsHistory::CAPACITY);
        assert_eq!(snap.cpu.first().copied(), Some(15.0));
        assert_eq!(snap.cpu.last().copied(), Some(74.0));
        assert_eq!(snap.net_tx.first().copied(), Some(750.0));
        assert_eq!(snap.net_tx.last().copied(), Some(3700.0));

        h.clear();
        let empty = h.snapshot();
        assert!(empty.cpu.is_empty());
        assert!(empty.net_rx.is_empty());
    }
}
