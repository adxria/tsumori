//! Commands invoked by the interface. Every mutation saves to disk and then
//! broadcasts the new state, so the window and the tray never disagree.

use crate::model::{Data, Settings, SCHEMA_VERSION};
use crate::{now_ms, publish, show_main, store, AppState};
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;

type Res<T = ()> = Result<T, String>;

fn mutate<T>(
    app: &AppHandle,
    state: &State<AppState>,
    f: impl FnOnce(&mut Data, i64) -> Res<T>,
) -> Res<T> {
    let mut store = state.store.lock().map_err(|_| "State is unavailable.".to_string())?;
    let out = f(&mut store.data, now_ms())?;
    store.save()?;
    publish(app, &store.data);
    Ok(out)
}

fn snapshot(state: &State<AppState>) -> Res<Data> {
    state
        .store
        .lock()
        .map(|s| s.data.clone())
        .map_err(|_| "State is unavailable.".to_string())
}

#[tauri::command]
pub fn get_state(state: State<AppState>) -> Res<Data> {
    snapshot(&state)
}

/// Called once the interface has rendered, so the window never flashes empty.
#[tauri::command]
pub fn app_ready(app: AppHandle, state: State<AppState>) {
    if !state.start_hidden {
        show_main(&app);
    }
}

#[tauri::command]
pub fn start_timer(
    app: AppHandle,
    state: State<AppState>,
    context: Option<String>,
    note: Option<String>,
) -> Res {
    mutate(&app, &state, |d, now| d.start(context, note.unwrap_or_default(), now))
}

#[tauri::command]
pub fn stop_timer(app: AppHandle, state: State<AppState>) -> Res {
    mutate(&app, &state, |d, now| {
        d.stop(now);
        Ok(())
    })
}

#[tauri::command]
pub fn update_running(
    app: AppHandle,
    state: State<AppState>,
    context: Option<String>,
    start: i64,
    note: String,
) -> Res {
    mutate(&app, &state, |d, now| d.update_running(context, start, note, now))
}

#[tauri::command]
pub fn discard_running(app: AppHandle, state: State<AppState>) -> Res {
    mutate(&app, &state, |d, _| {
        d.running = None;
        Ok(())
    })
}

#[tauri::command]
pub fn start_break(app: AppHandle, state: State<AppState>, duration_ms: i64) -> Res {
    mutate(&app, &state, |d, now| d.start_break(duration_ms, now))
}

#[tauri::command]
pub fn end_break(app: AppHandle, state: State<AppState>) -> Res {
    mutate(&app, &state, |d, now| {
        d.finish_rest(now);
        Ok(())
    })
}

#[tauri::command]
pub fn create_context(
    app: AppHandle,
    state: State<AppState>,
    name: String,
    color: String,
    parent: Option<String>,
) -> Res<String> {
    mutate(&app, &state, |d, now| d.create_context(&name, &color, parent, now))
}

#[tauri::command]
pub fn update_context(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    name: String,
    color: String,
) -> Res {
    mutate(&app, &state, |d, _| d.update_context(&id, &name, &color))
}

#[tauri::command]
pub fn set_collapsed(app: AppHandle, state: State<AppState>, id: String, collapsed: bool) -> Res {
    mutate(&app, &state, |d, _| d.set_collapsed(&id, collapsed))
}

#[tauri::command]
pub fn move_context(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    parent: Option<String>,
    before: Option<String>,
) -> Res {
    mutate(&app, &state, |d, _| d.move_context(&id, parent, before))
}

#[tauri::command]
pub fn delete_context(app: AppHandle, state: State<AppState>, id: String, keep_time: bool) -> Res {
    mutate(&app, &state, |d, _| d.delete_context(&id, keep_time))
}

#[tauri::command]
pub fn add_entry(
    app: AppHandle,
    state: State<AppState>,
    context: Option<String>,
    start: i64,
    end: i64,
    note: String,
) -> Res<String> {
    mutate(&app, &state, |d, _| d.add_entry(context, start, end, note))
}

#[tauri::command]
pub fn update_entry(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    context: Option<String>,
    start: i64,
    end: i64,
    note: String,
) -> Res {
    mutate(&app, &state, |d, _| d.update_entry(&id, context, start, end, note))
}

#[tauri::command]
pub fn delete_entry(app: AppHandle, state: State<AppState>, id: String) -> Res {
    mutate(&app, &state, |d, _| d.delete_entry(&id))
}

#[tauri::command]
pub fn update_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> Res {
    mutate(&app, &state, |d, _| {
        d.settings = settings;
        d.sanitize();
        Ok(())
    })
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Res {
    let launcher = app.autolaunch();
    let result = if enabled { launcher.enable() } else { launcher.disable() };
    result.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn data_folder(state: State<AppState>) -> Res<String> {
    let store = state.store.lock().map_err(|_| "State is unavailable.".to_string())?;
    Ok(store.dir().display().to_string())
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Returns false when the dialog was cancelled.
#[tauri::command]
pub async fn export_json(app: AppHandle, state: State<'_, AppState>) -> Res<bool> {
    let data = snapshot(&state)?;
    let Some(file) = app
        .dialog()
        .file()
        .set_title("Export backup")
        .set_file_name(format!("tsumori-{}.json", today()))
        .add_filter("Tsumori backup", &["json"])
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    store::write_atomic(&path, &data)?;
    Ok(true)
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn iso(ms: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}

#[tauri::command]
pub async fn export_csv(app: AppHandle, state: State<'_, AppState>) -> Res<bool> {
    let data = snapshot(&state)?;
    let Some(file) = app
        .dialog()
        .file()
        .set_title("Export entries as CSV")
        .set_file_name(format!("tsumori-entries-{}.csv", today()))
        .add_filter("CSV", &["csv"])
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let mut entries = data.entries.clone();
    entries.sort_by_key(|e| e.start);
    let mut out = String::from("start,end,minutes,context,note\r\n");
    for e in &entries {
        let ctx = e.context.as_deref().map(|id| data.path(id)).unwrap_or_default();
        out.push_str(&format!(
            "{},{},{:.1},{},{}\r\n",
            iso(e.start),
            iso(e.end),
            (e.end - e.start) as f64 / 60_000.0,
            csv_field(&ctx),
            csv_field(&e.note)
        ));
    }
    // A BOM lets Excel detect UTF-8 so context names survive intact.
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(out.as_bytes());
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Replaces all data with a backup file. The current data is saved to the
/// backups folder first, so an import can always be undone by hand.
#[tauri::command]
pub async fn import_json(app: AppHandle, state: State<'_, AppState>) -> Res<bool> {
    let Some(file) = app
        .dialog()
        .file()
        .set_title("Import backup")
        .add_filter("Tsumori backup", &["json"])
        .blocking_pick_file()
    else {
        return Ok(false);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Couldn't read the file: {e}"))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| "That file isn't a Tsumori backup.".to_string())?;
    if !value.get("contexts").is_some_and(|v| v.is_array())
        || !value.get("entries").is_some_and(|v| v.is_array())
    {
        return Err("That file isn't a Tsumori backup.".into());
    }
    let version = value.get("version").and_then(|v| v.as_u64()).unwrap_or(1);
    if version > SCHEMA_VERSION as u64 {
        return Err("This backup comes from a newer version of Tsumori. Update the app first.".into());
    }
    let mut data: Data =
        serde_json::from_value(value).map_err(|e| format!("The backup is damaged: {e}"))?;
    data.sanitize();

    let mut store = state.store.lock().map_err(|_| "State is unavailable.".to_string())?;
    store.backup_before_import()?;
    store.data = data;
    store.save()?;
    publish(&app, &store.data);
    Ok(true)
}
