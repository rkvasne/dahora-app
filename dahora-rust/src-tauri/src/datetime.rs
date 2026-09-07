use chrono::{DateTime, Local};
use crate::models::Settings;

pub fn format_now(settings: &Settings, prefix_override: Option<&str>) -> String {
    let now = Local::now();
    format_datetime(now, settings, prefix_override)
}

pub fn format_datetime(
    dt: DateTime<Local>,
    settings: &Settings,
    prefix_override: Option<&str>,
) -> String {
    let format_str = if settings.datetime_format.trim().is_empty() {
        "%d.%m.%Y-%H:%M"
    } else {
        &settings.datetime_format
    };

    let base = dt.format(format_str).to_string();

    let prefix = prefix_override
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let p = settings.prefix.trim();
            if p.is_empty() {
                None
            } else {
                Some(p)
            }
        });

    let sep = if settings.separator.is_empty() {
        "-"
    } else {
        &settings.separator
    };

    let open = &settings.bracket_open;
    let close = &settings.bracket_close;

    match prefix {
        Some(p) => format!("{open}{p}{sep}{base}{close}"),
        None => format!("{open}{base}{close}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_default() {
        let mut s = Settings::default();
        s.datetime_format = "%d.%m.%Y-%H:%M".to_string();
        let formatted = format_now(&s, None);
        assert!(formatted.starts_with('['));
        assert!(formatted.ends_with(']'));
    }

    #[test]
    fn test_format_with_prefix() {
        let mut s = Settings::default();
        s.datetime_format = "%Y".to_string();
        s.prefix = "LOG".to_string();
        let formatted = format_now(&s, None);
        assert!(formatted.starts_with("[LOG-"));
        assert!(formatted.ends_with(']'));
    }
}
