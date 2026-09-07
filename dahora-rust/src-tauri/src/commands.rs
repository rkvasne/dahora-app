use tauri::{AppHandle, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::actions::copy_and_paste_timestamp;
use crate::models::{HistoryItem, Settings};
use crate::state::SharedAppState;
use crate::storage::{save_history, save_settings};

#[tauri::command]
pub fn get_settings(state: State<'_, SharedAppState>) -> Settings {
    state.settings.read().clone()
}

#[tauri::command]
pub fn update_settings(
    _app: AppHandle,
    state: State<'_, SharedAppState>,
    new_settings: Settings,
) -> Result<(), String> {
    save_settings(&new_settings)?;
    *state.settings.write() = new_settings;
    Ok(())
}

#[tauri::command]
pub fn get_history(state: State<'_, SharedAppState>) -> Vec<HistoryItem> {
    state.history.read().clone()
}

#[tauri::command]
pub fn clear_history(state: State<'_, SharedAppState>) -> Result<(), String> {
    let mut history = state.history.write();
    history.clear();
    save_history(&[])?;
    Ok(())
}

#[tauri::command]
pub fn insert_timestamp(
    app: AppHandle,
    state: State<'_, SharedAppState>,
    prefix: Option<String>,
) -> Result<String, String> {
    copy_and_paste_timestamp(&app, state.inner(), prefix.as_deref())
}

#[tauri::command]
pub fn copy_history_item(
    app: AppHandle,
    state: State<'_, SharedAppState>,
    text: String,
) -> Result<(), String> {
    state.mark_own_content(&text, std::time::Duration::from_secs(2));
    app.clipboard()
        .write_text(&text)
        .map_err(|e| format!("Failed to copy to clipboard: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}
