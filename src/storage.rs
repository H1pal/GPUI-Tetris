use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use uuid::Uuid;

use crate::record::GameRun;
use crate::settings::Settings;

const SETTINGS_FILE: &str = "settings.json";
const RECORDS_FILE: &str = "records.json";
const PLAYER_ID_FILE: &str = "player_id.txt";

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

pub fn default_data_dir() -> PathBuf {
    if let Ok(path) = std::env::var("TETRIS_DATA_DIR") {
        let path = path.trim();
        if !path.is_empty() {
            return PathBuf::from(path);
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("gpui-tetris");
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("gpui-tetris");
        }
    }

    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg).join("gpui-tetris");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("gpui-tetris");
    }

    PathBuf::from(".gpui-tetris")
}

#[derive(Clone, Debug)]
pub struct Storage {
    dir: PathBuf,
}

impl Storage {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn default_location() -> Self {
        Self::new(default_data_dir())
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn write_text(&self, name: &str, contents: &str) -> Result<(), String> {
        fs::create_dir_all(&self.dir)
            .map_err(|error| format!("create data dir {}: {error}", self.dir.display()))?;
        let target = self.path(name);
        let temporary = self.path(&format!("{name}.tmp"));
        fs::write(&temporary, contents)
            .map_err(|error| format!("write {}: {error}", temporary.display()))?;
        fs::rename(&temporary, &target)
            .map_err(|error| format!("replace {}: {error}", target.display()))
    }

    pub fn load_settings(&self) -> Settings {
        let mut settings = self.load_settings_without_env();
        settings.apply_env_override();
        settings
    }

    fn load_settings_without_env(&self) -> Settings {
        let mut settings = fs::read_to_string(self.path(SETTINGS_FILE))
            .ok()
            .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
            .unwrap_or_default();
        settings.sanitize();
        settings
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        let json = serde_json::to_string_pretty(settings)
            .map_err(|error| format!("serialize settings: {error}"))?;
        self.write_text(SETTINGS_FILE, &json)
    }

    pub fn load_or_create_player_id(&self) -> String {
        if let Ok(existing) = fs::read_to_string(self.path(PLAYER_ID_FILE)) {
            let existing = existing.trim();
            if !existing.is_empty() {
                return existing.to_string();
            }
        }
        let id = Uuid::new_v4().to_string();
        let _ = self.write_text(PLAYER_ID_FILE, &id);
        id
    }

    pub fn load_records(&self) -> Vec<GameRun> {
        fs::read_to_string(self.path(RECORDS_FILE))
            .ok()
            .and_then(|text| serde_json::from_str::<Vec<GameRun>>(&text).ok())
            .unwrap_or_default()
    }

    pub fn save_records(&self, records: &[GameRun]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(records)
            .map_err(|error| format!("serialize records: {error}"))?;
        self.write_text(RECORDS_FILE, &json)
    }

    pub fn local_best(records: &[GameRun]) -> u32 {
        records.iter().map(|run| run.score).max().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::GameConfig;
    use crate::record::GameRunSettings;

    fn temp_storage() -> Storage {
        let dir = std::env::temp_dir().join(format!("gpui-tetris-test-{}", Uuid::new_v4()));
        Storage::new(dir)
    }

    fn sample_run(id: &str, score: u32) -> GameRun {
        GameRun {
            id: id.to_string(),
            player_id: "player-1".to_string(),
            nickname: "Tester".to_string(),
            seed: 42,
            score,
            lines: 2,
            level: 1,
            duration_ms: 1000,
            total_ticks: 60,
            started_at_ms: 100,
            ended_at_ms: 1100,
            settings: GameRunSettings {
                preview_count: 3,
                starting_level: 1,
            },
            replay_events: Vec::new(),
            submitted: false,
        }
    }

    #[test]
    fn settings_round_trip_and_sanitize() {
        let storage = temp_storage();
        let mut settings = Settings {
            nickname: "  Neo  ".to_string(),
            next_preview_count: 5,
            starting_level: 99,
            server_url: " http://localhost:9999/ ".to_string(),
            ..Default::default()
        };
        settings.sanitize();
        storage.save_settings(&settings).unwrap();

        let loaded = storage.load_settings_without_env();
        assert_eq!(loaded.nickname, "Neo");
        assert_eq!(loaded.next_preview_count, 5);
        assert_eq!(loaded.starting_level, 10);
        assert_eq!(loaded.server_url, "http://localhost:9999");
        let _ = fs::remove_dir_all(&storage.dir);
    }

    #[test]
    fn runtime_env_override_wins_over_saved_settings() {
        let storage = temp_storage();
        let settings = Settings {
            server_url: "http://localhost:9999".to_string(),
            ..Default::default()
        };
        storage.save_settings(&settings).unwrap();

        let mut loaded = storage.load_settings_without_env();
        assert_eq!(loaded.server_url, "http://localhost:9999");
        loaded.override_server_url(Some(" http://127.0.0.1:8080/ "));
        assert_eq!(loaded.server_url, "http://127.0.0.1:8080");
        let _ = fs::remove_dir_all(&storage.dir);
    }

    #[test]
    fn player_id_is_stable() {
        let storage = temp_storage();
        let first = storage.load_or_create_player_id();
        let second = storage.load_or_create_player_id();
        assert_eq!(first, second);
        assert!(!first.is_empty());
        let _ = fs::remove_dir_all(&storage.dir);
    }

    #[test]
    fn records_round_trip_and_best_score() {
        let storage = temp_storage();
        let runs = vec![sample_run("a", 1200), sample_run("b", 3400)];
        storage.save_records(&runs).unwrap();
        let loaded = storage.load_records();
        assert_eq!(loaded, runs);
        assert_eq!(Storage::local_best(&loaded), 3400);
        let _ = fs::remove_dir_all(&storage.dir);
    }

    #[test]
    fn game_config_reflects_settings() {
        let settings = Settings {
            next_preview_count: 1,
            starting_level: 4,
            ..Default::default()
        };
        let config: GameConfig = settings.game_config();
        assert_eq!(config.preview_count, 1);
        assert_eq!(config.starting_level, 4);
    }
}
