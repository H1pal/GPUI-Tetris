use crate::game::{Game, GameConfig};
use crate::record::{GameRun, GameRunSettings, InputAction, ReplayEvent};
use crate::storage::now_ms;

pub const FIXED_DT: f32 = 1.0 / 60.0;

pub struct GameSession {
    pub game: Game,
    pub seed: u64,
    pub config: GameConfig,
    pub tick: u64,
    accumulator: f32,
    pub soft_drop_held: bool,
    pub events: Vec<ReplayEvent>,
    pub started_at_ms: u64,
    finished: bool,
}

impl GameSession {
    pub fn new(seed: u64, config: GameConfig) -> Self {
        Self {
            game: Game::new_with_config(seed, config),
            seed,
            config,
            tick: 0,
            accumulator: 0.0,
            soft_drop_held: false,
            events: Vec::new(),
            started_at_ms: now_ms(),
            finished: false,
        }
    }

    pub fn apply_action(&mut self, action: InputAction) -> bool {
        if self.finished || self.game.game_over {
            return false;
        }
        self.events.push(ReplayEvent {
            tick: self.tick,
            action,
        });
        apply_to_game(&mut self.game, &mut self.soft_drop_held, action);
        if self.game.game_over {
            self.finished = true;
        }
        true
    }

    pub fn advance(&mut self, dt: f32) -> bool {
        if self.finished || self.game.game_over {
            return false;
        }
        self.accumulator += dt.clamp(0.0, 0.1);
        let mut changed = false;
        while self.accumulator >= FIXED_DT && !self.finished {
            self.accumulator -= FIXED_DT;
            self.game.tick(FIXED_DT, self.soft_drop_held);
            self.tick += 1;
            changed = true;
            if self.game.game_over {
                self.finished = true;
            }
        }
        changed
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn into_run(self, player_id: &str, nickname: &str, replay_autosave: bool) -> GameRun {
        let ended_at_ms = now_ms().max(self.started_at_ms);
        GameRun {
            id: uuid::Uuid::new_v4().to_string(),
            player_id: player_id.to_string(),
            nickname: nickname.to_string(),
            seed: self.seed,
            score: self.game.score,
            lines: self.game.lines,
            level: self.game.level,
            duration_ms: ended_at_ms.saturating_sub(self.started_at_ms),
            total_ticks: self.tick,
            started_at_ms: self.started_at_ms,
            ended_at_ms,
            settings: GameRunSettings {
                preview_count: self.config.preview_count,
                starting_level: self.config.starting_level,
            },
            replay_events: if replay_autosave {
                self.events
            } else {
                Vec::new()
            },
            submitted: false,
        }
    }
}

fn apply_to_game(game: &mut Game, soft_drop_held: &mut bool, action: InputAction) {
    match action {
        InputAction::MoveLeft => {
            game.move_left();
        }
        InputAction::MoveRight => {
            game.move_right();
        }
        InputAction::RotateCcw => {
            game.rotate_ccw();
        }
        InputAction::RotateCw => {
            game.rotate_cw();
        }
        InputAction::SoftDropStart => {
            *soft_drop_held = true;
        }
        InputAction::SoftDropStop => {
            *soft_drop_held = false;
        }
        InputAction::HardDrop => {
            game.hard_drop();
        }
        InputAction::Hold => {
            game.hold();
        }
    }
}

pub struct ReplaySession {
    pub game: Game,
    pub seed: u64,
    pub config: GameConfig,
    pub events: Vec<ReplayEvent>,
    pub total_ticks: u64,
    pub tick: u64,
    event_index: usize,
    accumulator: f32,
    soft_drop_held: bool,
    pub playing: bool,
    pub speed: f32,
    pub finished: bool,
}

impl ReplaySession {
    pub fn new(run: &GameRun) -> Self {
        let config = GameConfig {
            preview_count: run.settings.preview_count,
            starting_level: run.settings.starting_level,
        };
        let mut session = Self {
            game: Game::new_with_config(run.seed, config),
            seed: run.seed,
            config,
            events: run.replay_events.clone(),
            total_ticks: run.total_ticks,
            tick: 0,
            event_index: 0,
            accumulator: 0.0,
            soft_drop_held: false,
            playing: true,
            speed: 1.0,
            finished: false,
        };
        session.restart();
        session
    }

    pub fn restart(&mut self) {
        self.game = Game::new_with_config(self.seed, self.config);
        self.tick = 0;
        self.event_index = 0;
        self.accumulator = 0.0;
        self.soft_drop_held = false;
        self.playing = true;
        self.finished = false;
    }

    pub fn toggle_pause(&mut self) {
        if !self.finished {
            self.playing = !self.playing;
        }
    }

    pub fn cycle_speed(&mut self) {
        self.speed = match self.speed {
            1.0 => 2.0,
            2.0 => 4.0,
            _ => 1.0,
        };
    }

    pub fn advance(&mut self, dt: f32) -> bool {
        if !self.playing || self.finished {
            return false;
        }
        self.accumulator += dt.clamp(0.0, 0.1) * self.speed;
        let mut changed = false;
        // Inputs on the final tick are replayed without advancing the simulation.
        while self.accumulator >= FIXED_DT || self.tick >= self.total_ticks {
            while self.event_index < self.events.len()
                && self.events[self.event_index].tick <= self.tick
            {
                let action = self.events[self.event_index].action;
                apply_to_game(&mut self.game, &mut self.soft_drop_held, action);
                self.event_index += 1;
                if self.game.game_over {
                    break;
                }
            }

            if self.game.game_over || self.tick >= self.total_ticks {
                self.finished = true;
                return true;
            }

            self.accumulator -= FIXED_DT;
            self.game.tick(FIXED_DT, self.soft_drop_held);
            self.tick += 1;
            changed = true;
            if self.game.game_over {
                self.finished = true;
                break;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::GameRunSettings;

    fn run_with_events(seed: u64, events: Vec<ReplayEvent>, total_ticks: u64) -> GameRun {
        GameRun {
            id: "run-1".to_string(),
            player_id: "player-1".to_string(),
            nickname: "Tester".to_string(),
            seed,
            score: 0,
            lines: 0,
            level: 1,
            duration_ms: total_ticks * 1000 / 60,
            total_ticks,
            started_at_ms: 0,
            ended_at_ms: total_ticks * 1000 / 60,
            settings: GameRunSettings {
                preview_count: 3,
                starting_level: 1,
            },
            replay_events: events,
            submitted: false,
        }
    }

    #[test]
    fn session_records_inputs_and_produces_run() {
        let config = GameConfig {
            preview_count: 3,
            starting_level: 2,
        };
        let mut session = GameSession::new(123, config);
        assert!(session.apply_action(InputAction::MoveLeft));
        assert!(session.apply_action(InputAction::SoftDropStart));
        for _ in 0..30 {
            session.advance(FIXED_DT);
        }
        assert!(session.apply_action(InputAction::SoftDropStop));
        assert!(session.apply_action(InputAction::HardDrop));

        assert_eq!(session.events.len(), 4);
        assert!(session.events.iter().all(|event| event.tick == 30
            || event.tick == 0
            || (event.action == InputAction::SoftDropStop && event.tick == 30)));
        let run = session.into_run("player-1", "Neo", true);
        assert_eq!(run.seed, 123);
        assert_eq!(run.settings.starting_level, 2);
        assert_eq!(run.replay_events.len(), 4);
        assert!(!run.submitted);
        assert!(run.score > 0);
    }

    #[test]
    fn replay_reproduces_final_board_and_score() {
        let config = GameConfig {
            preview_count: 3,
            starting_level: 1,
        };
        let mut live = GameSession::new(777, config);
        live.apply_action(InputAction::MoveLeft);
        live.apply_action(InputAction::RotateCw);
        live.apply_action(InputAction::SoftDropStart);
        for _ in 0..40 {
            live.advance(FIXED_DT);
        }
        live.apply_action(InputAction::SoftDropStop);
        live.apply_action(InputAction::MoveRight);
        live.apply_action(InputAction::HardDrop);
        for _ in 0..10 {
            live.advance(FIXED_DT);
        }
        let run = live.into_run("player-1", "Neo", true);

        let mut replay = ReplaySession::new(&run);
        for _ in 0..1_000 {
            if replay.finished {
                break;
            }
            replay.advance(FIXED_DT);
        }
        assert!(replay.finished);
        assert_eq!(replay.game.score, run.score);
        assert_eq!(replay.game.lines, run.lines);
        assert_eq!(replay.game.level, run.level);
        assert_eq!(replay.game.board, {
            let mut live = GameSession::new(777, config);
            live.apply_action(InputAction::MoveLeft);
            live.apply_action(InputAction::RotateCw);
            live.apply_action(InputAction::SoftDropStart);
            for _ in 0..40 {
                live.advance(FIXED_DT);
            }
            live.apply_action(InputAction::SoftDropStop);
            live.apply_action(InputAction::MoveRight);
            live.apply_action(InputAction::HardDrop);
            for _ in 0..10 {
                live.advance(FIXED_DT);
            }
            live.game.board
        });
    }

    #[test]
    fn replay_applies_inputs_that_end_the_game_on_the_final_tick() {
        let mut live = GameSession::new(777, GameConfig::default());
        assert!(live.advance(FIXED_DT));
        for _ in 0..crate::game::BOARD_HEIGHT {
            if live.is_finished() {
                break;
            }
            assert!(live.apply_action(InputAction::HardDrop));
        }
        assert!(live.is_finished());
        let final_board = live.game.board;
        let run = live.into_run("p", "n", true);
        assert_eq!(run.total_ticks, 1);

        let mut replay = ReplaySession::new(&run);
        assert!(replay.advance(FIXED_DT));
        assert!(replay.finished);
        assert_eq!(replay.tick, run.total_ticks);
        assert_eq!(replay.game.score, run.score);
        assert_eq!(replay.game.board, final_board);
        assert!(replay.game.game_over);
    }

    #[test]
    fn replay_without_events_replays_seed_and_tick_count() {
        let config = GameConfig {
            preview_count: 1,
            starting_level: 1,
        };
        let mut live = GameSession::new(55, config);
        for _ in 0..120 {
            live.advance(FIXED_DT);
        }
        let run = live.into_run("p", "n", true);
        let mut replay = ReplaySession::new(&run);
        for _ in 0..500 {
            if replay.finished {
                break;
            }
            replay.advance(FIXED_DT);
        }
        assert!(replay.finished);
        assert_eq!(replay.game.score, run.score);
        assert_eq!(replay.tick, run.total_ticks);
    }

    #[test]
    fn replay_ignores_events_when_autosave_disabled() {
        let mut session = GameSession::new(9, GameConfig::default());
        session.apply_action(InputAction::MoveLeft);
        let run = session.into_run("p", "n", false);
        assert!(run.replay_events.is_empty());
        assert_eq!(
            run_with_events(run.seed, run.replay_events.clone(), run.total_ticks).seed,
            9
        );
    }
}
