//! Tacticus Planner Link: a tray-only app that serves the game's progress file to the Tacticus Planner
//! web app on 127.0.0.1. It has no window; the web app's Link dialog does the explaining.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::Path;
use std::sync::Mutex;

use link_core::files::{self, AllowedFile};
use link_core::server::{self, RunningServer, ServerConfig};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, RunEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const PLANNER_URL: &str = "https://new.tacticusplanner.app";
const FIRST_RUN_MARKER: &str = "first-run-done";
const FIRST_RUN_NOTICE: &str = "It lives in the system tray and will start with Windows, so Tacticus \
Planner can find it when you sync. To turn that off, right-click the tray icon and untick Start with \
Windows.";

/// Keeps the endpoint alive for the app's lifetime.
struct Endpoint(#[allow(dead_code)] Mutex<Option<RunningServer>>);

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            enable_autostart_on_first_run(&handle);

            let game_dir = link_core::paths::game_data_dir();
            let started = server::start(ServerConfig::new(game_dir.clone()));
            let status = match &started {
                Ok(running) => status_line(game_dir.as_deref(), running.port),
                Err(error) => format!("Link could not start: {error}"),
            };
            app.manage(Endpoint(Mutex::new(started.ok())));

            let status_item = MenuItem::with_id(app, "status", status, false, None::<&str>)?;
            let open_item =
                MenuItem::with_id(app, "open", "Open Tacticus Planner", true, None::<&str>)?;
            let autostart_enabled = handle.autolaunch().is_enabled().unwrap_or(false);
            let autostart_item = CheckMenuItem::with_id(
                app,
                "autostart",
                "Start with Windows",
                true,
                autostart_enabled,
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;
            let menu = Menu::with_items(
                app,
                &[
                    &status_item,
                    &separator,
                    &open_item,
                    &autostart_item,
                    &quit_item,
                ],
            )?;

            let autostart_toggle = autostart_item.clone();
            let mut tray = TrayIconBuilder::with_id("link")
                .tooltip("Tacticus Planner Link")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "open" => {
                        let _ = app.opener().open_url(PLANNER_URL, None::<&str>);
                    }
                    "autostart" => {
                        let launcher = app.autolaunch();
                        let enabled = launcher.is_enabled().unwrap_or(false);
                        let _ = if enabled {
                            launcher.disable()
                        } else {
                            launcher.enable()
                        };
                        let _ =
                            autostart_toggle.set_checked(launcher.is_enabled().unwrap_or(false));
                    }
                    "quit" => app.exit(0),
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Tacticus Planner Link failed to start")
        .run(|_app, event| {
            // Link has no window: keep running until Quit.
            if let RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}

/// Start with Windows is on by default: enable it once, on the first run, and respect the player's
/// choice afterwards. The first run says so in a Windows notification, because the app changes the
/// player's startup settings (SignPath Foundation: "announce system changes").
fn enable_autostart_on_first_run(app: &AppHandle) {
    let Ok(dir) = app.path().app_data_dir() else {
        return;
    };
    let marker = dir.join(FIRST_RUN_MARKER);
    if marker.exists() {
        return;
    }
    let _ = app
        .notification()
        .builder()
        .title("Tacticus Planner Link is running")
        .body(FIRST_RUN_NOTICE)
        .show();
    let _ = app.autolaunch().enable();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(marker, b"");
}

fn status_line(game_dir: Option<&Path>, port: u16) -> String {
    let Some(dir) = game_dir else {
        return "Tacticus not found on this PC".into();
    };
    match files::file_status(dir, AllowedFile::UserProgression) {
        Ok(Some(status)) => match status.modified_at {
            Some(modified_at) => format!("Game file found ({modified_at}), port {port}"),
            None => format!("Game file found, port {port}"),
        },
        _ => "Tacticus not found on this PC".into(),
    }
}
