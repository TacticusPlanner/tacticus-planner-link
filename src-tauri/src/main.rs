//! Tacticus Planner Link: a tray-only app that serves the game's progress file to the Tacticus Planner
//! web app on 127.0.0.1. It has no window; the web app's Link dialog does the explaining.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod store_package;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use link_core::files::{self, AllowedFile};
use link_core::game_version;
use link_core::i18n::{self, Language, Texts};
use link_core::server::{self, RunningServer, ServerConfig};
use store_package::StorePackage;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, RunEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const PLANNER_URL: &str = "https://new.tacticusplanner.app";
/// Link never calls the internet itself: "Check for updates" opens the newest release in the browser
/// (the Store version opens the Store's updates page).
const RELEASES_URL: &str =
    "https://github.com/TacticusPlanner/tacticus-planner-link/releases/latest";
const FIRST_RUN_MARKER: &str = "first-run-done";
/// The tray icon: the Tacticus Planner badge without its lettering, which reads better at 16 px.
const TRAY_ICON: &[u8] = include_bytes!("../icons/tray.png");
/// How often the status line rereads the game file's write time.
const STATUS_REFRESH: Duration = Duration::from_secs(30);
/// Added to the Windows startup entry, so Link can tell a start with Windows from the player's own.
const AUTOSTART_ARG: &str = "--autostart";

/// Keeps the endpoint alive for the app's lifetime.
struct Endpoint(#[allow(dead_code)] Mutex<Option<RunningServer>>);

fn main() {
    tauri::Builder::default()
        // Starting Link again while it runs: say where it is, since nothing else shows.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_running_notice(app, system_texts());
        }))
        // The Windows startup entry passes AUTOSTART_ARG, so a start with Windows stays quiet.
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_ARG]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let texts = system_texts();
            let store = StorePackage::current();
            let first_run = enable_autostart_on_first_run(&handle, store.as_ref(), texts);
            let started_by_windows = match &store {
                Some(package) => package.started_by_windows(),
                None => std::env::args().any(|arg| arg == AUTOSTART_ARG),
            };
            if !first_run && !started_by_windows {
                show_running_notice(&handle, texts);
            }
            // Links installed before AUTOSTART_ARG have a startup entry without it: rewrite it.
            if store.is_none() && handle.autolaunch().is_enabled().unwrap_or(false) {
                let _ = handle.autolaunch().enable();
            }

            let game_dir = link_core::paths::game_data_dir();
            let started = server::start(ServerConfig::new(game_dir.clone()));
            let status = match &started {
                Ok(running) => status_line(texts, game_dir.as_deref(), running.port),
                Err(error) => texts.could_not_start(&error.to_string()),
            };
            let port = started.as_ref().ok().map(|running| running.port);
            app.manage(Endpoint(Mutex::new(started.ok())));

            let status_item = MenuItem::with_id(app, "status", status, false, None::<&str>)?;
            let version_item = MenuItem::with_id(
                app,
                "version",
                texts.version(link_core::LINK_VERSION),
                false,
                None::<&str>,
            )?;
            let game_version_item = MenuItem::with_id(
                app,
                "game-version",
                game_version_line(texts, game_dir.as_deref()),
                false,
                None::<&str>,
            )?;
            let open_item = MenuItem::with_id(app, "open", texts.open_planner, true, None::<&str>)?;
            let updates_item =
                MenuItem::with_id(app, "updates", texts.check_for_updates, true, None::<&str>)?;
            let autostart_enabled = starts_with_windows(&handle, store.as_ref());
            let autostart_item = CheckMenuItem::with_id(
                app,
                "autostart",
                texts.start_with_windows,
                true,
                autostart_enabled,
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(app, "quit", texts.quit, true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;
            let menu = Menu::with_items(
                app,
                &[
                    &status_item,
                    &game_version_item,
                    &version_item,
                    &separator,
                    &open_item,
                    &updates_item,
                    &autostart_item,
                ],
            )?;
            // Only an installed Link can be uninstalled (not `cargo run`): the installer build has
            // an uninstaller next to it, and Windows Settings removes the Store version.
            let uninstaller = uninstaller_path();
            if uninstaller.is_some() || store.is_some() {
                menu.append(&MenuItem::with_id(
                    app,
                    "uninstall",
                    texts.uninstall,
                    true,
                    None::<&str>,
                )?)?;
            }
            menu.append(&quit_item)?;

            // The game rewrites its file when it starts: keep the status line current.
            if let (Some(port), Some(dir)) = (port, game_dir.clone()) {
                let status_item = status_item.clone();
                let game_version_item = game_version_item.clone();
                thread::spawn(move || loop {
                    thread::sleep(STATUS_REFRESH);
                    let _ = status_item.set_text(status_line(texts, Some(&dir), port));
                    let _ = game_version_item.set_text(game_version_line(texts, Some(&dir)));
                });
            }

            let autostart_toggle = autostart_item.clone();
            let mut tray = TrayIconBuilder::with_id("link")
                .tooltip("Tacticus Planner Link")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "open" => {
                        let _ = app.opener().open_url(PLANNER_URL, None::<&str>);
                    }
                    "updates" => {
                        let url = match &store {
                            Some(_) => store_package::UPDATES_URL,
                            None => RELEASES_URL,
                        };
                        let _ = app.opener().open_url(url, None::<&str>);
                    }
                    "autostart" => {
                        let enable = !starts_with_windows(app, store.as_ref());
                        set_starts_with_windows(app, store.as_ref(), enable);
                        let _ =
                            autostart_toggle.set_checked(starts_with_windows(app, store.as_ref()));
                    }
                    "uninstall" => {
                        // The uninstaller asks first. Link keeps running so that a cancel
                        // leaves it in the tray; once the player confirms, the uninstaller's
                        // PREUNINSTALL hook (windows/hooks.nsh) stops Link before removing files.
                        if let Some(package) = &store {
                            let _ = app.opener().open_url(package.settings_url(), None::<&str>);
                        } else if let Some(path) = &uninstaller {
                            let _ = Command::new(path).spawn();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                });
            match Image::from_bytes(TRAY_ICON) {
                Ok(icon) => tray = tray.icon(icon),
                Err(_) => {
                    if let Some(icon) = app.default_window_icon() {
                        tray = tray.icon(icon.clone());
                    }
                }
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
/// player's startup settings. The Store package already declares its startup task as enabled.
/// Returns whether this was the first run.
fn enable_autostart_on_first_run(
    app: &AppHandle,
    store: Option<&StorePackage>,
    texts: &Texts,
) -> bool {
    let Ok(dir) = app.path().app_data_dir() else {
        return false;
    };
    let marker = dir.join(FIRST_RUN_MARKER);
    if marker.exists() {
        return false;
    }
    notify(app, texts.first_run_title, texts.first_run_body);
    if store.is_none() {
        let _ = app.autolaunch().enable();
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(marker, b"");
    true
}

fn starts_with_windows(app: &AppHandle, store: Option<&StorePackage>) -> bool {
    match store {
        Some(package) => package.starts_with_windows(),
        None => app.autolaunch().is_enabled().unwrap_or(false),
    }
}

fn set_starts_with_windows(app: &AppHandle, store: Option<&StorePackage>, on: bool) {
    match store {
        Some(package) => {
            // Windows keeps the player's own "off": only Settings can turn it back on.
            if !package.set_starts_with_windows(on) {
                let _ = app
                    .opener()
                    .open_url(store_package::STARTUP_SETTINGS_URL, None::<&str>);
            }
        }
        None => {
            let launcher = app.autolaunch();
            let _ = if on {
                launcher.enable()
            } else {
                launcher.disable()
            };
        }
    }
}

/// Follows the Windows display language (en, de, fr, es), else English.
fn system_texts() -> &'static Texts {
    Language::from_locales(sys_locale::get_locales()).texts()
}

/// Link has no window: when the player starts it themselves, a notification says where it is.
fn show_running_notice(app: &AppHandle, texts: &Texts) {
    notify(app, texts.first_run_title, texts.running_body);
}

/// The notification plugin names the app by its installer id, which Windows doesn't accept from a
/// Store package.
fn notify(app: &AppHandle, title: &str, body: &str) {
    if let Some(package) = StorePackage::current() {
        let _ = package.notify(title, body);
        return;
    }
    let _ = app.notification().builder().title(title).body(body).show();
}

/// The NSIS uninstaller next to the installed exe, if there is one.
fn uninstaller_path() -> Option<PathBuf> {
    let path = std::env::current_exe()
        .ok()?
        .parent()?
        .join("uninstall.exe");
    path.is_file().then_some(path)
}

/// "Game version 1.44.648.3152", read from the game's analytics queue (see `link_core::game_version`).
fn game_version_line(texts: &Texts, game_dir: Option<&Path>) -> String {
    match game_dir.and_then(game_version::game_version) {
        Some(version) => texts.game_version(&version),
        None => texts.game_version_unknown.into(),
    }
}

fn status_line(texts: &Texts, game_dir: Option<&Path>, port: u16) -> String {
    let Some(dir) = game_dir else {
        return texts.game_not_found.into();
    };
    match files::file_status(dir, AllowedFile::UserProgression) {
        Ok(Some(status)) => {
            let when = status
                .modified_at
                .as_deref()
                .and_then(i18n::local_time_label_now);
            texts.game_file_found(when.as_deref(), port)
        }
        _ => texts.game_not_found.into(),
    }
}
