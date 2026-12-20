//! System tray: shows what is being tracked and offers start/stop without
//! opening the window.

use crate::model::Data;
use crate::{now_ms, publish, show_main, AppState};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

pub struct TrayItems {
    status: MenuItem<Wry>,
    toggle: MenuItem<Wry>,
}

pub fn create(app: &AppHandle, data: &Data) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "Not tracking", false, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "toggle", "Start tracking", true, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Open Tsumori", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &toggle,
            &open,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("Tsumori")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => toggle_timer(app),
            "open" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;

    app.manage(TrayItems { status, toggle });
    refresh(app, data);
    Ok(())
}

fn toggle_timer(app: &AppHandle) {
    let state = app.state::<AppState>();
    let Ok(mut store) = state.store.lock() else { return };
    let now = now_ms();
    if store.data.running.is_some() {
        store.data.stop(now);
    } else {
        let ctx = store.data.last_context();
        let _ = store.data.start(ctx, String::new(), now);
    }
    let _ = store.save();
    publish(app, &store.data);
}

fn short(ms: i64) -> String {
    let m = (ms.max(0) / 60_000) as u64;
    if m < 60 {
        format!("{m}m")
    } else {
        format!("{}h {:02}m", m / 60, m % 60)
    }
}

pub fn refresh(app: &AppHandle, data: &Data) {
    let Some(items) = app.try_state::<TrayItems>() else { return };
    let now = now_ms();
    let name = |id: &Option<String>| match id {
        Some(id) => data.path(id),
        None => "No context".to_string(),
    };

    let (status, toggle, tip) = if let Some(run) = &data.running {
        let label = name(&run.context);
        let took = short(now - run.start);
        (
            format!("{label} · {took}"),
            "Stop".to_string(),
            format!("Tsumori — {label}, {took}"),
        )
    } else if let Some(rest) = &data.rest {
        let left = short(rest.end - now);
        (
            format!("On a break · {left} left"),
            "Start tracking".to_string(),
            format!("Tsumori — on a break, {left} left"),
        )
    } else {
        let resume = match data.last_context() {
            Some(id) => format!("Resume {}", data.path(&id)),
            None => "Start tracking".to_string(),
        };
        ("Not tracking".to_string(), resume, "Tsumori".to_string())
    };

    let _ = items.status.set_text(status);
    let _ = items.toggle.set_text(toggle);
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(tip));
    }
}
