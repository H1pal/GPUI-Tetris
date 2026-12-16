use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputAction {
    MoveLeft,
    MoveRight,
    RotateCcw,
    RotateCw,
    SoftDropStart,
    SoftDropStop,
    HardDrop,
    Hold,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayEvent {
    pub tick: u64,
    pub action: InputAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameRunSettings {
    pub preview_count: usize,
    pub starting_level: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameRun {
    pub id: String,
    pub player_id: String,
    pub nickname: String,
    pub seed: u64,
    pub score: u32,
    pub lines: u32,
    pub level: u32,
    pub duration_ms: u64,
    #[serde(default)]
    pub total_ticks: u64,
    pub started_at_ms: u64,
    pub ended_at_ms: u64,
    pub settings: GameRunSettings,
    #[serde(default)]
    pub replay_events: Vec<ReplayEvent>,
    #[serde(default)]
    pub submitted: bool,
}

impl GameRun {
    pub fn has_replay(&self) -> bool {
        !self.replay_events.is_empty() || self.total_ticks > 0
    }
}
