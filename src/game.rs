use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;
pub const NEXT_PREVIEW_COUNT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConfig {
    pub preview_count: usize,
    pub starting_level: u32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            preview_count: NEXT_PREVIEW_COUNT,
            starting_level: 1,
        }
    }
}

impl GameConfig {
    pub fn sanitized(self) -> Self {
        Self {
            preview_count: self.preview_count.clamp(1, 5),
            starting_level: self.starting_level.clamp(1, 10),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::I,
        Kind::O,
        Kind::T,
        Kind::S,
        Kind::Z,
        Kind::J,
        Kind::L,
    ];

    /// 4x4 rotation-state-0 matrix. All non-I/O pieces fit in the left 3 columns
    /// so that spawning at x = 3 centers them on the 10-wide board.
    fn matrix(self) -> [[u8; 4]; 4] {
        match self {
            Kind::I => [[0, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
            Kind::O => [[0, 0, 0, 0], [0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0]],
            Kind::T => [[0, 0, 0, 0], [0, 1, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0]],
            Kind::S => [[0, 0, 0, 0], [0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0]],
            Kind::Z => [[0, 0, 0, 0], [1, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0]],
            Kind::J => [[0, 0, 0, 0], [1, 0, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0]],
            Kind::L => [[0, 0, 0, 0], [0, 0, 1, 0], [1, 1, 1, 0], [0, 0, 0, 0]],
        }
    }

    fn matrix_for_rotation(self, rotation: u8) -> [[u8; 4]; 4] {
        let mut matrix = self.matrix();
        for _ in 0..(rotation % 4) {
            matrix = rotate_matrix_cw(matrix);
        }
        matrix
    }

    pub fn cells(self, rotation: u8) -> Vec<(i32, i32)> {
        let matrix = self.matrix_for_rotation(rotation);
        let mut cells = Vec::with_capacity(4);
        for (y, row) in matrix.iter().enumerate() {
            for (x, filled) in row.iter().enumerate() {
                if *filled != 0 {
                    cells.push((x as i32, y as i32));
                }
            }
        }
        cells
    }
}

fn rotate_matrix_cw(matrix: [[u8; 4]; 4]) -> [[u8; 4]; 4] {
    let mut rotated = [[0u8; 4]; 4];
    for (y, row) in matrix.iter().enumerate() {
        for (x, value) in row.iter().enumerate() {
            rotated[x][3 - y] = *value;
        }
    }
    rotated
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub rotation: u8,
}

impl Piece {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            x: 3,
            y: 0,
            rotation: 0,
        }
    }

    pub fn cells(&self) -> Vec<(i32, i32)> {
        self.kind
            .cells(self.rotation)
            .into_iter()
            .map(|(x, y)| (x + self.x, y + self.y))
            .collect()
    }
}

pub type Board = [[Option<Kind>; BOARD_WIDTH]; BOARD_HEIGHT];

#[derive(Clone, Debug)]
struct Bag {
    state: u64,
    bag: Vec<Kind>,
}

impl Bag {
    fn new(seed: u64) -> Self {
        let state = if seed == 0 {
            0x9e37_79b9_7f4a_7c15
        } else {
            seed
        };
        let mut bag = Self {
            state,
            bag: Vec::with_capacity(7),
        };
        bag.refill();
        bag
    }

    fn refill(&mut self) {
        let mut pieces = Kind::ALL.to_vec();
        for i in (1..pieces.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            pieces.swap(i, j);
        }
        self.bag = pieces;
    }

    fn next(&mut self) -> Kind {
        if self.bag.is_empty() {
            self.refill();
        }
        self.bag.pop().expect("bag is refilled when empty")
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    pub board: Board,
    pub current: Piece,
    pub next: VecDeque<Kind>,
    pub hold: Option<Kind>,
    pub hold_used: bool,
    pub score: u32,
    pub lines: u32,
    pub level: u32,
    pub game_over: bool,
    gravity_accum: f32,
    bag: Bag,
}

impl Game {
    #[cfg(test)]
    pub fn new(seed: u64) -> Self {
        Self::new_with_config(seed, GameConfig::default())
    }

    pub fn new_with_config(seed: u64, config: GameConfig) -> Self {
        let config = config.sanitized();
        let mut bag = Bag::new(seed);
        let first = Piece::new(bag.next());
        let next = (0..config.preview_count).map(|_| bag.next()).collect();
        Self {
            board: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
            current: first,
            next,
            hold: None,
            hold_used: false,
            score: 0,
            lines: 0,
            level: config.starting_level,
            game_over: false,
            gravity_accum: 0.0,
            bag,
        }
    }

    fn pull_next(&mut self) -> Kind {
        let kind = self
            .next
            .pop_front()
            .expect("preview queue always contains pieces");
        self.next.push_back(self.bag.next());
        kind
    }

    fn can_place(&self, piece: &Piece) -> bool {
        piece.cells().into_iter().all(|(x, y)| {
            x >= 0
                && x < BOARD_WIDTH as i32
                && y >= 0
                && y < BOARD_HEIGHT as i32
                && self.board[y as usize][x as usize].is_none()
        })
    }

    fn spawn_kind(&mut self, kind: Kind) {
        let piece = Piece::new(kind);
        if self.can_place(&piece) {
            self.current = piece;
        } else {
            self.current = piece;
            self.game_over = true;
        }
    }

    pub fn move_left(&mut self) -> bool {
        self.try_shift(-1, 0)
    }

    pub fn move_right(&mut self) -> bool {
        self.try_shift(1, 0)
    }

    fn try_shift(&mut self, dx: i32, dy: i32) -> bool {
        if self.game_over {
            return false;
        }
        let mut candidate = self.current;
        candidate.x += dx;
        candidate.y += dy;
        if self.can_place(&candidate) {
            self.current = candidate;
            true
        } else {
            false
        }
    }

    pub fn rotate_cw(&mut self) -> bool {
        self.rotate(true)
    }

    pub fn rotate_ccw(&mut self) -> bool {
        self.rotate(false)
    }

    fn rotate(&mut self, clockwise: bool) -> bool {
        if self.game_over || self.current.kind == Kind::O {
            return false;
        }

        let next_rotation = if clockwise {
            (self.current.rotation + 1) % 4
        } else {
            (self.current.rotation + 3) % 4
        };
        let kicks = [
            (0, 0),
            (-1, 0),
            (1, 0),
            (-2, 0),
            (2, 0),
            (0, -1),
            (-1, -1),
            (1, -1),
        ];

        for (dx, dy) in kicks {
            let candidate = Piece {
                kind: self.current.kind,
                x: self.current.x + dx,
                y: self.current.y + dy,
                rotation: next_rotation,
            };
            if self.can_place(&candidate) {
                self.current = candidate;
                return true;
            }
        }
        false
    }

    pub fn hard_drop(&mut self) -> u32 {
        if self.game_over {
            return 0;
        }
        let mut distance = 0u32;
        while self.try_shift(0, 1) {
            distance += 1;
        }
        self.score += distance * 2;
        self.lock_piece();
        distance
    }

    pub fn hold(&mut self) -> bool {
        if self.game_over || self.hold_used {
            return false;
        }

        let current_kind = self.current.kind;
        if let Some(held_kind) = self.hold {
            self.hold = Some(current_kind);
            self.spawn_kind(held_kind);
        } else {
            self.hold = Some(current_kind);
            let next_kind = self.pull_next();
            self.spawn_kind(next_kind);
        }
        self.hold_used = true;
        true
    }

    /// Advances gravity. Returns true when the board state changed.
    pub fn tick(&mut self, dt: f32, soft_drop: bool) -> bool {
        if self.game_over {
            return false;
        }
        let dt = dt.clamp(0.0, 0.1);
        let interval = if soft_drop {
            0.04
        } else {
            self.fall_interval()
        };
        self.gravity_accum += dt;
        let mut changed = false;
        while self.gravity_accum >= interval && !self.game_over {
            self.gravity_accum -= interval;
            changed |= self.step_down(soft_drop);
        }
        changed
    }

    pub fn fall_interval(&self) -> f32 {
        let ms = 800.0 - (self.level.saturating_sub(1) as f32) * 70.0;
        ms.max(80.0) / 1000.0
    }

    fn step_down(&mut self, soft_drop: bool) -> bool {
        if self.try_shift(0, 1) {
            if soft_drop {
                self.score += 1;
            }
            true
        } else {
            self.lock_piece();
            true
        }
    }

    fn lock_piece(&mut self) {
        let cells = self.current.cells();
        for (x, y) in cells {
            if x >= 0 && x < BOARD_WIDTH as i32 && y >= 0 && y < BOARD_HEIGHT as i32 {
                self.board[y as usize][x as usize] = Some(self.current.kind);
            }
        }

        let cleared = self.clear_lines();
        if cleared > 0 {
            let base = match cleared {
                1 => 100,
                2 => 300,
                3 => 500,
                4 => 800,
                _ => 0,
            };
            self.score += base * self.level;
            self.lines += cleared;
            self.level = self.lines / 10 + 1;
        }

        self.hold_used = false;
        self.gravity_accum = 0.0;
        let next_kind = self.pull_next();
        self.spawn_kind(next_kind);
    }

    fn clear_lines(&mut self) -> u32 {
        let mut new_board: Board = [[None; BOARD_WIDTH]; BOARD_HEIGHT];
        let mut write_row = BOARD_HEIGHT;
        let mut cleared = 0u32;

        for y in (0..BOARD_HEIGHT).rev() {
            let full = self.board[y].iter().all(|cell| cell.is_some());
            if full {
                cleared += 1;
            } else {
                write_row -= 1;
                new_board[write_row] = self.board[y];
            }
        }
        self.board = new_board;
        cleared
    }

    pub fn ghost_piece(&self) -> Piece {
        let mut ghost = self.current;
        if self.game_over {
            return ghost;
        }
        loop {
            let mut candidate = ghost;
            candidate.y += 1;
            if self.can_place(&candidate) {
                ghost = candidate;
            } else {
                break;
            }
        }
        ghost
    }
}

pub fn random_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bag_yields_each_tetromino_once_per_cycle() {
        let mut bag = Bag::new(42);
        let mut seen = Vec::new();
        for _ in 0..7 {
            seen.push(bag.next());
        }
        let mut sorted = seen.clone();
        sorted.sort_by_key(|kind| format!("{kind:?}"));
        let mut expected = Kind::ALL.to_vec();
        expected.sort_by_key(|kind| format!("{kind:?}"));
        assert_eq!(sorted, expected);

        let first_cycle = seen;
        let mut second_cycle = Vec::new();
        for _ in 0..7 {
            second_cycle.push(bag.next());
        }
        let mut second_sorted = second_cycle.clone();
        second_sorted.sort_by_key(|kind| format!("{kind:?}"));
        assert_eq!(second_sorted, expected);
        assert_ne!(first_cycle, second_cycle);
    }

    #[test]
    fn move_respects_walls() {
        let mut game = Game::new(1);
        game.current = Piece::new(Kind::T);
        for _ in 0..20 {
            game.move_left();
        }
        assert!(game.current.cells().iter().all(|(x, _)| *x >= 0));
        assert!(game.current.cells().iter().any(|(x, _)| *x == 0));

        for _ in 0..20 {
            game.move_right();
        }
        assert!(
            game.current
                .cells()
                .iter()
                .all(|(x, _)| *x < BOARD_WIDTH as i32)
        );
        assert!(
            game.current
                .cells()
                .iter()
                .any(|(x, _)| *x == BOARD_WIDTH as i32 - 1)
        );
    }

    #[test]
    fn rotation_preserves_cell_count_and_can_kick() {
        let mut game = Game::new(2);
        game.current = Piece::new(Kind::T);
        assert_eq!(game.current.cells().len(), 4);

        for _ in 0..4 {
            assert!(game.rotate_cw());
            assert_eq!(game.current.cells().len(), 4);
        }
        assert_eq!(game.current.rotation, 0);

        for _ in 0..10 {
            game.move_left();
        }
        let before = game.current;
        assert!(game.rotate_cw());
        assert!(game.can_place(&game.current));
        assert_ne!(before.rotation, game.current.rotation);
    }

    #[test]
    fn clockwise_and_counterclockwise_are_inverses() {
        for kind in Kind::ALL {
            if kind == Kind::O {
                continue;
            }
            let base = Piece::new(kind).cells();
            let mut game = Game::new(3);
            game.board = [[None; BOARD_WIDTH]; BOARD_HEIGHT];
            game.current = Piece::new(kind);
            game.current.x = 3;
            game.current.y = 0;
            assert!(game.rotate_cw());
            assert!(game.rotate_ccw());
            let mut now = game.current.cells();
            let mut original = base;
            now.sort();
            original.sort();
            assert_eq!(now, original, "kind {kind:?}");
        }
    }

    #[test]
    fn hard_drop_locks_at_bottom_and_spawns_next() {
        let mut game = Game::new(4);
        let locked_kind = game.current.kind;
        let next_kind = *game.next.front().unwrap();
        let score_before = game.score;

        let distance = game.hard_drop();
        assert!(distance > 0);
        assert!(!game.game_over);
        assert_eq!(game.current.kind, next_kind);
        assert!(game.score > score_before);

        let locked_cells: Vec<_> = game
            .board
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter_map(move |(x, cell)| (*cell == Some(locked_kind)).then_some((x, y)))
            })
            .collect();
        assert_eq!(locked_cells.len(), 4);
        assert_eq!(
            locked_cells.iter().map(|(_, y)| *y).max(),
            Some(BOARD_HEIGHT - 1)
        );
    }

    #[test]
    fn full_line_is_cleared_and_scored() {
        let mut game = Game::new(5);
        for (x, cell) in game.board[BOARD_HEIGHT - 1].iter_mut().enumerate() {
            *cell = if (3..=6).contains(&x) {
                None
            } else {
                Some(Kind::T)
            };
        }
        game.current = Piece {
            kind: Kind::I,
            x: 3,
            y: 18,
            rotation: 0,
        };
        let score_before = game.score;
        game.hard_drop();

        assert_eq!(game.lines, 1);
        assert!(game.score >= score_before + 100);
        assert!(
            game.board[BOARD_HEIGHT - 1]
                .iter()
                .all(|cell| cell.is_none())
        );
    }

    #[test]
    fn four_lines_clear_scores_tetris() {
        let mut game = Game::new(6);
        for row in game.board.iter_mut().skip(BOARD_HEIGHT - 4) {
            for (x, cell) in row.iter_mut().enumerate() {
                *cell = if x == 5 { None } else { Some(Kind::J) };
            }
        }
        game.current = Piece {
            kind: Kind::I,
            x: 3,
            y: BOARD_HEIGHT as i32 - 4,
            rotation: 1,
        };
        let score_before = game.score;
        game.hard_drop();

        assert_eq!(game.lines, 4);
        assert_eq!(game.score, score_before + 800);
    }

    #[test]
    fn hold_works_only_once_until_lock() {
        let mut game = Game::new(7);
        let initial_kind = game.current.kind;
        let next_kind = *game.next.front().unwrap();

        assert!(game.hold());
        assert_eq!(game.hold, Some(initial_kind));
        assert_eq!(game.current.kind, next_kind);
        assert!(game.hold_used);

        assert!(!game.hold());
        assert_eq!(game.current.kind, next_kind);

        game.hard_drop();
        assert!(!game.hold_used);
        let after_lock_kind = game.current.kind;
        assert!(game.hold());
        assert_eq!(game.current.kind, initial_kind);
        assert_eq!(game.hold, Some(after_lock_kind));
    }

    #[test]
    fn soft_drop_is_faster_than_normal_gravity() {
        let mut normal = Game::new(8);
        let mut soft = Game::new(8);
        let normal_y = normal.current.y;
        let soft_y = soft.current.y;

        assert!(!normal.tick(0.05, false));
        assert_eq!(normal.current.y, normal_y);

        assert!(soft.tick(0.05, true));
        assert_eq!(soft.current.y, soft_y + 1);
    }

    #[test]
    fn preview_queue_stays_full() {
        let game = Game::new(9);
        assert_eq!(game.next.len(), NEXT_PREVIEW_COUNT);
    }

    #[test]
    fn game_over_when_spawn_is_blocked() {
        let mut game = Game::new(10);
        game.board[1][4] = Some(Kind::Z);
        game.spawn_kind(Kind::T);
        assert!(game.game_over);
        assert!(!game.move_left());
        assert!(!game.rotate_cw());
    }

    #[test]
    fn ghost_rests_at_landing_position() {
        let game = Game::new(11);
        let ghost = game.ghost_piece();
        assert!(ghost.y >= game.current.y);
        let mut candidate = ghost;
        candidate.y += 1;
        assert!(!game.can_place(&candidate));
    }
}
