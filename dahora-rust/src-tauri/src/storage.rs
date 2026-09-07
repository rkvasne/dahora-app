use std::fs;
use std::path::{Path, PathBuf};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};

use crate::crypto::{decrypt_from_base64, encrypt_to_base64};
use crate::models::{HistoryItem, Settings};

#[derive(Debug, Serialize, Deserialize)]
struct EncryptedHistoryPayload {
    pub dpapi: u32,
    pub blob: String,
}

pub fn get_app_dir() -> PathBuf {
    if let Some(base) = BaseDirs::new() {
        let dir = base.config_dir().join("DahoraApp");
        let _ = fs::create_dir_all(&dir);
        dir
    } else {
        let dir = PathBuf::from("DahoraApp");
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

pub fn get_settings_path() -> PathBuf {
    get_app_dir().join("settings.json")
}

pub fn get_history_path() -> PathBuf {
    let app_dir = get_app_dir();
    let preferred = app_dir.join("clipboard_history.json");
    if preferred.exists() {
        return preferred;
    }
    let fallback = app_dir.join("history.json");
    if fallback.exists() {
        return fallback;
    }
    preferred
}

pub fn atomic_write_file(path: &Path, content: &[u8]) -> Result<(), String> {
    let tmp_path = path.with_extension("tmp");
    fs::write(&tmp_path, content).map_err(|e| format!("Failed to write temp file: {e}"))?;
    fs::rename(&tmp_path, path).map_err(|e| format!("Failed to rename temp file: {e}"))?;
    Ok(())
}

pub fn load_settings() -> Settings {
    let path = get_settings_path();
    if !path.exists() {
        let defaults = Settings::default();
        let _ = save_settings(&defaults);
        return defaults;
    }

    match fs::read_to_string(&path) {
        Ok(data) => match serde_json::from_str::<Settings>(&data) {
            Ok(settings) => settings,
            Err(e) => {
                eprintln!("[Storage] Invalid settings.json ({e}), using defaults");
                Settings::default()
            }
        },
        Err(e) => {
            eprintln!("[Storage] Could not read settings.json ({e}), using defaults");
            Settings::default()
        }
    }
}

pub fn save_settings(settings: &Settings) -> Result<(), String> {
    let path = get_settings_path();
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    atomic_write_file(&path, json.as_bytes())
}

pub fn load_history() -> Vec<HistoryItem> {
    let path = get_history_path();
    if !path.exists() {
        return Vec::new();
    }

    let data = match fs::read_to_string(&path) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };

    // Tenta formato criptografado DPAPI do Python
    if let Ok(payload) = serde_json::from_str::<EncryptedHistoryPayload>(&data) {
        if let Ok(decrypted_bytes) = decrypt_from_base64(&payload.blob) {
            if let Ok(items) = serde_json::from_slice::<Vec<HistoryItem>>(&decrypted_bytes) {
                return items;
            }
        }
    }

    // Tenta formato plano JSON como fallback
    if let Ok(items) = serde_json::from_str::<Vec<HistoryItem>>(&data) {
        return items;
    }

    Vec::new()
}

pub fn save_history(history: &[HistoryItem]) -> Result<(), String> {
    let path = get_history_path();
    let plain_json = serde_json::to_vec(history)
        .map_err(|e| format!("Failed to serialize history: {e}"))?;

    let b64_blob = encrypt_to_base64(&plain_json)
        .map_err(|e| format!("Failed to encrypt history with DPAPI: {e}"))?;

    let payload = EncryptedHistoryPayload {
        dpapi: 1,
        blob: b64_blob,
    };

    let payload_json = serde_json::to_string_pretty(&payload)
        .map_err(|e| format!("Failed to serialize payload: {e}"))?;

    atomic_write_file(&path, payload_json.as_bytes())
}
