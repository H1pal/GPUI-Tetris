use serde::{Deserialize, Serialize};

use crate::game::{GameConfig, NEXT_PREVIEW_COUNT};

/// Default API server, injected at build time by `build.rs` from `TETRIS_API_URL`
/// (process environment or a `.env` file). Empty when the build had no URL.
pub const DEFAULT_SERVER_URL: &str = env!("TETRIS_DEFAULT_SERVER_URL");

fn clean_server_url(raw: &str) -> Option<&str> {
    let url = raw.trim().trim_end_matches('/');
    (!url.is_empty()).then_some(url)
}

fn resolve_server_url(raw: Option<&str>) -> String {
    raw.and_then(clean_server_url)
        .unwrap_or(DEFAULT_SERVER_URL)
        .to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingAction {
    MoveLeft,
    MoveRight,
    RotateCcw,
    RotateCw,
    SoftDrop,
    HardDrop,
    Hold,
}

impl BindingAction {
    pub const ALL: [BindingAction; 7] = [
        BindingAction::MoveLeft,
        BindingAction::MoveRight,
        BindingAction::RotateCcw,
        BindingAction::RotateCw,
        BindingAction::SoftDrop,
        BindingAction::HardDrop,
        BindingAction::Hold,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BindingAction::MoveLeft => "Move left",
            BindingAction::MoveRight => "Move right",
            BindingAction::RotateCcw => "Rotate CCW",
            BindingAction::RotateCw => "Rotate CW",
            BindingAction::SoftDrop => "Soft drop",
            BindingAction::HardDrop => "Hard drop",
            BindingAction::Hold => "Hold",
        }
    }

    pub fn key(self, bindings: &KeyBindings) -> &str {
        match self {
            BindingAction::MoveLeft => &bindings.move_left,
            BindingAction::MoveRight => &bindings.move_right,
            BindingAction::RotateCcw => &bindings.rotate_ccw,
            BindingAction::RotateCw => &bindings.rotate_cw,
            BindingAction::SoftDrop => &bindings.soft_drop,
            BindingAction::HardDrop => &bindings.hard_drop,
            BindingAction::Hold => &bindings.hold,
        }
    }

    pub fn set_key(self, bindings: &mut KeyBindings, key: String) {
        match self {
            BindingAction::MoveLeft => bindings.move_left = key,
            BindingAction::MoveRight => bindings.move_right = key,
            BindingAction::RotateCcw => bindings.rotate_ccw = key,
            BindingAction::RotateCw => bindings.rotate_cw = key,
            BindingAction::SoftDrop => bindings.soft_drop = key,
            BindingAction::HardDrop => bindings.hard_drop = key,
            BindingAction::Hold => bindings.hold = key,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct KeyBindings {
    pub move_left: String,
    pub move_right: String,
    pub rotate_ccw: String,
    pub rotate_cw: String,
    pub soft_drop: String,
    pub hard_drop: String,
    pub hold: String,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            move_left: "left".to_string(),
            move_right: "right".to_string(),
            rotate_ccw: "a".to_string(),
            rotate_cw: "d".to_string(),
            soft_drop: "w".to_string(),
            hard_drop: "s".to_string(),
            hold: "space".to_string(),
        }
    }
}

impl KeyBindings {
    pub fn sanitize(&mut self) {
        for action in BindingAction::ALL {
            let key = action.key(self).trim().to_ascii_lowercase();
            let key = if key.is_empty() {
                default_key(action)
            } else {
                key
            };
            action.set_key(self, key);
        }
    }

    pub fn action_for(&self, key: &str) -> Option<BindingAction> {
        let key = key.to_ascii_lowercase();
        BindingAction::ALL
            .into_iter()
            .find(|action| action.key(self).eq_ignore_ascii_case(&key))
    }

    pub fn rebind(&mut self, action: BindingAction, new_key: String) {
        let new_key = new_key.trim().to_ascii_lowercase();
        if new_key.is_empty() {
            return;
        }
        let old_key = action.key(self).to_string();
        if old_key == new_key {
            return;
        }
        if let Some(other) = self.action_for(&new_key)
            && other != action
        {
            other.set_key(self, old_key);
        }
        action.set_key(self, new_key);
    }
}

fn default_key(action: BindingAction) -> String {
    match action {
        BindingAction::MoveLeft => "left",
        BindingAction::MoveRight => "right",
        BindingAction::RotateCcw => "a",
        BindingAction::RotateCw => "d",
        BindingAction::SoftDrop => "w",
        BindingAction::HardDrop => "s",
        BindingAction::Hold => "space",
    }
    .to_string()
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Dark,
    HighContrast,
}

impl Theme {
    pub fn label(self) -> &'static str {
        match self {
            Theme::Dark => "Dark",
            Theme::HighContrast => "High Contrast",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Theme::Dark => Theme::HighContrast,
            Theme::HighContrast => Theme::Dark,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    pub bindings: KeyBindings,
    pub show_ghost: bool,
    pub next_preview_count: usize,
    pub starting_level: u32,
    pub nickname: String,
    pub replay_autosave: bool,
    pub theme: Theme,
    pub server_url: String,
    /// Release version the user asked to stop being notified about.
    pub skipped_update_version: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            bindings: KeyBindings::default(),
            show_ghost: true,
            next_preview_count: NEXT_PREVIEW_COUNT,
            starting_level: 1,
            nickname: "Player".to_string(),
            replay_autosave: true,
            theme: Theme::Dark,
            server_url: resolve_server_url(None),
            skipped_update_version: String::new(),
        }
    }
}

impl Settings {
    /// Overrides the server URL with an explicit runtime value (normally
    /// `TETRIS_API_URL`). Blank values are ignored.
    pub fn override_server_url(&mut self, raw: Option<&str>) {
        if let Some(url) = raw.and_then(clean_server_url) {
            self.server_url = url.to_string();
        }
    }

    /// Re-applies the `TETRIS_API_URL` environment override, if set.
    pub fn apply_env_override(&mut self) {
        self.override_server_url(std::env::var("TETRIS_API_URL").ok().as_deref());
    }

    pub fn sanitize(&mut self) {
        self.bindings.sanitize();
        if ![1, 3, 5].contains(&self.next_preview_count) {
            self.next_preview_count = NEXT_PREVIEW_COUNT;
        }
        self.starting_level = self.starting_level.clamp(1, 10);
        self.nickname = self.nickname.trim().chars().take(20).collect();
        if self.nickname.is_empty() {
            self.nickname = "Player".to_string();
        }
        self.server_url = self.server_url.trim().trim_end_matches('/').to_string();
        if self.server_url.is_empty() {
            self.server_url = DEFAULT_SERVER_URL.to_string();
        }
        self.skipped_update_version = self.skipped_update_version.trim().to_string();
    }

    /// Human-readable server label for the UI. Surfaces a hint instead of a
    /// blank value when the build had no `TETRIS_API_URL` configured.
    pub fn server_label(&self) -> String {
        if self.server_url.is_empty() {
            "not configured (set TETRIS_API_URL)".to_string()
        } else {
            self.server_url.clone()
        }
    }

    pub fn game_config(&self) -> GameConfig {
        GameConfig {
            preview_count: self.next_preview_count,
            starting_level: self.starting_level,
        }
    }

    pub fn cycle_preview_count(&mut self) {
        self.next_preview_count = match self.next_preview_count {
            1 => 3,
            3 => 5,
            _ => 1,
        };
    }

    pub fn cycle_starting_level(&mut self) {
        self.starting_level = if self.starting_level >= 10 {
            1
        } else {
            self.starting_level + 1
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_url_defaults_to_deployed_server_and_accepts_override() {
        assert_eq!(resolve_server_url(None), DEFAULT_SERVER_URL);
        assert_eq!(resolve_server_url(Some("  ")), DEFAULT_SERVER_URL);
        assert_eq!(
            resolve_server_url(Some(" http://127.0.0.1:8080/ ")),
            "http://127.0.0.1:8080"
        );
    }

    #[test]
    fn default_server_url_is_injected_at_build_time() {
        assert!(
            DEFAULT_SERVER_URL.is_empty()
                || DEFAULT_SERVER_URL.starts_with("https://")
                || DEFAULT_SERVER_URL.starts_with("http://"),
            "unexpected TETRIS_API_URL injection: {DEFAULT_SERVER_URL:?}"
        );
        assert!(!DEFAULT_SERVER_URL.ends_with('/'));
    }

    #[test]
    fn override_server_url_ignores_blank_and_trims() {
        let mut settings = Settings {
            server_url: "http://localhost:9999".to_string(),
            ..Default::default()
        };
        settings.override_server_url(Some("   "));
        assert_eq!(settings.server_url, "http://localhost:9999");
        settings.override_server_url(Some(" http://127.0.0.1:8080/ "));
        assert_eq!(settings.server_url, "http://127.0.0.1:8080");
    }

    #[test]
    fn server_label_hints_when_url_is_missing() {
        let mut settings = Settings {
            server_url: String::new(),
            ..Default::default()
        };
        assert_eq!(
            settings.server_label(),
            "not configured (set TETRIS_API_URL)"
        );
        settings.server_url = "http://127.0.0.1:8080".to_string();
        assert_eq!(settings.server_label(), "http://127.0.0.1:8080");
    }

    #[test]
    fn sanitize_falls_back_to_deployed_server_when_blank() {
        let mut settings = Settings {
            server_url: "   ".to_string(),
            ..Default::default()
        };
        settings.sanitize();
        assert_eq!(settings.server_url, DEFAULT_SERVER_URL);
    }

    #[test]
    fn skipped_update_version_defaults_empty_for_old_settings() {
        let parsed: Settings =
            serde_json::from_str(r#"{"nickname":"Old","server_url":""}"#).unwrap();
        assert_eq!(parsed.skipped_update_version, "");
        let mut settings = Settings {
            skipped_update_version: "  0.2.0  ".to_string(),
            ..Default::default()
        };
        settings.sanitize();
        assert_eq!(settings.skipped_update_version, "0.2.0");
    }
}
