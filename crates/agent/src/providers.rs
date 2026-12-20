//! Background loops that feed the hub. Each one idles while its topic has no
//! subscribers, so an unused widget costs nothing.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};

use sysinfo::{Components, Disks, Networks, System};
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use crate::platform;
use crate::protocol::{DiskStats, SystemStats};
use crate::App;

pub const SYSTEM_STATS: &str = "system.stats";
pub const MEDIA_NOW: &str = "media.now";
pub const AUDIO_VOLUME: &str = "audio.volume";

pub fn spawn(app: Arc<App>) {
    tokio::spawn(system_loop(app.clone()));
    tokio::spawn(media_loop(app));
}

async fn system_loop(app: Arc<App>) {
    let mut sys = System::new();
    let mut networks = Networks::new_with_refreshed_list();
    let mut disks = Disks::new_with_refreshed_list();
    let mut components = Components::new_with_refreshed_list();
    let mut last = Instant::now();
    let mut warm = false;
    let mut slow_tick: u32 = 0;
    let mut cached_gpu = None;
    let mut cached_battery = None;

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
            if warm {
                warm = false;
                sys = System::new();
                cached_gpu = None;
                cached_battery = None;
            }
            continue;
        }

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
        if slow_tick % 2 == 0 {
            disks.refresh(true);
            components.refresh(true);
            cached_battery = spawn_blocking(platform::battery_stats).await.ok().flatten();
            cached_gpu = spawn_blocking(platform::gpu_stats).await.ok().flatten();
        }
        slow_tick = slow_tick.wrapping_add(1);

        let mut rx = 0u64;
        let mut tx = 0u64;
        let mut active_net: Option<(String, u64)> = None;
        for (name, n) in &networks {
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
                l.contains("cpu") || l.contains("package") || l.contains("core") || l.contains("tctl")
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

        app.hub.publish(
            SYSTEM_STATS,
            &SystemStats {
                cpu: (sys.global_cpu_usage() * 10.0).round() / 10.0,
                cpu_temp_c,
                mem_used: sys.used_memory(),
                mem_total: sys.total_memory(),
                mem_available: sys.available_memory(),
                net_rx: (rx as f64 / elapsed) as u64,
                net_tx: (tx as f64 / elapsed) as u64,
                net_connected: active_net.is_some(),
                net_name: active_net.map(|(n, _)| n),
                gpu: cached_gpu.clone(),
                disks: disk_list,
                battery: cached_battery.clone(),
                uptime_secs: System::uptime(),
            },
        );
    }
}

async fn media_loop(app: Arc<App>) {
    let mut track_key = String::new();
    let mut art_id: Option<String> = None;
    let mut art_retries = 0u8;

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

        if !app.hub.has_subscribers(MEDIA_NOW) {
            if art_id.is_some() {
                track_key.clear();
                art_id = None;
                *app.art.lock().unwrap() = None;
            }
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
            if art_id.is_none() && art_retries > 0 {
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
        } else {
            if art_id.is_some() {
                *app.art.lock().unwrap() = None;
            }
            track_key.clear();
            art_id = None;
        }

        app.hub.publish(MEDIA_NOW, &media);
    }
}
