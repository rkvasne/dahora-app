use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::actions::copy_and_paste_timestamp;
use crate::state::SharedAppState;

pub fn setup_tray(app: &AppHandle, state: SharedAppState) -> Result<(), Box<dyn std::error::Error>> {
    let copy_item = MenuItem::with_id(app, "copy_now", "Copiar data/hora (Ctrl+Shift+Q)", true, None::<&str>)?;
    let search_item = MenuItem::with_id(app, "search", "Buscar no histórico (Ctrl+Shift+F)", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Configurações…", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;

    let pause_item = MenuItem::with_id(app, "toggle_pause", "Pausar monitoramento", true, None::<&str>)?;
    let clear_item = MenuItem::with_id(app, "clear_history", "Limpar histórico", true, None::<&str>)?;
    let about_item = MenuItem::with_id(app, "about", "Sobre…", true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &copy_item,
            &search_item,
            &settings_item,
            &sep1,
            &pause_item,
            &clear_item,
            &about_item,
            &sep2,
            &quit_item,
        ],
    )?;

    let state_clone = state.clone();

    let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("Dahora App - Timestamps & Clipboard")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| {
            match event.id.as_ref() {
                "copy_now" => {
                    let _ = copy_and_paste_timestamp(app, &state_clone, None);
                }
                "search" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.emit("open-tab", "search");
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "settings" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.emit("open-tab", "settings");
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "toggle_pause" => {
                    let paused = state_clone.toggle_pause();
                    let label = if paused { "Retomar monitoramento" } else { "Pausar monitoramento" };
                    let _ = pause_item.set_text(label);
                }
                "clear_history" => {
                    let mut history = state_clone.history.write();
                    history.clear();
                    let _ = crate::storage::save_history(&[]);
                }
                "about" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.emit("open-tab", "about");
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(move |tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}
