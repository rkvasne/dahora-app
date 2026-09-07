use std::thread;
use std::time::Duration;
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_notification::NotificationExt;

use crate::datetime::format_now;
use crate::paste::simulate_paste;
use crate::state::SharedAppState;

pub fn copy_and_paste_timestamp(
    app: &AppHandle,
    state: &SharedAppState,
    prefix_override: Option<&str>,
) -> Result<String, String> {
    let settings = state.settings.read().clone();
    let timestamp = format_now(&settings, prefix_override);

    // Salva clipboard anterior para restauração
    let old_clipboard = app.clipboard().read_text().ok();

    // Marca como conteúdo do app para não entrar no histórico
    state.mark_own_content(&timestamp, Duration::from_secs(3));

    // Escreve timestamp no clipboard
    app.clipboard()
        .write_text(&timestamp)
        .map_err(|e| format!("Failed to write clipboard: {e}"))?;

    // Pausa breve para o sistema registrar o buffer
    thread::sleep(Duration::from_millis(40));

    // Simula Ctrl+V para colar na posição do cursor
    let _ = simulate_paste();

    // Restaura clipboard anterior de forma assíncrona
    if let Some(prev) = old_clipboard {
        if prev != timestamp {
            let app_clone = app.clone();
            let state_clone = state.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(80));
                state_clone.mark_own_content(&prev, Duration::from_secs(2));
                let _ = app_clone.clipboard().write_text(&prev);
            });
        }
    }

    // Notificação se habilitada
    if settings.notification_enabled {
        let _ = app
            .notification()
            .builder()
            .title("Dahora App")
            .body(format!("Timestamp inserido: {}", timestamp))
            .show();
    }

    Ok(timestamp)
}
