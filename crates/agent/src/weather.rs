//! Weather provider (`system.weather`) backed by Open-Meteo (and ipwho.is when
//! no city is configured), gated behind the optional `https` feature.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::task::spawn_blocking;
use tokio::time::sleep;

use crate::protocol::{HourlyForecast, WeatherStats};
use crate::App;

pub const SYSTEM_WEATHER: &str = "system.weather";

const REFRESH_INTERVAL: Duration = Duration::from_secs(15 * 60);
const RETRY_INTERVAL: Duration = Duration::from_secs(60);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

pub fn unavailable(city: &str) -> WeatherStats {
    WeatherStats {
        available: false,
        temp_c: None,
        feels_like_c: None,
        high_c: None,
        low_c: None,
        condition: "Unavailable".to_owned(),
        icon: "cloudy".to_owned(),
        city: city.to_owned(),
        hourly: Vec::new(),
        updated_at: now_ms(),
    }
}

/// Formats an Open-Meteo ISO timestamp (`YYYY-MM-DDTHH:MM`) into `12 AM` / `11 PM`.
#[cfg_attr(not(any(feature = "https", test)), allow(dead_code))]
pub fn format_hour_label(iso: &str) -> String {
    let hour = iso
        .split('T')
        .nth(1)
        .and_then(|t| t.split(':').next())
        .and_then(|h| h.parse::<u8>().ok())
        .unwrap_or(0);
    match hour {
        0 => "12 AM".to_owned(),
        1..=11 => format!("{hour} AM"),
        12 => "12 PM".to_owned(),
        13..=23 => format!("{} PM", hour - 12),
        _ => "12 AM".to_owned(),
    }
}

/// Maps a WMO weather interpretation code (`0..=99`) to `(condition, icon)`.
#[cfg_attr(not(any(feature = "https", test)), allow(dead_code))]
pub fn wmo_summary(code: u8) -> (&'static str, &'static str) {
    match code {
        0 => ("Clear", "sun"),
        1 => ("Mostly Clear", "partly-cloudy"),
        2 => ("Partly Cloudy", "partly-cloudy"),
        3 => ("Overcast", "cloudy"),
        45 | 48 => ("Fog", "fog"),
        51 | 53 | 55 | 56 | 57 => ("Drizzle", "rain"),
        61 | 63 | 65 | 66 | 67 | 80 | 81 | 82 => ("Rain", "rain"),
        71 | 73 | 75 | 77 | 85 | 86 => ("Snow", "snow"),
        95 | 96 | 99 => ("Thunderstorm", "storm"),
        _ => ("Cloudy", "cloudy"),
    }
}

/// Percent-encodes a query component for UTF-8 URLs.
#[cfg_attr(not(any(feature = "https", test)), allow(dead_code))]
pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            b' ' => out.push_str("%20"),
            other => {
                use std::fmt::Write as _;
                let _ = write!(out, "%{other:02X}");
            }
        }
    }
    out
}

#[cfg(feature = "https")]
fn fetch_blocking(configured_city: &str) -> WeatherStats {
    use serde_json::Value;

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(6))
        .build();

    let city_trimmed = configured_city.trim();
    let coords: Option<(f64, f64, String)> = if !city_trimmed.is_empty() {
        let encoded = url_encode(city_trimmed);
        let geo_url = format!(
            "https://geocoding-api.open-meteo.com/v1/search?name={encoded}&count=1&format=json"
        );
        agent
            .get(&geo_url)
            .call()
            .ok()
            .and_then(|resp| resp.into_json::<Value>().ok())
            .and_then(|json| {
                let first = json.get("results")?.get(0)?;
                let lat = first.get("latitude")?.as_f64()?;
                let lon = first.get("longitude")?.as_f64()?;
                let name = first
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(city_trimmed)
                    .to_owned();
                Some((lat, lon, name))
            })
    } else {
        agent
            .get("https://ipwho.is/")
            .call()
            .ok()
            .and_then(|resp| resp.into_json::<Value>().ok())
            .and_then(|json| {
                if json.get("success").and_then(Value::as_bool) == Some(false) {
                    return None;
                }
                let lat = json.get("latitude")?.as_f64()?;
                let lon = json.get("longitude")?.as_f64()?;
                let city = json
                    .get("city")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .or_else(|| json.get("region").and_then(Value::as_str))
                    .unwrap_or("Local")
                    .to_owned();
                Some((lat, lon, city))
            })
    };

    let Some((lat, lon, resolved_city)) = coords else {
        return unavailable(city_trimmed);
    };

    let forecast_url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,apparent_temperature,weather_code&hourly=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=2"
    );

    let Ok(resp) = agent.get(&forecast_url).call() else {
        return unavailable(&resolved_city);
    };
    let Ok(json) = resp.into_json::<Value>() else {
        return unavailable(&resolved_city);
    };

    let current = json.get("current");
    let temp_c = current
        .and_then(|c| c.get("temperature_2m"))
        .and_then(Value::as_f64)
        .map(|v| (v as f32 * 10.0).round() / 10.0);
    let feels_like_c = current
        .and_then(|c| c.get("apparent_temperature"))
        .and_then(Value::as_f64)
        .map(|v| (v as f32 * 10.0).round() / 10.0);
    let code = current
        .and_then(|c| c.get("weather_code"))
        .and_then(Value::as_u64)
        .unwrap_or(3) as u8;
    let daily = json.get("daily");
    let high_c = daily
        .and_then(|d| d.get("temperature_2m_max"))
        .and_then(|a| a.get(0))
        .and_then(Value::as_f64)
        .map(|v| (v as f32 * 10.0).round() / 10.0);
    let low_c = daily
        .and_then(|d| d.get("temperature_2m_min"))
        .and_then(|a| a.get(0))
        .and_then(Value::as_f64)
        .map(|v| (v as f32 * 10.0).round() / 10.0);

    let (condition, icon) = wmo_summary(code);

    // Extract the next 4 hourly forecast slots starting from the current hour.
    let current_hour_prefix = current
        .and_then(|c| c.get("time"))
        .and_then(Value::as_str)
        .map(|s| s.chars().take(13).collect::<String>());
    let mut hourly = Vec::new();
    if let Some(h) = json.get("hourly") {
        let times = h.get("time").and_then(Value::as_array);
        let temps = h.get("temperature_2m").and_then(Value::as_array);
        let codes = h.get("weather_code").and_then(Value::as_array);
        if let (Some(times), Some(temps), Some(codes)) = (times, temps, codes) {
            let start = current_hour_prefix
                .as_deref()
                .and_then(|prefix| {
                    times
                        .iter()
                        .position(|t| t.as_str().is_some_and(|s| s.starts_with(prefix)))
                })
                .unwrap_or(0);
            for offset in 0..4 {
                let idx = start + offset;
                let Some(t_str) = times.get(idx).and_then(Value::as_str) else { break };
                let Some(temp) = temps.get(idx).and_then(Value::as_f64) else { continue };
                let h_code = codes.get(idx).and_then(Value::as_u64).unwrap_or(code as u64) as u8;
                let (_, h_icon) = wmo_summary(h_code);
                hourly.push(HourlyForecast {
                    time: if offset == 0 { "Now".to_owned() } else { format_hour_label(t_str) },
                    temp_c: (temp as f32 * 10.0).round() / 10.0,
                    icon: h_icon.to_owned(),
                });
            }
        }
    }

    WeatherStats {
        available: temp_c.is_some(),
        temp_c,
        feels_like_c,
        high_c,
        low_c,
        condition: condition.to_owned(),
        icon: icon.to_owned(),
        city: resolved_city,
        hourly,
        updated_at: now_ms(),
    }
}

#[cfg(not(feature = "https"))]
fn fetch_blocking(configured_city: &str) -> WeatherStats {
    unavailable(configured_city.trim())
}

pub fn spawn(app: Arc<App>) {
    tokio::spawn(weather_loop(app));
}

async fn weather_loop(app: Arc<App>) {
    let mut last_fetch: Option<Instant> = None;
    let mut last_city = String::new();
    let mut last_ok = false;

    loop {
        if app.hub.has_subscribers(SYSTEM_WEATHER) {
            let city = app
                .config
                .read()
                .unwrap()
                .extra
                .get("weatherCity")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_owned();

            let interval = if last_ok { REFRESH_INTERVAL } else { RETRY_INTERVAL };
            let due = last_fetch.is_none_or(|t| t.elapsed() >= interval) || city != last_city;

            if due {
                let query_city = city.clone();
                let stats = spawn_blocking(move || fetch_blocking(&query_city))
                    .await
                    .unwrap_or_else(|_| unavailable(&city));
                last_ok = stats.available;
                last_city = city;
                last_fetch = Some(Instant::now());
                app.hub.publish(SYSTEM_WEATHER, &stats);
            }
        } else {
            last_fetch = None;
            last_ok = false;
        }

        tokio::select! {
            _ = sleep(Duration::from_secs(3)) => {}
            _ = app.kick.notified() => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wmo_summary_maps_expected_codes() {
        assert_eq!(wmo_summary(0), ("Clear", "sun"));
        assert_eq!(wmo_summary(1), ("Mostly Clear", "partly-cloudy"));
        assert_eq!(wmo_summary(2), ("Partly Cloudy", "partly-cloudy"));
        assert_eq!(wmo_summary(3), ("Overcast", "cloudy"));
        assert_eq!(wmo_summary(45), ("Fog", "fog"));
        assert_eq!(wmo_summary(48), ("Fog", "fog"));
        assert_eq!(wmo_summary(51), ("Drizzle", "rain"));
        assert_eq!(wmo_summary(63), ("Rain", "rain"));
        assert_eq!(wmo_summary(80), ("Rain", "rain"));
        assert_eq!(wmo_summary(75), ("Snow", "snow"));
        assert_eq!(wmo_summary(85), ("Snow", "snow"));
        assert_eq!(wmo_summary(95), ("Thunderstorm", "storm"));
        assert_eq!(wmo_summary(99), ("Thunderstorm", "storm"));
    }

    #[test]
    fn url_encoding_escapes_spaces_and_symbols() {
        assert_eq!(url_encode("New York"), "New%20York");
        assert_eq!(url_encode("São Paulo"), "S%C3%A3o%20Paulo");
        assert_eq!(url_encode("Prague-1_a.b~"), "Prague-1_a.b~");
    }
}
