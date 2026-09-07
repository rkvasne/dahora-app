mod actions;
mod clipboard_listener;
mod commands;
mod crypto;
mod datetime;
mod models;
mod paste;
mod state;
mod storage;
mod tray;

use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::actions::copy_and_paste_timestamp;
use crate::commands::*;
use crate::state::{AppState, SharedAppState};
use crate::storage::{load_history, load_settings};

fn register_shortcuts(app: &AppHandle, state: &SharedAppState) {
    let global_shortcut = app.global_shortcut();
    let settings = state.settings.read().clone();

    // Registra atalho principal de copiar data/hora (padrão: ctrl+shift+q)
    let copy_hk = settings.hotkey_copy_datetime.trim();
    if !copy_hk.is_empty() {
        if let Ok(shortcut) = copy_hk.parse::<Shortcut>() {
            let state_clone = state.clone();
            let _ = global_shortcut.on_shortcut(shortcut, move |app, _shortcut, event| {
                if event.state() == ShortcutState::Pressed {
                    let _ = copy_and_paste_timestamp(app, &state_clone, None);
                }
            });
        }
    }

    // Registra atalho de busca no histórico (padrão: ctrl+shift+f)
    let search_hk = settings.hotkey_search_history.trim();
    if !search_hk.is_empty() {
        if let Ok(shortcut) = search_hk.parse::<Shortcut>() {
            let _ = global_shortcut.on_shortcut(shortcut, move |app, _shortcut, event| {
                if event.state() == ShortcutState::Pressed {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.emit("open-tab", "search");
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            });
        }
    }

    // Registra custom shortcuts adicionais
    for custom in &settings.custom_shortcuts {
        if !custom.enabled || custom.hotkey.trim().is_empty() {
            continue;
        }
        if let Ok(shortcut) = custom.hotkey.trim().parse::<Shortcut>() {
            let state_clone = state.clone();
            let prefix = custom.prefix.clone();
            let _ = global_shortcut.on_shortcut(shortcut, move |app, _shortcut, event| {
                if event.state() == ShortcutState::Pressed {
                    let _ = copy_and_paste_timestamp(app, &state_clone, Some(&prefix));
                }
            });
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let settings = load_settings();
    let history = load_history();
    let app_state: SharedAppState = Arc::new(AppState::new(settings, history));

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(app_state.clone())
        .setup({
            let state = app_state.clone();
            move |app| {
                let handle = app.handle().clone();

                // Configura atalhos globais
                register_shortcuts(&handle, &state);

                // Inicia monitor nativo de clipboard em background (0% CPU idle)
                clipboard_listener::start_clipboard_listener(handle.clone(), state.clone());

                // Configura System Tray nativo
                tray::setup_tray(&handle, state)?;

                // Configura interceptação de fechamento da janela para esconder em vez de matar o app
                if let Some(window) = app.get_webview_window("main") {
                    let window_clone = window.clone();
                    window.on_window_event(move |event| {
                        if let WindowEvent::CloseRequested { api, .. } = event {
                            api.prevent_close();
                            let _ = window_clone.hide();
                        }
                    });
                }

                Ok(())
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            get_history,
            clear_history,
            insert_timestamp,
            copy_history_item,
            hide_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
