use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomShortcut {
    pub id: u32,
    pub hotkey: String,
    pub prefix: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub description: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub prefix: String,
    #[serde(default = "default_copy_hotkey")]
    pub hotkey_copy_datetime: String,
    #[serde(default = "default_search_hotkey")]
    pub hotkey_search_history: String,
    #[serde(default)]
    pub hotkey_refresh_menu: String,
    #[serde(default = "default_max_history")]
    pub max_history_items: usize,
    #[serde(default = "default_monitor_interval")]
    pub clipboard_monitor_interval: f64,
    #[serde(default = "default_idle_threshold")]
    pub clipboard_idle_threshold: u64,
    #[serde(default = "default_datetime_format")]
    pub datetime_format: String,
    #[serde(default = "default_bracket_open")]
    pub bracket_open: String,
    #[serde(default = "default_bracket_close")]
    pub bracket_close: String,
    #[serde(default)]
    pub custom_shortcuts: Vec<CustomShortcut>,
    #[serde(default)]
    pub default_shortcut_id: Option<u32>,
    #[serde(default = "default_notification_duration")]
    pub notification_duration: u32,
    #[serde(default = "default_true")]
    pub notification_enabled: bool,
    #[serde(default = "default_separator")]
    pub separator: String,
}

fn default_copy_hotkey() -> String {
    "ctrl+shift+q".to_string()
}
fn default_search_hotkey() -> String {
    "ctrl+shift+f".to_string()
}
fn default_max_history() -> usize {
    100
}
fn default_monitor_interval() -> f64 {
    3.0
}
fn default_idle_threshold() -> u64 {
    30
}
fn default_datetime_format() -> String {
    "%Y-%m-%d %H:%M:%S".to_string()
}
fn default_bracket_open() -> String {
    "[".to_string()
}
fn default_bracket_close() -> String {
    "]".to_string()
}
fn default_notification_duration() -> u32 {
    2
}
fn default_separator() -> String {
    "-".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            prefix: String::new(),
            hotkey_copy_datetime: default_copy_hotkey(),
            hotkey_search_history: default_search_hotkey(),
            hotkey_refresh_menu: String::new(),
            max_history_items: default_max_history(),
            clipboard_monitor_interval: default_monitor_interval(),
            clipboard_idle_threshold: default_idle_threshold(),
            datetime_format: default_datetime_format(),
            bracket_open: default_bracket_open(),
            bracket_close: default_bracket_close(),
            custom_shortcuts: Vec::new(),
            default_shortcut_id: None,
            notification_duration: default_notification_duration(),
            notification_enabled: true,
            separator: default_separator(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub text: String,
    pub timestamp: String,
}
