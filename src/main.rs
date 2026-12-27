mod api;
mod game;
mod record;
mod session;
mod settings;
mod storage;
mod update;

use gpui::{
    App, Bounds, Context, Div, FocusHandle, FontWeight, KeyBinding, KeyDownEvent, KeyUpEvent, Menu,
    MenuItem, QuitMode, Render, Stateful, SystemMenuType, TitlebarOptions, Window, WindowBounds,
    WindowOptions, actions, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;
use std::time::{Duration, Instant};

use api::{LeaderboardResponse, RankInfo};
use game::{BOARD_HEIGHT, BOARD_WIDTH, Game, Kind};
use record::{GameRun, InputAction};
use session::{GameSession, ReplaySession};
use settings::{BindingAction, Settings, Theme};
use storage::Storage;
use update::{CURRENT_VERSION, ReleaseInfo, UpdateStatus};

const CELL_SIZE: f32 = 28.0;
const MINI_CELL_SIZE: f32 = 15.0;

actions!(tetris, [Quit, CloseWindow]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Menu,
    Playing,
    GameOver,
    Leaderboard,
    History,
    Replay,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextField {
    Nickname,
    ServerUrl,
}

#[derive(Clone, Copy)]
struct Palette {
    bg: u32,
    panel: u32,
    panel_border: u32,
    board_bg: u32,
    board_border: u32,
    cell_bg: u32,
    cell_border: u32,
    text: u32,
    muted: u32,
    accent: u32,
    danger: u32,
    button: u32,
    button_border: u32,
    selected: u32,
}

fn palette(theme: Theme) -> Palette {
    match theme {
        Theme::Dark => Palette {
            bg: 0x070b16,
            panel: 0x111827,
            panel_border: 0x1f2937,
            board_bg: 0x111827,
            board_border: 0x334155,
            cell_bg: 0x0f172a,
            cell_border: 0x1e293b,
            text: 0xe5e7eb,
            muted: 0x94a3b8,
            accent: 0x38bdf8,
            danger: 0xf87171,
            button: 0x1e293b,
            button_border: 0x334155,
            selected: 0x0ea5e9,
        },
        Theme::HighContrast => Palette {
            bg: 0x000000,
            panel: 0x0a0a0a,
            panel_border: 0xffffff,
            board_bg: 0x000000,
            board_border: 0xffffff,
            cell_bg: 0x000000,
            cell_border: 0x525252,
            text: 0xffffff,
            muted: 0xd4d4d4,
            accent: 0xfde047,
            danger: 0xff6b6b,
            button: 0x171717,
            button_border: 0xffffff,
            selected: 0xca8a04,
        },
    }
}

struct TetrisView {
    screen: Screen,
    focus_handle: FocusHandle,
    storage: Storage,
    player_id: String,
    settings: Settings,
    records: Vec<GameRun>,
    best_score: u32,
    session: Option<GameSession>,
    paused: bool,
    last_run: Option<GameRun>,
    new_record: bool,
    submit_status: Option<String>,
    leaderboard: Option<LeaderboardResponse>,
    leaderboard_status: Option<String>,
    leaderboard_loading: bool,
    replay: Option<ReplaySession>,
    replay_run: Option<GameRun>,
    editing_field: Option<TextField>,
    rebinding: Option<BindingAction>,
    status_message: Option<String>,
    pending_checked: bool,
    update_checked: bool,
    update_status: UpdateStatus,
}

impl TetrisView {
    fn new(focus_handle: FocusHandle, cx: &mut Context<Self>) -> Self {
        let storage = Storage::default_location();
        let mut settings = storage.load_settings();
        settings.sanitize();
        let player_id = storage.load_or_create_player_id();
        let records = storage.load_records();
        let best_score = Storage::local_best(&records);
        Self::start_tick_loop(cx);
        Self {
            screen: Screen::Menu,
            focus_handle,
            storage,
            player_id,
            settings,
            records,
            best_score,
            session: None,
            paused: false,
            last_run: None,
            new_record: false,
            submit_status: None,
            leaderboard: None,
            leaderboard_status: None,
            leaderboard_loading: false,
            replay: None,
            replay_run: None,
            editing_field: None,
            rebinding: None,
            status_message: None,
            pending_checked: false,
            update_checked: false,
            update_status: UpdateStatus::Idle,
        }
    }

    fn start_tick_loop(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let mut last = Instant::now();
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let now = Instant::now();
                let dt = now.duration_since(last).as_secs_f32();
                last = now;

                let result = this.update(cx, |view, cx| {
                    view.tick(dt, cx);
                });
                if result.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn tick(&mut self, dt: f32, cx: &mut Context<Self>) {
        if !self.pending_checked {
            self.pending_checked = true;
            self.submit_pending_runs(cx);
        }
        if !self.update_checked {
            self.update_checked = true;
            self.check_for_updates(cx);
        }

        match self.screen {
            Screen::Playing if !self.paused => {
                let mut changed = false;
                let mut finished = false;
                if let Some(session) = self.session.as_mut() {
                    changed = session.advance(dt);
                    finished = session.is_finished();
                }
                if finished {
                    self.finish_game(cx);
                } else if changed {
                    cx.notify();
                }
            }
            Screen::Replay => {
                let changed = self
                    .replay
                    .as_mut()
                    .is_some_and(|replay| replay.advance(dt));
                if changed {
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    fn save_settings(&mut self) {
        self.settings.sanitize();
        if let Err(error) = self.storage.save_settings(&self.settings) {
            self.status_message = Some(error);
        }
    }

    fn start_game(&mut self, cx: &mut Context<Self>) {
        let seed = game::random_seed();
        drop(self.session.take());
        self.session = Some(GameSession::new(seed, self.settings.game_config()));
        self.paused = false;
        self.screen = Screen::Playing;
        self.status_message = None;
        self.submit_status = None;
        cx.notify();
    }

    fn pause_game(&mut self) {
        if let Some(session) = self.session.as_mut()
            && session.soft_drop_held
        {
            session.apply_action(InputAction::SoftDropStop);
        }
        self.paused = true;
    }

    fn return_to_menu(&mut self, cx: &mut Context<Self>) {
        self.session = None;
        self.replay = None;
        self.replay_run = None;
        self.paused = false;
        self.editing_field = None;
        self.rebinding = None;
        self.status_message = None;
        self.screen = Screen::Menu;
        cx.notify();
    }

    fn finish_game(&mut self, cx: &mut Context<Self>) {
        let Some(session) = self.session.take() else {
            return;
        };
        let run = session.into_run(
            &self.player_id,
            &self.settings.nickname,
            self.settings.replay_autosave,
        );
        let previous_best = self.best_score;
        self.new_record = run.score > previous_best && run.score > 0;
        self.best_score = self.best_score.max(run.score);
        self.records.push(run.clone());
        if let Err(error) = self.storage.save_records(&self.records) {
            self.submit_status = Some(error);
        }
        self.last_run = Some(run.clone());
        self.paused = false;
        self.screen = Screen::GameOver;
        self.submit_status = Some("Uploading score...".to_string());
        self.submit_run_task(run, true, cx);
        cx.notify();
    }

    fn submit_run_task(&self, run: GameRun, report_failure: bool, cx: &mut Context<Self>) {
        let url = self.settings.server_url.clone();
        let run_id = run.id.clone();
        let background_run = run.clone();
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let result = executor
                .spawn(async move { api::submit_run(&url, &background_run) })
                .await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(()) => {
                        if let Some(record) = view.records.iter_mut().find(|r| r.id == run_id) {
                            record.submitted = true;
                        }
                        if let Some(last) = view.last_run.as_mut()
                            && last.id == run_id
                        {
                            last.submitted = true;
                        }
                        let _ = view.storage.save_records(&view.records);
                        if view.screen == Screen::GameOver
                            && view.last_run.as_ref().is_some_and(|r| r.id == run_id)
                        {
                            view.submit_status =
                                Some("Score uploaded to the online leaderboard.".to_string());
                        }
                    }
                    Err(error) => {
                        if report_failure
                            && view.screen == Screen::GameOver
                            && view.last_run.as_ref().is_some_and(|r| r.id == run_id)
                        {
                            view.submit_status = Some(format!("Offline - saved locally ({error})"));
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn submit_pending_runs(&mut self, cx: &mut Context<Self>) {
        let pending: Vec<GameRun> = self
            .records
            .iter()
            .filter(|run| !run.submitted)
            .take(50)
            .cloned()
            .collect();
        for run in pending {
            self.submit_run_task(run, false, cx);
        }
    }

    fn retry_upload(&mut self, cx: &mut Context<Self>) {
        let Some(run) = self.last_run.clone() else {
            return;
        };
        if run.submitted {
            self.submit_status = Some("This score is already uploaded.".to_string());
        } else {
            self.submit_status = Some("Retrying upload...".to_string());
            self.submit_run_task(run, true, cx);
        }
        cx.notify();
    }

    fn open_leaderboard(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Leaderboard;
        self.status_message = None;
        self.submit_pending_runs(cx);
        self.refresh_leaderboard(cx);
        cx.notify();
    }

    fn refresh_leaderboard(&mut self, cx: &mut Context<Self>) {
        self.leaderboard_loading = true;
        self.leaderboard_status = None;
        let url = self.settings.server_url.clone();
        let player_id = self.player_id.clone();
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let result = executor
                .spawn(async move { api::fetch_leaderboard(&url, &player_id, 50) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.leaderboard_loading = false;
                match result {
                    Ok(board) => {
                        view.leaderboard = Some(board);
                        view.leaderboard_status = None;
                    }
                    Err(error) => {
                        view.leaderboard_status = Some(error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        self.update_status = UpdateStatus::Checking;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let result = executor
                .spawn(async move { update::fetch_latest_release() })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.update_status = match result {
                    Ok(release) if update::is_newer(&release.version, CURRENT_VERSION) => {
                        UpdateStatus::Available(release)
                    }
                    Ok(_) => UpdateStatus::UpToDate,
                    Err(error) => UpdateStatus::Failed(error),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn open_release(&mut self, url: String, cx: &mut Context<Self>) {
        if let Err(error) = update::open_url(&url) {
            self.update_status = UpdateStatus::Failed(error);
        }
        cx.notify();
    }

    fn skip_update(&mut self, version: String, cx: &mut Context<Self>) {
        self.settings.skipped_update_version = version;
        self.save_settings();
        cx.notify();
    }

    fn known_update(&self) -> Option<&ReleaseInfo> {
        self.update_status
            .banner_release(&self.settings.skipped_update_version)
    }

    fn open_history(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::History;
        self.status_message = None;
        cx.notify();
    }

    fn open_replay(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(run) = self.records.get(index).cloned() else {
            return;
        };
        if !run.has_replay() {
            self.status_message = Some("This record was saved without replay data.".to_string());
            cx.notify();
            return;
        }
        self.replay = Some(ReplaySession::new(&run));
        self.replay_run = Some(run);
        self.status_message = None;
        self.screen = Screen::Replay;
        cx.notify();
    }

    fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Settings;
        self.editing_field = None;
        self.rebinding = None;
        self.status_message = None;
        cx.notify();
    }

    fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.editing_field = None;
        self.rebinding = None;
        self.save_settings();
        self.screen = Screen::Menu;
        cx.notify();
    }

    fn finish_text_edit(&mut self) {
        self.settings.sanitize();
        self.save_settings();
        self.editing_field = None;
    }

    fn handle_text_input(&mut self, event: &KeyDownEvent) -> bool {
        let Some(field) = self.editing_field else {
            return false;
        };
        let key = event.keystroke.key.to_ascii_lowercase();
        if key == "escape" {
            self.editing_field = None;
            return true;
        }
        if key == "enter" {
            self.finish_text_edit();
            return true;
        }

        let target = match field {
            TextField::Nickname => &mut self.settings.nickname,
            TextField::ServerUrl => &mut self.settings.server_url,
        };
        let max_chars = match field {
            TextField::Nickname => 20,
            TextField::ServerUrl => 120,
        };
        if key == "backspace" || key == "delete" {
            target.pop();
            return true;
        }
        if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
            return true;
        }
        if let Some(text) = event.keystroke.key_char.as_deref()
            && !text.chars().any(char::is_control)
        {
            for ch in text.chars() {
                if target.chars().count() < max_chars {
                    target.push(ch);
                }
            }
        }
        true
    }

    fn handle_rebind_input(&mut self, event: &KeyDownEvent) -> bool {
        let Some(action) = self.rebinding else {
            return false;
        };
        if event.is_held {
            return true;
        }
        if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
            return true;
        }
        let key = event.keystroke.key.to_ascii_lowercase();
        if key == "escape" {
            self.rebinding = None;
            return true;
        }
        self.settings.bindings.rebind(action, key);
        self.settings.bindings.sanitize();
        self.rebinding = None;
        self.save_settings();
        true
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.screen == Screen::Settings {
            if self.handle_text_input(event) {
                cx.stop_propagation();
                cx.notify();
                return;
            }
            if self.handle_rebind_input(event) {
                cx.stop_propagation();
                cx.notify();
                return;
            }
        }

        if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
            return;
        }

        let key = event.keystroke.key.to_ascii_lowercase();
        let first_press = !event.is_held;

        if key == "escape" {
            if !first_press {
                return;
            }
            match self.screen {
                Screen::Playing => {
                    if self.paused {
                        self.paused = false;
                    } else {
                        self.pause_game();
                    }
                    cx.stop_propagation();
                    cx.notify();
                }
                Screen::GameOver | Screen::Leaderboard | Screen::History => {
                    self.return_to_menu(cx);
                    cx.stop_propagation();
                }
                Screen::Replay => {
                    self.replay = None;
                    self.replay_run = None;
                    self.screen = Screen::History;
                    cx.stop_propagation();
                    cx.notify();
                }
                Screen::Settings => {
                    self.close_settings(cx);
                    cx.stop_propagation();
                }
                Screen::Menu => {}
            }
            return;
        }

        match self.screen {
            Screen::Menu => {
                if first_press && key == "enter" {
                    self.start_game(cx);
                    cx.stop_propagation();
                }
            }
            Screen::Playing => {
                if self.paused {
                    if first_press && key == "enter" {
                        self.paused = false;
                        cx.stop_propagation();
                        cx.notify();
                    } else if first_press && (key == "m" || key == "q") {
                        self.return_to_menu(cx);
                        cx.stop_propagation();
                    }
                    return;
                }
                self.handle_playing_key(&key, first_press, cx);
            }
            Screen::GameOver => {
                if first_press && key == "enter" {
                    self.start_game(cx);
                    cx.stop_propagation();
                } else if first_press && key == "r" {
                    self.retry_upload(cx);
                    cx.stop_propagation();
                }
            }
            Screen::Leaderboard => {
                if first_press && key == "r" {
                    self.submit_pending_runs(cx);
                    self.refresh_leaderboard(cx);
                    cx.stop_propagation();
                    cx.notify();
                }
            }
            Screen::History => {}
            Screen::Replay => {
                if let Some(replay) = self.replay.as_mut() {
                    let handled = match key.as_str() {
                        "space" if first_press => {
                            replay.toggle_pause();
                            true
                        }
                        "r" if first_press => {
                            replay.restart();
                            true
                        }
                        "tab" if first_press => {
                            replay.cycle_speed();
                            true
                        }
                        _ => false,
                    };
                    if handled {
                        cx.stop_propagation();
                        cx.notify();
                    }
                }
            }
            Screen::Settings => {}
        }
    }

    fn handle_playing_key(&mut self, key: &str, first_press: bool, cx: &mut Context<Self>) {
        let Some(binding) = self.settings.bindings.action_for(key) else {
            return;
        };
        let should_apply = match binding {
            BindingAction::MoveLeft | BindingAction::MoveRight => true,
            BindingAction::SoftDrop => first_press,
            BindingAction::RotateCcw
            | BindingAction::RotateCw
            | BindingAction::HardDrop
            | BindingAction::Hold => first_press,
        };
        if !should_apply {
            return;
        }

        let input = match binding {
            BindingAction::MoveLeft => InputAction::MoveLeft,
            BindingAction::MoveRight => InputAction::MoveRight,
            BindingAction::RotateCcw => InputAction::RotateCcw,
            BindingAction::RotateCw => InputAction::RotateCw,
            BindingAction::SoftDrop => InputAction::SoftDropStart,
            BindingAction::HardDrop => InputAction::HardDrop,
            BindingAction::Hold => InputAction::Hold,
        };

        let mut finished = false;
        let mut changed = false;
        if let Some(session) = self.session.as_mut() {
            if binding == BindingAction::SoftDrop && session.soft_drop_held {
                return;
            }
            changed = session.apply_action(input);
            finished = session.is_finished();
        }
        if changed {
            cx.stop_propagation();
            if finished {
                self.finish_game(cx);
            } else {
                cx.notify();
            }
        }
    }

    fn handle_key_up(&mut self, event: &KeyUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.screen != Screen::Playing || self.paused {
            return;
        }
        let key = event.keystroke.key.to_ascii_lowercase();
        if self.settings.bindings.action_for(&key) != Some(BindingAction::SoftDrop) {
            return;
        }
        let mut finished = false;
        let mut changed = false;
        if let Some(session) = self.session.as_mut()
            && session.soft_drop_held
        {
            changed = session.apply_action(InputAction::SoftDropStop);
            finished = session.is_finished();
        }
        if finished {
            self.finish_game(cx);
        } else if changed {
            cx.notify();
        }
    }

    fn render_board_for(&self, game: &Game, show_ghost: bool, p: &Palette) -> Div {
        let ghost = game.ghost_piece();
        let ghost_cells = if game.game_over || !show_ghost {
            Vec::new()
        } else {
            ghost.cells()
        };
        let current_cells = if game.game_over {
            Vec::new()
        } else {
            game.current.cells()
        };

        let rows = (0..BOARD_HEIGHT).map(|y| {
            let cells = (0..BOARD_WIDTH).map(|x| {
                let position = (x as i32, y as i32);
                let locked = game.board[y][x];
                let active = if current_cells.contains(&position) {
                    Some(game.current.kind)
                } else {
                    None
                };
                let ghost_kind =
                    if locked.is_none() && active.is_none() && ghost_cells.contains(&position) {
                        Some(ghost.kind)
                    } else {
                        None
                    };
                render_board_cell(locked.or(active), ghost_kind, p)
            });
            div().flex().flex_row().children(cells)
        });

        div()
            .p(px(6.0))
            .bg(rgb(p.board_bg))
            .border_2()
            .border_color(rgb(p.board_border))
            .rounded_md()
            .flex()
            .flex_col()
            .children(rows)
    }

    fn render_playing(&self, cx: &mut Context<Self>) -> Div {
        let Some(session) = self.session.as_ref() else {
            return div().child("No active game");
        };
        if self.paused {
            return self.render_pause(cx);
        }
        let p = palette(self.settings.theme);
        let bindings = &self.settings.bindings;

        let left = div()
            .w(px(200.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                panel_card(&p).child(label("HOLD", &p)).child(
                    div()
                        .opacity(if session.game.hold_used { 0.45 } else { 1.0 })
                        .child(render_piece_preview(session.game.hold, MINI_CELL_SIZE, &p)),
                ),
            )
            .child(
                panel_card(&p)
                    .child(label("CONTROLS", &p))
                    .child(control_row(
                        &display_key(&bindings.rotate_ccw),
                        &display_key(&bindings.rotate_cw),
                        "Rotate",
                        &p,
                    ))
                    .child(control_row(
                        &display_key(&bindings.soft_drop),
                        "",
                        "Soft drop",
                        &p,
                    ))
                    .child(control_row(
                        &display_key(&bindings.hard_drop),
                        "",
                        "Hard drop",
                        &p,
                    ))
                    .child(control_row(&display_key(&bindings.hold), "", "Hold", &p))
                    .child(control_row(
                        &format!(
                            "{} / {}",
                            display_key(&bindings.move_left),
                            display_key(&bindings.move_right)
                        ),
                        "",
                        "Move",
                        &p,
                    ))
                    .child(control_row("Esc", "", "Pause", &p)),
            );

        let mut right = panel_card(&p).child(label("NEXT", &p));
        let preview_count = session.config.preview_count.max(1);
        for index in 0..preview_count {
            let preview =
                render_piece_preview(session.game.next.get(index).copied(), MINI_CELL_SIZE, &p);
            right = right.child(div().flex().justify_center().child(preview));
        }
        right = right
            .child(div().w(px(140.0)).h(px(1.0)).bg(rgb(p.cell_border)))
            .child(stat_row("SCORE", format!("{:06}", session.game.score), &p))
            .child(stat_row("LINES", session.game.lines.to_string(), &p))
            .child(stat_row("LEVEL", session.game.level.to_string(), &p))
            .child(stat_row("BEST", format!("{:06}", self.best_score), &p));

        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(22.0))
            .child(left)
            .child(self.render_board_for(&session.game, self.settings.show_ghost, &p))
            .child(right)
    }

    fn render_pause(&self, cx: &mut Context<Self>) -> Div {
        let p = palette(self.settings.theme);
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(16.0))
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.text))
                    .child("PAUSED"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child("Esc / Enter to resume, M to return to menu"),
            )
            .child(
                button("pause-resume", "Resume", &p).on_click(cx.listener(|this, _, _, cx| {
                    this.paused = false;
                    cx.notify();
                })),
            )
            .child(
                button("pause-menu", "Main Menu", &p).on_click(cx.listener(|this, _, _, cx| {
                    this.return_to_menu(cx);
                })),
            )
    }

    fn render_menu(&self, cx: &mut Context<Self>) -> Div {
        let p = palette(self.settings.theme);
        let mut menu = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.accent))
                    .child("TETRIS"),
            )
            .child(div().text_sm().text_color(rgb(p.muted)).child(format!(
                "{}  ·  Local Best {:06}",
                self.settings.nickname, self.best_score
            )));
        if let Some(release) = self.known_update() {
            let version = release.version.clone();
            let url = release.url.clone();
            menu = menu.child(
                panel_card(&p)
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.accent))
                            .child(format!("New version v{version} is available")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
                            .child(button("update-open", "Open Releases", &p).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.open_release(url.clone(), cx)
                                }),
                            ))
                            .child(button("update-skip", "Skip This Version", &p).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.skip_update(version.clone(), cx)
                                }),
                            )),
                    ),
            );
        }
        menu.child(div().h(px(10.0)))
            .child(
                wide_button("menu-play", "Play", true, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.start_game(cx))),
            )
            .child(
                wide_button("menu-leaderboard", "Online Leaderboard", false, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.open_leaderboard(cx))),
            )
            .child(
                wide_button("menu-history", "Game Records", false, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.open_history(cx))),
            )
            .child(
                wide_button("menu-settings", "Settings", false, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
            )
            .child(
                wide_button("menu-quit", "Quit", false, &p)
                    .on_click(cx.listener(|_, _, _, cx| cx.quit())),
            )
            .child(div().h(px(8.0)))
            .child(div().text_sm().text_color(rgb(p.muted)).child(format!(
                "Enter: start game  ·  Server: {}  ·  v{}",
                self.settings.server_label(),
                CURRENT_VERSION
            )))
    }

    fn render_game_over(&self, cx: &mut Context<Self>) -> Div {
        let p = palette(self.settings.theme);
        let Some(run) = self.last_run.as_ref() else {
            return self.render_menu(cx);
        };
        let mut card = panel_card(&p)
            .w(px(420.0))
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.danger))
                    .child("GAME OVER"),
            );
        if self.new_record {
            card = card.child(
                div()
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded_md()
                    .bg(rgb(p.selected))
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child("NEW RECORD"),
            );
        }
        card = card
            .child(stat_row("FINAL SCORE", format!("{:06}", run.score), &p))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(24.0))
                    .child(stat_row("LINES", run.lines.to_string(), &p))
                    .child(stat_row("LEVEL", run.level.to_string(), &p))
                    .child(stat_row("TIME", format_duration(run.duration_ms), &p))
                    .child(stat_row("BEST", format!("{:06}", self.best_score), &p)),
            )
            .child(div().text_sm().text_color(rgb(p.muted)).child(format!(
                "Nickname: {}  ·  Replay: {}",
                run.nickname,
                if run.has_replay() {
                    "saved"
                } else {
                    "not saved"
                }
            )));
        if let Some(status) = &self.submit_status {
            card = card.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.accent))
                    .child(status.clone()),
            );
        }
        card = card
            .child(
                wide_button("over-again", "Play Again (Enter)", true, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.start_game(cx))),
            )
            .child(
                wide_button(
                    "over-retry",
                    if run.submitted {
                        "Score Uploaded"
                    } else {
                        "Retry Upload (R)"
                    },
                    false,
                    &p,
                )
                .on_click(cx.listener(|this, _, _, cx| this.retry_upload(cx))),
            )
            .child(
                wide_button("over-leaderboard", "Online Leaderboard", false, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.open_leaderboard(cx))),
            )
            .child(
                wide_button("over-history", "Game Records", false, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.open_history(cx))),
            )
            .child(
                wide_button("over-menu", "Main Menu", false, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.return_to_menu(cx))),
            );
        div().flex().justify_center().child(card)
    }

    fn render_rank_card(&self, title: &str, rank: Option<&RankInfo>, p: &Palette) -> Div {
        let content = if let Some(info) = rank {
            format!(
                "#{}  {}  ·  {:06}",
                info.rank,
                info.nickname.as_deref().unwrap_or("Unknown"),
                info.best_score
            )
        } else {
            "Not ranked yet".to_string()
        };
        panel_card(p)
            .w(px(300.0))
            .gap(px(4.0))
            .child(label(title, p))
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.text))
                    .child(content),
            )
    }

    fn render_leaderboard(&self, cx: &mut Context<Self>) -> Div {
        let p = palette(self.settings.theme);
        let mut content = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.accent))
                    .child("ONLINE LEADERBOARD"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(format!("Server: {}", self.settings.server_label())),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(12.0))
                    .child(
                        self.render_rank_card(
                            "MY PLAYER RANK",
                            self.leaderboard
                                .as_ref()
                                .and_then(|board| board.player_rank.as_ref()),
                            &p,
                        ),
                    )
                    .child(
                        self.render_rank_card(
                            "MY IP RANK",
                            self.leaderboard
                                .as_ref()
                                .and_then(|board| board.ip_rank.as_ref()),
                            &p,
                        ),
                    ),
            );

        if self.leaderboard_loading {
            content = content.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child("Loading leaderboard..."),
            );
        }
        if let Some(status) = &self.leaderboard_status {
            content = content.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.danger))
                    .child(status.clone()),
            );
        }

        if let Some(board) = &self.leaderboard {
            let mut table = panel_card(&p).w(px(612.0)).gap(px(2.0));
            table = table.child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.muted))
                    .child(div().w(px(52.0)).child("RANK"))
                    .child(div().w(px(190.0)).child("PLAYER"))
                    .child(div().w(px(100.0)).child("SCORE"))
                    .child(div().w(px(70.0)).child("LINES"))
                    .child(div().w(px(60.0)).child("LV"))
                    .child(div().w(px(120.0)).child("ACHIEVED")),
            );
            if board.entries.is_empty() {
                table = table.child(
                    div()
                        .text_sm()
                        .text_color(rgb(p.muted))
                        .child("No scores yet. Be the first!"),
                );
            }
            let mut list = div()
                .id("leaderboard-scroll")
                .flex()
                .flex_col()
                .gap(px(2.0))
                .h(px(280.0))
                .overflow_y_scroll();
            for entry in &board.entries {
                let highlight = entry.player_id == self.player_id;
                let row_bg = if highlight { p.selected } else { p.cell_bg };
                list = list.child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .p(px(6.0))
                        .rounded_md()
                        .bg(rgb(row_bg))
                        .text_sm()
                        .text_color(rgb(if highlight { 0xffffff } else { p.text }))
                        .child(div().w(px(52.0)).child(format!("#{}", entry.rank)))
                        .child(
                            div()
                                .w(px(190.0))
                                .font_weight(FontWeight::BOLD)
                                .child(entry.nickname.clone()),
                        )
                        .child(div().w(px(100.0)).child(format!("{:06}", entry.best_score)))
                        .child(div().w(px(70.0)).child(entry.lines.to_string()))
                        .child(div().w(px(60.0)).child(entry.level.to_string()))
                        .child(
                            div()
                                .w(px(120.0))
                                .child(format_timestamp(entry.achieved_at_ms)),
                        ),
                );
            }
            table = table.child(list);
            content = content.child(table);
        }

        content = content
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(12.0))
                    .child(
                        button("leaderboard-refresh", "Refresh (R)", &p).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.submit_pending_runs(cx);
                                this.refresh_leaderboard(cx);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        button("leaderboard-back", "Back (Esc)", &p).on_click(
                            cx.listener(|this, _, _, cx| this.return_to_menu(cx)),
                        ),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child("Ranking uses each player's best score; IP rank uses the best score from your current IP."),
            );

        div().size_full().flex().justify_center().child(
            div()
                .id("leaderboard-root")
                .size_full()
                .overflow_y_scroll()
                .flex()
                .justify_center()
                .child(content.p(px(18.0))),
        )
    }

    fn render_history(&self, cx: &mut Context<Self>) -> Div {
        let p = palette(self.settings.theme);
        let mut content = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.accent))
                    .child("GAME RECORDS"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child("Click a record to open the event-based replay."),
            );
        if let Some(status) = &self.status_message {
            content = content.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.danger))
                    .child(status.clone()),
            );
        }

        let mut list = div()
            .id("history-scroll")
            .w(px(700.0))
            .h(px(420.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(4.0));
        if self.records.is_empty() {
            list = list.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child("No games recorded yet."),
            );
        }
        for (index, run) in self.records.iter().enumerate().rev() {
            let replay_label = if run.has_replay() {
                "Replay"
            } else {
                "No replay"
            };
            let submit_label = if run.submitted {
                "Uploaded"
            } else {
                "Local only"
            };
            list = list.child(
                button(format!("history-{index}"), "", &p)
                    .w_full()
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_replay(index, cx)))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .items_center()
                            .w_full()
                            .text_sm()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(div().font_weight(FontWeight::BOLD).child(format!(
                                        "{:06}  ·  {} lines  ·  Lv {}",
                                        run.score, run.lines, run.level
                                    )))
                                    .child(div().text_color(rgb(p.muted)).child(format!(
                                        "{}  ·  {}  ·  {}",
                                        format_timestamp(run.ended_at_ms),
                                        format_duration(run.duration_ms),
                                        replay_label
                                    ))),
                            )
                            .child(
                                div()
                                    .text_color(rgb(if run.submitted { p.accent } else { p.muted }))
                                    .child(submit_label),
                            ),
                    ),
            );
        }
        content = content.child(panel_card(&p).w(px(724.0)).child(list));

        content = content.child(
            div()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(
                    button("history-back", "Back (Esc)", &p)
                        .on_click(cx.listener(|this, _, _, cx| this.return_to_menu(cx))),
                )
                .child(
                    button("history-leaderboard", "Online Leaderboard", &p)
                        .on_click(cx.listener(|this, _, _, cx| this.open_leaderboard(cx))),
                ),
        );
        div().flex().justify_center().child(content.p(px(18.0)))
    }

    fn render_replay(&self, cx: &mut Context<Self>) -> Div {
        let p = palette(self.settings.theme);
        let Some(replay) = self.replay.as_ref() else {
            return div().child("No replay selected");
        };
        let Some(run) = self.replay_run.as_ref() else {
            return div().child("No replay selected");
        };
        let status = if replay.finished {
            "FINISHED"
        } else if replay.playing {
            "PLAYING"
        } else {
            "PAUSED"
        };

        let left = div()
            .w(px(200.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                panel_card(&p)
                    .child(label("REPLAY", &p))
                    .child(stat_row("SCORE", format!("{:06}", replay.game.score), &p))
                    .child(stat_row("LINES", replay.game.lines.to_string(), &p))
                    .child(stat_row("LEVEL", replay.game.level.to_string(), &p))
                    .child(stat_row("STATUS", status.to_string(), &p))
                    .child(div().text_sm().text_color(rgb(p.muted)).child(format!(
                        "Tick {} / {}  ·  {}x",
                        replay.tick.min(replay.total_ticks),
                        replay.total_ticks,
                        replay.speed
                    ))),
            )
            .child(
                panel_card(&p)
                    .child(label("RECORD", &p))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(p.text))
                            .child(format!("Player: {}", run.nickname)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(p.muted))
                            .child(format!("Seed: {}", run.seed)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(p.muted))
                            .child(format!("Events: {}", run.replay_events.len())),
                    ),
            );

        let mut right = panel_card(&p).child(label("NEXT", &p));
        let preview_count = replay.config.preview_count.max(1);
        for index in 0..preview_count {
            let preview =
                render_piece_preview(replay.game.next.get(index).copied(), MINI_CELL_SIZE, &p);
            right = right.child(div().flex().justify_center().child(preview));
        }

        let controls = div()
            .flex()
            .flex_row()
            .gap(px(10.0))
            .child(
                button(
                    "replay-toggle",
                    if replay.playing {
                        "Pause (Space)"
                    } else {
                        "Play (Space)"
                    },
                    &p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(replay) = this.replay.as_mut() {
                        replay.toggle_pause();
                    }
                    cx.notify();
                })),
            )
            .child(
                button("replay-restart", "Restart (R)", &p).on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Some(replay) = this.replay.as_mut() {
                            replay.restart();
                        }
                        cx.notify();
                    },
                )),
            )
            .child(
                button("replay-speed", format!("Speed {}x (Tab)", replay.speed), &p).on_click(
                    cx.listener(|this, _, _, cx| {
                        if let Some(replay) = this.replay.as_mut() {
                            replay.cycle_speed();
                        }
                        cx.notify();
                    }),
                ),
            )
            .child(
                button("replay-back", "Back (Esc)", &p).on_click(cx.listener(|this, _, _, cx| {
                    this.replay = None;
                    this.replay_run = None;
                    this.screen = Screen::History;
                    cx.notify();
                })),
            );

        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap(px(22.0))
                    .child(left)
                    .child(self.render_board_for(&replay.game, self.settings.show_ghost, &p))
                    .child(right),
            )
            .child(controls)
    }

    fn render_settings(&self, cx: &mut Context<Self>) -> Div {
        let p = palette(self.settings.theme);
        let bindings = &self.settings.bindings;
        let mut rows = div()
            .id("settings-scroll")
            .w(px(620.0))
            .h(px(560.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.accent))
                    .child("SETTINGS"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child("Click a setting to change it. Esc: save and return."),
            );

        rows = rows.child(
            row_button(
                "set-theme",
                "Theme",
                format!("{} (click to toggle)", self.settings.theme.label()),
                &p,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings.theme = this.settings.theme.toggled();
                this.save_settings();
                cx.notify();
            })),
        );

        let nickname_value = if self.editing_field == Some(TextField::Nickname) {
            format!("{}▌", self.settings.nickname)
        } else {
            format!("{} (click to edit)", self.settings.nickname)
        };
        rows = rows.child(
            row_button("set-nickname", "Nickname", nickname_value, &p).on_click(cx.listener(
                |this, _, _, cx| {
                    this.editing_field = Some(TextField::Nickname);
                    cx.notify();
                },
            )),
        );

        let server_value = if self.editing_field == Some(TextField::ServerUrl) {
            format!("{}▌", self.settings.server_url)
        } else {
            format!("{} (click to edit)", self.settings.server_label())
        };
        rows = rows.child(
            row_button("set-server", "Server URL", server_value, &p).on_click(cx.listener(
                |this, _, _, cx| {
                    this.editing_field = Some(TextField::ServerUrl);
                    cx.notify();
                },
            )),
        );

        let update_value = self
            .update_status
            .settings_label(CURRENT_VERSION, &self.settings.skipped_update_version);
        rows = rows.child(
            row_button("set-update", "Updates", update_value, &p).on_click(cx.listener(
                |this, _, _, cx| {
                    if !matches!(this.update_status, UpdateStatus::Checking) {
                        this.check_for_updates(cx);
                    }
                },
            )),
        );

        rows = rows.child(
            row_button(
                "set-ghost",
                "Ghost piece",
                if self.settings.show_ghost {
                    "On"
                } else {
                    "Off"
                }
                .to_string(),
                &p,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings.show_ghost = !this.settings.show_ghost;
                this.save_settings();
                cx.notify();
            })),
        );

        rows = rows.child(
            row_button(
                "set-preview",
                "Next preview count",
                format!("{}", self.settings.next_preview_count),
                &p,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings.cycle_preview_count();
                this.save_settings();
                cx.notify();
            })),
        );

        rows = rows.child(
            row_button(
                "set-level",
                "Starting level",
                format!("{}", self.settings.starting_level),
                &p,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings.cycle_starting_level();
                this.save_settings();
                cx.notify();
            })),
        );

        rows = rows.child(
            row_button(
                "set-autosave",
                "Replay autosave",
                if self.settings.replay_autosave {
                    "On"
                } else {
                    "Off"
                }
                .to_string(),
                &p,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings.replay_autosave = !this.settings.replay_autosave;
                this.save_settings();
                cx.notify();
            })),
        );

        rows = rows.child(
            div()
                .mt(px(8.0))
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(p.muted))
                .child("KEY BINDINGS"),
        );

        for action in BindingAction::ALL {
            let key = if self.rebinding == Some(action) {
                "Press a key... (Esc cancel)".to_string()
            } else {
                display_key(action.key(bindings))
            };
            let row_id = match action {
                BindingAction::MoveLeft => "bind-move-left",
                BindingAction::MoveRight => "bind-move-right",
                BindingAction::RotateCcw => "bind-rotate-ccw",
                BindingAction::RotateCw => "bind-rotate-cw",
                BindingAction::SoftDrop => "bind-soft-drop",
                BindingAction::HardDrop => "bind-hard-drop",
                BindingAction::Hold => "bind-hold",
            };
            rows = rows.child(
                row_button(row_id, action.label(), key, &p).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.rebinding = Some(action);
                        this.editing_field = None;
                        cx.notify();
                    },
                )),
            );
        }

        rows = rows.child(
            div()
                .flex()
                .flex_row()
                .gap(px(10.0))
                .mt(px(8.0))
                .child(
                    button("set-reset", "Reset Defaults", &p).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.settings = Settings::default();
                            this.settings.apply_env_override();
                            this.settings.sanitize();
                            this.save_settings();
                            this.editing_field = None;
                            this.rebinding = None;
                            this.status_message = Some("Settings reset to defaults.".to_string());
                            cx.notify();
                        },
                    )),
                )
                .child(
                    button("set-back", "Back (Esc)", &p)
                        .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
                ),
        );

        if let Some(message) = &self.status_message {
            rows = rows.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.accent))
                    .child(message.clone()),
            );
        }

        let ghost_note = if self.editing_field.is_some() {
            "Editing text: type to change, Enter to save, Esc to cancel."
        } else if self.rebinding.is_some() {
            "Rebinding: press the new key, or Esc to cancel."
        } else {
            "Changes are saved immediately to your local settings file."
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .child(panel_card(&p).child(rows))
            .child(div().text_sm().text_color(rgb(p.muted)).child(ghost_note))
    }
}

fn row_button(row_id: &'static str, title: &str, value: String, p: &Palette) -> Stateful<Div> {
    button(row_id, "", p).w_full().justify_start().child(
        div()
            .flex()
            .flex_row()
            .justify_between()
            .items_center()
            .w_full()
            .gap(px(16.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.muted))
                    .child(title.to_string()),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.text))
                    .child(value),
            ),
    )
}

impl Render for TetrisView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus_handle = self.focus_handle.clone();
        let p = palette(self.settings.theme);
        let content = match self.screen {
            Screen::Menu => self.render_menu(cx),
            Screen::Playing => self.render_playing(cx),
            Screen::GameOver => self.render_game_over(cx),
            Screen::Leaderboard => self.render_leaderboard(cx),
            Screen::History => self.render_history(cx),
            Screen::Replay => self.render_replay(cx),
            Screen::Settings => self.render_settings(cx),
        };

        div()
            .id("tetris-root")
            .track_focus(&focus_handle)
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_key_up(cx.listener(Self::handle_key_up))
            .size_full()
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p(px(18.0))
            .child(content)
    }
}

fn panel_card(p: &Palette) -> Div {
    div()
        .bg(rgb(p.panel))
        .border_1()
        .border_color(rgb(p.panel_border))
        .rounded_md()
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
}

fn label(text: &str, p: &Palette) -> Div {
    div()
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(p.muted))
        .child(text.to_string())
}

fn stat_row(title: &str, value: String, p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(label(title, p))
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0xf8fafc))
                .child(value),
        )
}

fn control_row(keys: &str, extra: &str, action: &str, p: &Palette) -> Div {
    let key_text = if extra.is_empty() {
        keys.to_string()
    } else {
        format!("{keys} / {extra}")
    };
    div()
        .flex()
        .justify_between()
        .gap(px(8.0))
        .text_sm()
        .child(div().text_color(rgb(p.text)).child(key_text))
        .child(div().text_color(rgb(p.muted)).child(action.to_string()))
}

fn button(id: impl Into<gpui::ElementId>, text: impl Into<String>, p: &Palette) -> Stateful<Div> {
    div()
        .id(id)
        .cursor_pointer()
        .px(px(14.0))
        .py(px(8.0))
        .rounded_md()
        .border_1()
        .border_color(rgb(p.button_border))
        .bg(rgb(p.button))
        .text_color(rgb(p.text))
        .flex()
        .items_center()
        .justify_center()
        .child(div().font_weight(FontWeight::BOLD).child(text.into()))
}

fn wide_button(id: &'static str, text: &str, primary: bool, p: &Palette) -> Stateful<Div> {
    let mut element = button(id, text, p).w(px(300.0)).py(px(12.0));
    if primary {
        element = element
            .bg(rgb(p.selected))
            .border_color(rgb(p.selected))
            .text_color(rgb(0xffffff));
    }
    element
}

fn display_key(key: &str) -> String {
    match key {
        "left" => "←".to_string(),
        "right" => "→".to_string(),
        "up" => "↑".to_string(),
        "down" => "↓".to_string(),
        "space" => "Space".to_string(),
        "enter" => "Enter".to_string(),
        "escape" => "Esc".to_string(),
        "tab" => "Tab".to_string(),
        "backspace" => "Backspace".to_string(),
        other => other.to_uppercase(),
    }
}

fn kind_color(kind: Kind) -> u32 {
    match kind {
        Kind::I => 0x22d3ee,
        Kind::O => 0xfacc15,
        Kind::T => 0xa855f7,
        Kind::S => 0x22c55e,
        Kind::Z => 0xef4444,
        Kind::J => 0x3b82f6,
        Kind::L => 0xf97316,
    }
}

fn render_board_cell(fill: Option<Kind>, ghost: Option<Kind>, p: &Palette) -> Div {
    let mut cell = div()
        .w(px(CELL_SIZE))
        .h(px(CELL_SIZE))
        .border_1()
        .border_color(rgb(p.cell_border))
        .bg(rgb(p.cell_bg));

    if let Some(kind) = fill {
        cell = cell.bg(rgb(kind_color(kind))).border_color(rgb(0x020617));
    } else if let Some(kind) = ghost {
        cell = cell.bg(rgb(p.cell_bg)).border_color(rgb(kind_color(kind)));
    }

    cell
}

fn render_piece_preview(kind: Option<Kind>, cell_size: f32, p: &Palette) -> Div {
    let cells = kind.map(|kind| kind.cells(0)).unwrap_or_default();
    let rows = (0..4).map(|y| {
        let row = (0..4).map(|x| {
            let filled = kind.is_some_and(|_| {
                cells
                    .iter()
                    .any(|(cell_x, cell_y)| *cell_x == x && *cell_y == y)
            });
            let mut cell = div()
                .w(px(cell_size))
                .h(px(cell_size))
                .border_1()
                .border_color(rgb(p.cell_border))
                .bg(rgb(p.cell_bg));
            if filled {
                cell = cell
                    .bg(rgb(kind_color(kind.expect("filled preview has a kind"))))
                    .border_color(rgb(0x020617));
            }
            cell
        });
        div().flex().flex_row().children(row)
    });

    div().flex().flex_col().children(rows)
}

fn format_duration(duration_ms: u64) -> String {
    let total_seconds = duration_ms / 1000;
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes:02}:{seconds:02}")
}

fn format_timestamp(ms: u64) -> String {
    let total_seconds = ms / 1000;
    let days = (total_seconds / 86_400) as i64;
    let day_seconds = total_seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        day_seconds / 3600,
        (day_seconds % 3600) / 60
    )
}

fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("cmd-w", CloseWindow, None),
            ]);
            cx.set_menus([Menu::new("Tetris").items([
                MenuItem::os_submenu("Services", SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action("Quit Tetris", Quit),
            ])]);

            let bounds = Bounds::centered(None, size(px(980.0), px(760.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Tetris".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |window, cx| {
                    cx.new(|cx| {
                        let focus_handle = cx.focus_handle();
                        focus_handle.focus(window, cx);
                        TetrisView::new(focus_handle, cx)
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
