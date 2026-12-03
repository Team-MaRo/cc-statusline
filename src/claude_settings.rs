use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use crate::compact_window::MIN_WINDOW_TOKENS;
use crate::input::Input;

#[derive(Deserialize)]
struct Settings {
    #[serde(rename = "autoCompactWindow")]
    auto_compact_window: Option<Value>,
    #[serde(rename = "modelSettings")]
    model_settings: Option<Value>,
}

#[derive(Debug, PartialEq)]
enum Window {
    Tokens(u64),
    Auto,
}

/// The auto-compact window Claude Code saved for the input's model: the first settings file
/// (project local, project, user) that sets it per model or for every model decides.
pub fn auto_compact_window(input: &Input) -> Option<u64> {
    let model = input.model.as_ref().and_then(|m| m.id.as_deref());
    let window = settings_files(input)
        .iter()
        .filter_map(|path| load(path))
        .find_map(|settings| file_window(&settings, model))?;
    match window {
        Window::Tokens(n) => Some(n),
        Window::Auto => None,
    }
}

fn settings_files(input: &Input) -> Vec<PathBuf> {
    let project = input
        .workspace
        .as_ref()
        .and_then(|w| w.project_dir.as_deref())
        .or(input.cwd.as_deref())
        .map(Path::new)
        .filter(|p| p.is_absolute());
    let mut files = Vec::new();
    if let Some(project) = project {
        let dir = project.join(".claude");
        files.push(dir.join("settings.local.json"));
        files.push(dir.join("settings.json"));
    }
    if let Some(dir) = config_dir() {
        files.push(dir.join("settings.json"));
    }
    files
}

fn config_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".claude"))
}

fn load(path: &Path) -> Option<Settings> {
    let s = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&s).ok()
}

fn file_window(settings: &Settings, model: Option<&str>) -> Option<Window> {
    model
        .and_then(|id| model_entry(settings.model_settings.as_ref()?, id))
        .and_then(|entry| entry.get("autoCompactWindow"))
        .and_then(window)
        .or_else(|| settings.auto_compact_window.as_ref().and_then(window))
}

fn model_entry<'a>(model_settings: &'a Value, model_id: &str) -> Option<&'a Value> {
    let entries = model_settings.as_object()?;
    let id = strip_variant(model_id);
    entries.get(id).or_else(|| {
        entries
            .iter()
            .find(|(key, _)| is_dated(key, id))
            .map(|(_, v)| v)
    })
}

fn strip_variant(id: &str) -> &str {
    match id.rfind('[') {
        Some(i) if id.ends_with(']') => &id[..i],
        _ => id,
    }
}

fn is_dated(key: &str, id: &str) -> bool {
    id.strip_prefix(key)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|date| date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit()))
}

fn window(value: &Value) -> Option<Window> {
    match value {
        Value::String(s) if s == "auto" => Some(Window::Auto),
        _ => value
            .as_u64()
            .filter(|&n| n >= MIN_WINDOW_TOKENS)
            .map(Window::Tokens),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings(value: Value) -> Settings {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn model_matches_canonical_variant_and_dated_ids() {
        let entries = json!({"claude-fable-5-2": {"autoCompactWindow": 1_000_000}});
        assert!(model_entry(&entries, "claude-fable-5-2").is_some());
        assert!(model_entry(&entries, "claude-fable-5-2[1m]").is_some());
        assert!(model_entry(&entries, "claude-fable-5-2-20261101").is_some());
        assert!(model_entry(&entries, "claude-fable-5-2-20261101[1m]").is_some());
    }

    #[test]
    fn model_does_not_match_other_versions_or_aliases() {
        let entries = json!({"claude-fable-5": {"autoCompactWindow": 1_000_000}});
        assert!(model_entry(&entries, "claude-fable-5-2").is_none());
        assert!(model_entry(&entries, "claude-fable-5-2026").is_none());
        assert!(model_entry(&entries, "fable").is_none());
        assert!(model_entry(&json!([]), "claude-fable-5").is_none());
    }

    #[test]
    fn window_values() {
        assert_eq!(window(&json!(1_000_000)), Some(Window::Tokens(1_000_000)));
        assert_eq!(window(&json!(100_000)), Some(Window::Tokens(100_000)));
        assert_eq!(window(&json!("auto")), Some(Window::Auto));
        assert_eq!(window(&json!(99_999)), None);
        assert_eq!(window(&json!(-1)), None);
        assert_eq!(window(&json!(400_000.5)), None);
        assert_eq!(window(&json!("400k")), None);
        assert_eq!(window(&json!(null)), None);
    }

    #[test]
    fn per_model_beats_top_level_in_one_file() {
        let s = settings(json!({
            "autoCompactWindow": 500_000,
            "modelSettings": {"claude-fable-5-2": {"autoCompactWindow": 1_000_000}}
        }));
        assert_eq!(
            file_window(&s, Some("claude-fable-5-2")),
            Some(Window::Tokens(1_000_000))
        );
        assert_eq!(
            file_window(&s, Some("claude-opus-5-5")),
            Some(Window::Tokens(500_000))
        );
        assert_eq!(file_window(&s, None), Some(Window::Tokens(500_000)));
    }

    #[test]
    fn invalid_per_model_value_falls_back_to_top_level() {
        let s = settings(json!({
            "autoCompactWindow": 500_000,
            "modelSettings": {"claude-fable-5-2": {"autoCompactWindow": 50_000}}
        }));
        assert_eq!(
            file_window(&s, Some("claude-fable-5-2")),
            Some(Window::Tokens(500_000))
        );
        assert_eq!(
            file_window(&settings(json!({})), Some("claude-fable-5-2")),
            None
        );
    }
}
