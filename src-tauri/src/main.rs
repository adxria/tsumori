#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod model;
mod store;
mod tray;

use std::sync::Mutex;
use std::time::Duration;
use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_notification::NotificationExt;

pub struct AppState {
    pub store: Mutex<store::Store>,
    /// Set when launched by autostart, so the window stays in the tray.
    pub start_hidden: bool,
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Pushes the current state to the interface and refreshes the tray.
pub fn publish(app: &tauri::AppHandle, data: &model::Data) {
    let _ = app.emit("state", data);
    tray::refresh(app, data);
}

pub fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let store = store::Store::load(&dir);
            let start_hidden = std::env::args().any(|a| a == "--hidden");
            tray::create(app.handle(), &store.data)?;
            app.manage(AppState { store: Mutex::new(store), start_hidden });
            spawn_watcher(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let to_tray = window
                    .state::<AppState>()
                    .store
                    .lock()
                    .map(|s| s.data.settings.close_to_tray)
                    .unwrap_or(true);
                if to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    window.app_handle().exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::app_ready,
            commands::start_timer,
            commands::stop_timer,
            commands::update_running,
            commands::discard_running,
            commands::start_break,
            commands::end_break,
            commands::create_context,
            commands::update_context,
            commands::set_collapsed,
            commands::move_context,
            commands::delete_context,
            commands::add_entry,
            commands::update_entry,
            commands::delete_entry,
            commands::update_settings,
            commands::get_autostart,
            commands::set_autostart,
            commands::data_folder,
            commands::export_json,
            commands::export_csv,
            commands::import_json,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tsumori");
}

/// Ends breaks on time (even with the window hidden) and keeps the tray
/// tooltip's elapsed time fresh.
fn spawn_watcher(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let mut ticks: u32 = 0;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            ticks = ticks.wrapping_add(1);
            let state = app.state::<AppState>();
            let Ok(mut store) = state.store.lock() else { continue };
            let now = now_ms();
            let due = store.data.rest.as_ref().is_some_and(|r| r.end <= now);
            if due {
                store.data.finish_rest(now);
                let _ = store.save();
                publish(&app, &store.data);
                let _ = app.emit("break-ended", ());
                let body = match store
                    .data
                    .last_break
                    .as_ref()
                    .and_then(|b| b.resume_context.as_deref())
                {
                    Some(id) => format!("Ready to get back to {}?", store.data.path(id)),
                    None => "Ready when you are.".to_string(),
                };
                let _ = app
                    .notification()
                    .builder()
                    .title("Break's over")
                    .body(body)
                    .show();
            } else if ticks % 20 == 0 {
                tray::refresh(&app, &store.data);
            }
        }
    });
}
