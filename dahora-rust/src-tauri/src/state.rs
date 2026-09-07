use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::{Mutex, RwLock};
use sha2::{Digest, Sha256};

use crate::models::{HistoryItem, Settings};
use crate::storage::save_history;

pub struct AppState {
    pub settings: RwLock<Settings>,
    pub history: RwLock<Vec<HistoryItem>>,
    pub own_content_expiry: Mutex<HashMap<String, Instant>>,
    pub is_paused: AtomicBool,
}

impl AppState {
    pub fn new(settings: Settings, history: Vec<HistoryItem>) -> Self {
        Self {
            settings: RwLock::new(settings),
            history: RwLock::new(history),
            own_content_expiry: Mutex::new(HashMap::new()),
            is_paused: AtomicBool::new(false),
        }
    }

    pub fn hash_text(text: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(text.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    pub fn mark_own_content(&self, text: &str, ttl: Duration) {
        let hash = Self::hash_text(text);
        let mut map = self.own_content_expiry.lock();
        map.insert(hash, Instant::now() + ttl);
    }

    pub fn is_own_content(&self, text: &str) -> bool {
        let hash = Self::hash_text(text);
        let mut map = self.own_content_expiry.lock();
        let now = Instant::now();

        // Limpeza de expirados
        map.retain(|_, expiry| *expiry > now);

        map.contains_key(&hash)
    }

    pub fn add_history_item(&self, text: String, timestamp: String) {
        if text.trim().is_empty() {
            return;
        }

        let max_items = self.settings.read().max_history_items;
        let mut history = self.history.write();

        // Evita adicionar duplicata consecutiva idêntica
        if let Some(last) = history.last() {
            if last.text == text {
                return;
            }
        }

        history.push(HistoryItem { text, timestamp });

        if history.len() > max_items {
            let drain_count = history.len() - max_items;
            history.drain(0..drain_count);
        }

        let snapshot = history.clone();
        drop(history);

        // Salva histórico em segundo plano
        std::thread::spawn(move || {
            let _ = save_history(&snapshot);
        });
    }

    pub fn toggle_pause(&self) -> bool {
        let current = self.is_paused.load(Ordering::SeqCst);
        let new_state = !current;
        self.is_paused.store(new_state, Ordering::SeqCst);
        new_state
    }

    pub fn is_paused(&self) -> bool {
        self.is_paused.load(Ordering::SeqCst)
    }
}

pub type SharedAppState = Arc<AppState>;
