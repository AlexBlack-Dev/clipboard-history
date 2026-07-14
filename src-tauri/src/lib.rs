use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Mutex;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ClipEntry {
    content: String,
    timestamp: String,
}

struct AppState {
    history: Mutex<Vec<ClipEntry>>,
}

fn history_path(app: &tauri::AppHandle) -> std::path::PathBuf {
    let mut path = app
        .path()
        .app_data_dir()
        .expect("app data dir");
    path.push("clipboard-history.json");
    path
}

fn load_history(app: &tauri::AppHandle) -> Vec<ClipEntry> {
    let path = history_path(app);
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_history(app: &tauri::AppHandle, entries: &[ClipEntry]) {
    if let Some(parent) = history_path(app).parent() {
        fs::create_dir_all(parent).ok();
    }
    fs::write(history_path(app), serde_json::to_string(entries).unwrap()).ok();
}

#[tauri::command]
fn get_history(state: tauri::State<AppState>) -> Vec<ClipEntry> {
    state.history.lock().unwrap().clone()
}

#[tauri::command]
fn clear_history(app: tauri::AppHandle, state: tauri::State<AppState>) {
    state.history.lock().unwrap().clear();
    save_history(&app, &[]);
}

#[tauri::command]
fn push_entry(app: tauri::AppHandle, state: tauri::State<AppState>, content: String) {
    let mut history = state.history.lock().unwrap();
    if history.first().map(|e| &e.content) == Some(&content) {
        return;
    }
    let entry = ClipEntry {
        content,
        timestamp: Utc::now().to_rfc3339(),
    };
    history.insert(0, entry);
    if history.len() > 200 {
        history.truncate(200);
    }
    save_history(&app, &history);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let path = history_path(&app.handle());
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).ok();
            }
            let history = load_history(&app.handle());
            app.manage(AppState {
                history: Mutex::new(history),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_history,
            clear_history,
            push_entry,
        ])
        .run(tauri::generate_context!())
        .expect("error while running clipboard-history");
}
