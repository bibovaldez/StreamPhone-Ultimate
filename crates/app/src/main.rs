//! StreamPhone for the desktop.
//!
//! The same agent as the command-line program, wrapped the way a desktop app
//! is expected to be: a window with the editor, an icon in the notification
//! area that keeps it running after the window is closed, start with Windows,
//! and an installer.
//!
//! Memory optimization: the Edge WebView2 editor window is destroyed on close
//! (and never created at all on `--hidden` startup) so idle tray RAM drops
//! from ~200 MB to ~12–20 MB. Clicking the tray icon lazily recreates it, or
//! "Open Editor in Browser" opens the editor in the default browser with zero
//! WebView2 overhead.

// No console window behind the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::time::Duration;

use streamphone_agent::Options;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// Started by Windows at sign-in: stay in the notification area with zero WebView RAM.
const HIDDEN: &str = "--hidden";

/// Port the local editor listens on once the agent is ready (0 while starting).
static EDITOR_PORT: AtomicU16 = AtomicU16::new(0);
/// Set only when the user explicitly clicks Quit in the tray menu.
static QUITTING: AtomicBool = AtomicBool::new(false);

fn show(app: &AppHandle) {
    let mut found = false;
    for label in ["main", "problem"] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            found = true;
        }
    }
    if !found {
        let port = EDITOR_PORT.load(Ordering::SeqCst);
        if port != 0 {
            if let Ok(url) = format!("http://127.0.0.1:{port}/").parse() {
                open_window(app, "main", WebviewUrl::External(url));
            }
        }
    }
}

fn open_window(app: &AppHandle, label: &str, url: WebviewUrl) {
    let built = WebviewWindowBuilder::new(app, label, url)
        .title("StreamPhone Ultimate")
        .inner_size(1360.0, 840.0)
        .min_inner_size(1000.0, 640.0)
        // The editor's own background, so the window is not white while it loads.
        .background_color(tauri::window::Color(11, 11, 14, 255))
        .visible(true)
        .build();
    if let Err(err) = built {
        eprintln!("could not open the window: {err}");
    }
}

/// The tray menu: open, open in browser, start with the system, quit.
fn tray_texts(language: &str) -> [&'static str; 4] {
    match language {
        "cs" => ["Otevřít StreamPhone", "Otevřít editor v prohlížeči", "Spouštět po startu systému", "Ukončit"],
        "sk" => ["Otvoriť StreamPhone", "Otvoriť editor v prehliadači", "Spúšťať po štarte systému", "Ukončiť"],
        "de" => ["StreamPhone öffnen", "Editor im Browser öffnen", "Mit dem System starten", "Beenden"],
        "pl" => ["Otwórz StreamPhone", "Otwórz edytor w przeglądarce", "Uruchamiaj przy starcie systemu", "Zakończ"],
        "es" => ["Abrir StreamPhone", "Abrir editor en el navegador", "Iniciar con el sistema", "Salir"],
        "fr" => ["Ouvrir StreamPhone", "Ouvrir l'éditeur dans le navigateur", "Lancer au démarrage", "Quitter"],
        _ => ["Open StreamPhone", "Open Editor in Browser (Low RAM)", "Start with the system", "Quit"],
    }
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let [open_text, browser_text, autostart_text, quit_text] = tray_texts(streamphone_agent::language());
    let open = MenuItem::with_id(app, "open", open_text, true, None::<&str>)?;
    let browser = MenuItem::with_id(app, "browser", browser_text, true, None::<&str>)?;
    let starts = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart = CheckMenuItem::with_id(app, "autostart", autostart_text, true, starts, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit_text, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &browser, &autostart, &PredefinedMenuItem::separator(app)?, &quit])?;

    let mut icon = TrayIconBuilder::with_id("main")
        .tooltip("StreamPhone Ultimate")
        .menu(&menu)
        .show_menu_on_left_click(false);
    if let Some(image) = app.default_window_icon() {
        icon = icon.icon(image.clone());
    }
    icon.on_menu_event(move |app, event| match event.id().as_ref() {
        "open" => show(app),
        "browser" => {
            let port = EDITOR_PORT.load(Ordering::SeqCst);
            if port != 0 {
                streamphone_agent::open_url(&format!("http://127.0.0.1:{port}/"));
            }
        }
        "autostart" => {
            let launcher = app.autolaunch();
            let now = launcher.is_enabled().unwrap_or(false);
            let _ = if now { launcher.disable() } else { launcher.enable() };
            let _ = autostart.set_checked(launcher.is_enabled().unwrap_or(!now));
        }
        "quit" => {
            QUITTING.store(true, Ordering::SeqCst);
            app.exit(0);
        }
        _ => {}
    })
    .on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
            show(tray.app_handle());
        }
    })
    .build(app)?;
    Ok(())
}

fn main() {
    // Installed next to the agent's command-line program, but answer `hook`
    // and `report` here too, so either file works in a tool's settings.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if streamphone_agent::run_cli(&args) {
        return;
    }
    let hidden = args.iter().any(|arg| arg == HIDDEN);

    let app = tauri::Builder::default()
        // A second start only brings the running app forward (or lazily recreates its window).
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN])))
        .setup(move |app| {
            tray(app.handle())?;

            // Run the agent on Tauri's existing Tokio runtime instead of spawning a second runtime.
            let (ready, started) = tokio::sync::oneshot::channel::<u16>();
            tauri::async_runtime::spawn(async move {
                if let Err(err) = streamphone_agent::serve(Options::default(), Some(ready)).await {
                    eprintln!("the agent stopped: {err:#}");
                }
            });

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                match started.await {
                    Ok(port) => {
                        let editor_port = port.wrapping_add(1);
                        EDITOR_PORT.store(editor_port, Ordering::SeqCst);
                        // When started with `--hidden`, skip creating WebView2 altogether.
                        if !hidden {
                            if let Ok(url) = format!("http://127.0.0.1:{editor_port}/").parse() {
                                open_window(&handle, "main", WebviewUrl::External(url));
                            }
                        } else {
                            streamphone_agent::trim_memory();
                        }
                    }
                    // The agent ended before it could serve: say why.
                    Err(_) => open_window(&handle, "problem", WebviewUrl::App("index.html".into())),
                }
            });
            Ok(())
        })
        // Let the window actually close and destroy its WebView2 processes to free ~160 MB RAM.
        // The tray keeps running via `RunEvent::ExitRequested` below.
        .on_window_event(|window, event| {
            if let WindowEvent::Destroyed = event {
                if window.label() == "main" {
                    tauri::async_runtime::spawn(async {
                        tokio::time::sleep(Duration::from_millis(400)).await;
                        streamphone_agent::trim_memory();
                    });
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("the app could not start");

    app.run(|_app_handle, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            if !QUITTING.load(Ordering::SeqCst) {
                api.prevent_exit();
            }
        }
    });
}
