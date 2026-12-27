//! Live synced lyrics provider (`media.lyrics`) backed by LRCLIB (free, no API key),
//! with YouTube Music / YouTube title & artist cleanup so tracks from Chrome, Edge,
//! YouTube Music, and Spotify match reliably.

use crate::protocol::{LyricLine, MediaLyrics};

pub const MEDIA_LYRICS: &str = "media.lyrics";

/// Cleans common YouTube / YouTube Music suffixes so lyrics lookups match cleanly.
pub fn clean_track_meta(raw_title: &str, raw_artist: &str) -> (String, String) {
    let mut title = raw_title.trim().to_owned();
    let mut artist = raw_artist.trim().to_owned();

    // YouTube Music sometimes sets artist to "Channel Name - Topic" or "Artist - Album".
    if let Some(stripped) = artist.strip_suffix("- Topic").or_else(|| artist.strip_suffix("– Topic")) {
        artist = stripped.trim().to_owned();
    }
    if let Some((left, _)) = artist.split_once(" - ") {
        if !left.trim().is_empty() {
            artist = left.trim().to_owned();
        }
    }
    if artist.ends_with("VEVO") && artist.len() > 4 {
        artist = artist[..artist.len() - 4].trim().to_owned();
    }

    // Strip common bracketed YouTube tags like "(Official Video)", "[Lyrics]", "(Audio)", etc.
    for (open, close) in [('(', ')'), ('[', ']')] {
        loop {
            let Some(start) = title.find(open) else { break };
            let Some(rel_end) = title[start + 1..].find(close) else { break };
            let end = start + 1 + rel_end;
            let inner = title[start + 1..end].to_ascii_lowercase();
            let is_noise = inner.contains("official")
                || inner.contains("video")
                || inner.contains("audio")
                || inner.contains("lyric")
                || inner.contains("visualizer")
                || inner.contains("hd")
                || inner.contains("4k")
                || inner.contains("mv")
                || inner.contains("remaster");
            if is_noise {
                title.replace_range(start..=end, " ");
            } else {
                break;
            }
        }
    }

    // Collapse extra whitespace.
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let artist = artist.split_whitespace().collect::<Vec<_>>().join(" ");
    (title, artist)
}

/// Parses an LRC-formatted string (`[mm:ss.xx] line text`) into sorted timed lines.
pub fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let mut rest = line.trim();
        let mut timestamps = Vec::new();
        while let Some(after_open) = rest.strip_prefix('[') {
            let Some(close) = after_open.find(']') else { break };
            let tag = &after_open[..close];
            if let Some(ms) = parse_lrc_timestamp(tag) {
                timestamps.push(ms);
                rest = after_open[close + 1..].trim_start();
            } else {
                break;
            }
        }
        if timestamps.is_empty() {
            continue;
        }
        let text = rest.trim().to_owned();
        for time_ms in timestamps {
            lines.push(LyricLine {
                time_ms,
                text: text.clone(),
            });
        }
    }
    lines.sort_by_key(|l| l.time_ms);
    lines
}

fn parse_lrc_timestamp(tag: &str) -> Option<u64> {
    let (min_str, sec_part) = tag.split_once(':')?;
    let mins: u64 = min_str.trim().parse().ok()?;
    let (sec_str, frac_str) = match sec_part.split_once('.') {
        Some((s, f)) => (s, f),
        None => (sec_part, "0"),
    };
    let secs: u64 = sec_str.trim().parse().ok()?;
    let frac_clean = frac_str.trim();
    let frac_ms: u64 = match frac_clean.len() {
        0 => 0,
        1 => frac_clean.parse::<u64>().ok()? * 100,
        2 => frac_clean.parse::<u64>().ok()? * 10,
        _ => frac_clean[..3].parse::<u64>().ok()?,
    };
    Some(mins * 60_000 + secs * 1000 + frac_ms)
}

pub fn empty(track_key: &str, title: &str, artist: &str) -> MediaLyrics {
    MediaLyrics {
        track_key: track_key.to_owned(),
        title: title.to_owned(),
        artist: artist.to_owned(),
        synced: false,
        lines: Vec::new(),
        plain: None,
        available: false,
    }
}

#[cfg(feature = "https")]
pub fn fetch_blocking(
    track_key: &str,
    raw_title: &str,
    raw_artist: &str,
    duration_ms: u64,
) -> MediaLyrics {
    use serde_json::Value;
    use std::time::Duration;

    let (title, artist) = clean_track_meta(raw_title, raw_artist);
    if title.is_empty() {
        return empty(track_key, raw_title, raw_artist);
    }

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(Duration::from_secs(5))
        .user_agent("StreamPhone-Ultimate/2.1 (https://github.com/bibovaldez/StreamPhone-Ultimate)")
        .build();

    let extract = |item: &Value| -> Option<MediaLyrics> {
        let synced_raw = item.get("syncedLyrics").and_then(Value::as_str).unwrap_or("").trim();
        let plain_raw = item.get("plainLyrics").and_then(Value::as_str).unwrap_or("").trim();
        let lines = if !synced_raw.is_empty() {
            parse_lrc(synced_raw)
        } else {
            Vec::new()
        };
        let synced = !lines.is_empty();
        let plain = if !plain_raw.is_empty() {
            Some(plain_raw.to_owned())
        } else {
            None
        };
        if !synced && plain.is_none() {
            return None;
        }
        Some(MediaLyrics {
            track_key: track_key.to_owned(),
            title: title.clone(),
            artist: artist.clone(),
            synced,
            lines,
            plain,
            available: true,
        })
    };

    // 1. Exact lookup via /api/get when both artist and title are known.
    if !artist.is_empty() {
        let t_enc = crate::weather::url_encode(&title);
        let a_enc = crate::weather::url_encode(&artist);
        let mut url = format!("https://lrclib.net/api/get?track_name={t_enc}&artist_name={a_enc}");
        if duration_ms > 5_000 {
            url.push_str(&format!("&duration={}", duration_ms / 1000));
        }
        if let Ok(resp) = agent.get(&url).call() {
            if let Ok(json) = resp.into_json::<Value>() {
                if let Some(found) = extract(&json) {
                    return found;
                }
            }
        }
    }

    // 2. Fuzzy search fallback via /api/search?q=...
    let query = if artist.is_empty() {
        title.clone()
    } else {
        format!("{artist} {title}")
    };
    let q_enc = crate::weather::url_encode(&query);
    let search_url = format!("https://lrclib.net/api/search?q={q_enc}");
    if let Ok(resp) = agent.get(&search_url).call() {
        if let Ok(Value::Array(items)) = resp.into_json::<Value>() {
            // Prefer the first entry with synced lyrics, else first with plain lyrics.
            for item in &items {
                if let Some(found) = extract(item) {
                    if found.synced {
                        return found;
                    }
                }
            }
            for item in &items {
                if let Some(found) = extract(item) {
                    return found;
                }
            }
        }
    }

    empty(track_key, &title, &artist)
}

#[cfg(not(feature = "https"))]
pub fn fetch_blocking(
    track_key: &str,
    raw_title: &str,
    raw_artist: &str,
    _duration_ms: u64,
) -> MediaLyrics {
    empty(track_key, raw_title, raw_artist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_youtube_music_noise() {
        let (t, a) = clean_track_meta("OUTFIT CHECK (Official Music Video) [HD]", "Grizzy Bub - Topic");
        assert_eq!(t, "OUTFIT CHECK");
        assert_eq!(a, "Grizzy Bub");

        let (t2, a2) = clean_track_meta("Song Name (feat. Guest) [Official Audio]", "Artist - Album Name");
        assert_eq!(t2, "Song Name (feat. Guest)");
        assert_eq!(a2, "Artist");
    }

    #[test]
    fn parses_synced_lrc_timestamps() {
        let raw = "[00:12.50] First line\n[01:02.345] Second line\n[ar:Artist]\n[00:05.00] Intro";
        let lines = parse_lrc(raw);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], LyricLine { time_ms: 5_000, text: "Intro".into() });
        assert_eq!(lines[1], LyricLine { time_ms: 12_500, text: "First line".into() });
        assert_eq!(lines[2], LyricLine { time_ms: 62_345, text: "Second line".into() });
    }
}
