//! The editor: a page on the PC for changing the look and the buttons.
//!
//! It lives on its own port, which is never forwarded to the phone. The phone
//! can therefore still only press buttons; what a button launches can only be
//! changed from the PC itself.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde_json::{json, Value};

use crate::config::Config;
use crate::{server, App};

/// Largest wallpaper or font that can be uploaded.
const MAX_UPLOAD: usize = 25 * 1024 * 1024;

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/api/config", get(read_config).put(write_config))
        .route("/api/reset", post(reset_config))
        .route("/api/hook", post(hook))
        .route("/api/event", post(event))
        .route("/api/notify", post(push_notify))
        .route("/api/onair", post(set_onair))
        .route("/api/info", get(info))
        .route("/api/apps", get(discovered_apps))
        .route("/api/pairing", get(pairing_info).post(pairing_renew))
        .route("/api/firewall", post(open_firewall))
        .route("/api/discord", get(discord_bot).put(discord_token).delete(discord_forget))
        .route("/api/discord/open", post(discord_open))
        .route("/api/update", get(update_state))
        .route("/api/update/check", post(update_check))
        .route("/api/update/install", post(update_install))
        .route("/api/update/open", post(update_open))
        .route("/api/devices", get(devices))
        .route("/api/devices/{id}", axum::routing::delete(forget_device))
        .route("/api/assets", get(list_assets))
        .route("/api/assets/{*path}", put(upload_asset).delete(delete_asset))
        .route("/api/sounds/myinstants", get(server::sounds_myinstants))
        .route("/api/sounds/import", post(server::sounds_import))
        .route("/user/{*path}", get(server::user_file))
        .fallback(page)
        .layer(DefaultBodyLimit::max(MAX_UPLOAD))
        .layer(middleware::from_fn(local_only))
        .with_state(app)
}

/// Only pages served by this machine may use the editor: a website open in the
/// PC's browser must not be able to rewrite what the buttons launch.
async fn local_only(request: Request, next: Next) -> Response {
    if !server::is_trusted(request.headers()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}

fn failure(status: StatusCode, err: impl std::fmt::Display) -> Response {
    (status, Json(json!({ "error": err.to_string() }))).into_response()
}

async fn read_config(State(app): State<Arc<App>>) -> Response {
    Json(app.config.read().unwrap().clone()).into_response()
}

async fn write_config(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    let config: Config = match serde_json::from_value(body) {
        Ok(config) => config,
        Err(err) => return failure(StatusCode::BAD_REQUEST, err),
    };
    match crate::config::save(&app, config) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => failure(StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}")),
    }
}

/// `?lang=cs` names the fresh pages and buttons in that language.
async fn reset_config(State(app): State<Arc<App>>, Query(query): Query<std::collections::HashMap<String, String>>) -> Response {
    let mut config = Config::built_in();
    let language = query.get("lang").and_then(|code| crate::lang::supported(code)).unwrap_or_else(crate::lang::system);
    crate::lang::localize(&mut config, language);
    // Keep the language the user picked in the editor.
    if let Some(kept) = app.config.read().unwrap().extra.get("language") {
        config.extra.insert("language".to_owned(), kept.clone());
    }
    // The port is part of how the agent was started, not of the look.
    config.port = app.config.read().unwrap().port;
    match crate::config::save(&app, config.clone()) {
        Ok(()) => Json(config).into_response(),
        Err(err) => failure(StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}")),
    }
}

/// Claude Code's HTTP hooks post here. Being on this port, the endpoint is
/// reachable from the PC only: the phone cannot fake a session or a question.
///
/// Two shapes arrive: Claude Code posts the event itself; the `hook` command
/// wraps it as `{ "source": …, "event": … }` to say which tool it came from.
async fn hook(State(app): State<Arc<App>>, Json(mut body): Json<Value>) -> Response {
    let (source, event) = match body.get_mut("event").map(Value::take) {
        Some(event @ Value::Object(_)) => (body.get("source").and_then(Value::as_str).unwrap_or("claude").to_owned(), event),
        _ => ("claude".to_owned(), body),
    };
    match app.ai.hook(&app, &source, event).await {
        Some(answer) => Json(answer).into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}

/// A state reported by any tool or script (`streamphone-agent report`).
async fn event(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    app.ai.report(&app, body).await;
    StatusCode::NO_CONTENT.into_response()
}

/// Pushes a real-time notification + optional phone chime to connected dashboards (`POST /api/notify`).
async fn push_notify(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let title: String = body.get("title").and_then(Value::as_str).unwrap_or("StreamPhone Alert").chars().take(80).collect();
    let msg: String = body.get("body").and_then(Value::as_str).unwrap_or("").chars().take(240).collect();
    let level = body.get("level").and_then(Value::as_str).unwrap_or("info").to_owned();
    let sound = body.get("sound").and_then(Value::as_str).map(ToOwned::to_owned);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    let payload = crate::protocol::PhoneNotification {
        id: NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::SeqCst),
        title: title.clone(),
        body: msg.clone(),
        level,
        sound,
        ts,
    };
    app.hub.publish(crate::providers::SYSTEM_NOTIFY, &payload);
    app.notifications.push_manual(&app, title, msg, ts);
    StatusCode::NO_CONTENT.into_response()
}

/// Toggles or sets the manual ON AIR indicator (`POST /api/onair`).
/// Accepts `{ "active": true, "label": "RECORDING" }` (or toggles when `active` is omitted).
async fn set_onair(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    {
        let mut oa = app.onair.lock().unwrap();
        match body.get("active").and_then(Value::as_bool) {
            Some(v) => oa.active = v,
            None => oa.active = !oa.active,
        }
        if let Some(label) = body.get("label").and_then(Value::as_str) {
            let trimmed = label.trim();
            if !trimmed.is_empty() {
                oa.label = trimmed.chars().take(32).collect();
            }
        }
    }
    app.kick.notify_waiters();
    StatusCode::NO_CONTENT.into_response()
}

/// Where the agent lives, for the setup snippets the editor shows.
async fn info(State(app): State<Arc<App>>) -> Response {
    // Inside the desktop app the command-line program sits next to it.
    let exe = std::env::current_exe()
        .map(|own| {
            let cli = own.with_file_name(if cfg!(windows) { "streamphone-agent.exe" } else { "streamphone-agent" });
            if cli.is_file() { cli } else { own }
        })
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    Json(json!({ "version": env!("CARGO_PKG_VERSION"), "exe": exe, "port": app.port })).into_response()
}

/// Installed Windows Start Menu shortcuts and well-known quick targets for the app launcher picker.
async fn discovered_apps() -> Response {
    let apps = tokio::task::spawn_blocking(crate::platform::discover_apps).await.unwrap_or_default();
    Json(apps).into_response()
}

/// What the phone needs to pair over Wi-Fi: the address and a one-time code,
/// also as a QR code. Served on the PC-only port, so the code is only ever
/// shown on the PC's own screen.
///
/// A PC with several adapters (cable and Wi-Fi) has several addresses; the QR
/// code carries the one asked for with `?address=`, else the one the system
/// routes through.
async fn pairing_info(State(app): State<Arc<App>>, Query(query): Query<PairingQuery>) -> Response {
    let enabled = app.config.read().unwrap().wireless();
    let port = app.port;
    let (addresses, firewall) = tokio::task::spawn_blocking(move || (crate::pairing::lan_ips(), crate::platform::firewall_open(port)))
        .await
        .unwrap_or_default();
    let address = query.address.and_then(|asked| addresses.iter().copied().find(|ip| ip.to_string() == asked)).or(addresses.first().copied());
    let (code, seconds) = app.pairing.code();
    let scheme = if app.tls.is_some() { "https" } else { "http" };
    let fp = app.tls.as_ref().map(|t| t.fingerprint.as_str());
    let url = address.map(|ip| match fp {
        Some(fp) => format!("{scheme}://{ip}:{}/#pair={code}&fp={fp}", app.port),
        None => format!("{scheme}://{ip}:{}/#pair={code}", app.port),
    });
    let qr = url.as_deref().filter(|_| enabled).and_then(crate::pairing::qr_svg);
    Json(json!({
        "enabled": enabled,
        "tls": app.tls.is_some(),
        "fingerprint": fp,
        "address": address,
        "addresses": addresses,
        "port": app.port,
        "code": code,
        "seconds": seconds,
        "url": url,
        "qr": qr,
        // true: the port is allowed in; false: no rule of ours; null: not Windows.
        "firewall": firewall,
    }))
    .into_response()
}

#[derive(serde::Deserialize)]
struct PairingQuery {
    address: Option<String>,
}

async fn pairing_renew(State(app): State<Arc<App>>, query: Query<PairingQuery>) -> Response {
    app.pairing.renew_code();
    pairing_info(State(app), query).await
}

/// Lets phones on the local network through the Windows firewall to the
/// dashboard's port. Windows asks the person at the PC for administrator
/// rights; nothing happens without their yes.
async fn open_firewall(State(app): State<Arc<App>>) -> Response {
    let port = app.port;
    match tokio::task::spawn_blocking(move || crate::platform::open_firewall(port)).await {
        Ok(Ok(())) => Json(json!({ "ok": true })).into_response(),
        Ok(Err(err)) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

/// The Discord bot's state, for the editor. The token itself never leaves.
async fn discord_bot(State(app): State<Arc<App>>) -> Response {
    Json(app.discord.bot.report()).into_response()
}

#[derive(serde::Deserialize)]
struct TokenBody {
    token: String,
}

async fn discord_token(State(app): State<Arc<App>>, Json(body): Json<TokenBody>) -> Response {
    let token = body.token.trim().trim_start_matches("Bot ").trim().to_owned();
    if !crate::discord::valid_token(&token) {
        return (StatusCode::BAD_REQUEST, "this is not a Discord bot token").into_response();
    }
    match app.discord.bot.set_token(Some(token)) {
        Ok(()) => discord_bot(State(app)).await,
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, format!("the token was not saved: {err}")).into_response(),
    }
}

async fn discord_forget(State(app): State<Arc<App>>) -> Response {
    match app.discord.bot.set_token(None) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

#[derive(serde::Deserialize)]
struct OpenBody {
    what: String,
}

/// Opens Discord's page for creating the bot, or the one that invites it to a
/// server, in the PC's browser. Only these two addresses, built here.
async fn discord_open(State(app): State<Arc<App>>, Json(body): Json<OpenBody>) -> Response {
    let url = match body.what.as_str() {
        "portal" => Some("https://discord.com/developers/applications".to_owned()),
        "invite" => app.discord.bot.invite_url(),
        _ => None,
    };
    let Some(url) = url else { return StatusCode::NOT_FOUND.into_response() };
    match tokio::task::spawn_blocking(move || crate::platform::launch(&url, None)).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "the browser did not open").into_response(),
    }
}

/// Whether a newer StreamPhone is out, and what the user chose about updates.
async fn update_state(State(app): State<Arc<App>>) -> Response {
    Json(app.updates.report(&app)).into_response()
}

async fn update_check(State(app): State<Arc<App>>) -> Response {
    app.updates.check_now();
    StatusCode::NO_CONTENT.into_response()
}

/// Downloads the new installer from GitHub and starts it; the app then quits.
async fn update_install(State(app): State<Arc<App>>) -> Response {
    match app.updates.install().await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err).into_response(),
    }
}

/// Opens the release page in the PC's browser.
async fn update_open(State(app): State<Arc<App>>) -> Response {
    let Some(page) = app.updates.page() else { return StatusCode::NOT_FOUND.into_response() };
    match tokio::task::spawn_blocking(move || crate::platform::launch(&page, None)).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "the browser did not open").into_response(),
    }
}

async fn devices(State(app): State<Arc<App>>) -> Response {
    Json(app.pairing.list()).into_response()
}

async fn forget_device(State(app): State<Arc<App>>, Path(id): Path<String>) -> Response {
    if app.pairing.remove(&id) { StatusCode::NO_CONTENT.into_response() } else { StatusCode::NOT_FOUND.into_response() }
}

/// Files in the assets folder, one level of subfolders deep.
async fn list_assets(State(app): State<Arc<App>>) -> Response {
    let root = app.assets_dir();
    let mut files: Vec<Value> = Vec::new();
    let mut pending = vec![(root.clone(), 0)];
    while let Some((dir, depth)) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if depth < 1 {
                    pending.push((path, depth + 1));
                }
                continue;
            }
            let Ok(rel) = path.strip_prefix(&root) else { continue };
            let name = rel.to_string_lossy().replace('\\', "/");
            let Some(kind) = server::asset_kind(&name) else { continue };
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            files.push(json!({ "name": name, "kind": kind, "size": size }));
        }
    }
    files.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Json(files).into_response()
}

async fn upload_asset(State(app): State<Arc<App>>, Path(path): Path<String>, body: Bytes) -> Response {
    let Some(rel) = server::safe_relative(&path).filter(|_| server::asset_kind(&path).is_some()) else {
        return failure(StatusCode::BAD_REQUEST, "only images, fonts, and audio files can be stored");
    };
    let target = app.assets_dir().join(rel);
    let written = async {
        if let Some(dir) = target.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        tokio::fs::write(&target, &body).await
    };
    match written.await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => failure(StatusCode::INTERNAL_SERVER_ERROR, err),
    }
}

async fn delete_asset(State(app): State<Arc<App>>, Path(path): Path<String>) -> Response {
    let Some(rel) = server::safe_relative(&path).filter(|_| server::asset_kind(&path).is_some()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match tokio::fs::remove_file(app.assets_dir().join(rel)).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn page(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    server::embedded(if path.is_empty() { "editor.html" } else { path })
}
