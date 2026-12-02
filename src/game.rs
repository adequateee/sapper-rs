use std::collections::VecDeque;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Beginner,
    Intermediate,
    Expert,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardConfig {
    pub rows: usize,
    pub cols: usize,
    pub mines: usize,
}

impl BoardConfig {
    pub fn from_preset(preset: Preset) -> Self {
        match preset {
            Preset::Beginner => Self {
                rows: 9,
                cols: 9,
                mines: 10,
            },
            Preset::Intermediate => Self {
                rows: 16,
                cols: 16,
                mines: 40,
            },
            Preset::Expert => Self {
                rows: 16,
                cols: 30,
                mines: 99,
            },
            Preset::Custom => Self {
                rows: 12,
                cols: 12,
                mines: 20,
            },
        }
    }

    pub fn sanitized(rows: usize, cols: usize, mines: usize) -> Self {
        let rows = rows.clamp(5, 30);
        let cols = cols.clamp(5, 40);
        let max_mines = rows * cols - 1;
        let mines = mines.clamp(1, max_mines);
        Self { rows, cols, mines }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellState {
    Hidden,
    Revealed,
    Flagged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Ready,
    Playing,
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cell {
    pub has_mine: bool,
    pub adjacent_mines: u8,
    pub state: CellState,
    pub reveal_distance: u16,
}

impl Default for CellState {
    fn default() -> Self {
        Self::Hidden
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevealOutcome {
    pub changed: bool,
    pub revealed_positions: Vec<(usize, usize)>,
    pub hit_mine: Option<(usize, usize)>,
    pub won: bool,
}

impl RevealOutcome {
    pub fn no_change() -> Self {
        Self {
            changed: false,
            revealed_positions: Vec::new(),
            hit_mine: None,
            won: false,
        }
    }
}

pub struct Board {
    pub config: BoardConfig,
    pub cells: Vec<Cell>,
    pub status: GameStatus,
    pub flags_placed: usize,
    pub revealed_safe: usize,
    pub exploded_at: Option<(usize, usize)>,
    start_time: Option<Instant>,
    finish_secs: Option<f32>,
}

impl Board {
    pub fn new(config: BoardConfig) -> Self {
        let total = config.rows * config.cols;
        Self {
            config,
            cells: vec![Cell::default(); total],
            status: GameStatus::Ready,
            flags_placed: 0,
            revealed_safe: 0,
            exploded_at: None,
            start_time: None,
            finish_secs: None,
        }
    }

    pub fn idx(&self, r: usize, c: usize) -> usize {
        r * self.config.cols + c
    }

    pub fn cell(&self, r: usize, c: usize) -> &Cell {
        &self.cells[self.idx(r, c)]
    }

    pub fn neighbors(&self, r: usize, c: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::with_capacity(8);
        for dr in -1isize..=1 {
            for dc in -1isize..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr >= 0
                    && nc >= 0
                    && (nr as usize) < self.config.rows
                    && (nc as usize) < self.config.cols
                {
                    out.push((nr as usize, nc as usize));
                }
            }
        }
        out
    }

    fn place_mines(&mut self, safe_r: usize, safe_c: usize, seed: u64) {
        let total = self.config.rows * self.config.cols;
        let use_3x3 = total >= self.config.mines + 9;
        let mut candidates = Vec::with_capacity(total);

        for r in 0..self.config.rows {
            for c in 0..self.config.cols {
                let in_safe = if use_3x3 {
                    r.abs_diff(safe_r) <= 1 && c.abs_diff(safe_c) <= 1
                } else {
                    r == safe_r && c == safe_c
                };
                if !in_safe {
                    candidates.push((r, c));
                }
            }
        }

        let mut rng = fastrand::Rng::with_seed(seed);
        rng.shuffle(&mut candidates);

        for &(mr, mc) in candidates.iter().take(self.config.mines) {
            let idx = self.idx(mr, mc);
            self.cells[idx].has_mine = true;
        }

        for r in 0..self.config.rows {
            for c in 0..self.config.cols {
                let idx = self.idx(r, c);
                if self.cells[idx].has_mine {
                    continue;
                }
                let count = self
                    .neighbors(r, c)
                    .into_iter()
                    .filter(|&(nr, nc)| self.cell(nr, nc).has_mine)
                    .count() as u8;
                self.cells[idx].adjacent_mines = count;
            }
        }
    }

    pub fn reveal(&mut self, r: usize, c: usize) -> RevealOutcome {
        self.reveal_with_seed(r, c, fastrand::u64(..), Instant::now())
    }

    pub fn reveal_with_seed(
        &mut self,
        r: usize,
        c: usize,
        seed: u64,
        now: Instant,
    ) -> RevealOutcome {
        if r >= self.config.rows || c >= self.config.cols {
            return RevealOutcome::no_change();
        }
        if matches!(self.status, GameStatus::Won | GameStatus::Lost) {
            return RevealOutcome::no_change();
        }

        let start_idx = self.idx(r, c);
        if self.cells[start_idx].state != CellState::Hidden {
            return RevealOutcome::no_change();
        }

        if self.status == GameStatus::Ready {
            self.place_mines(r, c, seed);
            self.status = GameStatus::Playing;
            self.start_time = Some(now);
        }

        self.flood_reveal_from(&[(r, c)], now)
    }

    fn flood_reveal_from(&mut self, seeds: &[(usize, usize)], now: Instant) -> RevealOutcome {
        let mut queue = VecDeque::new();
        let mut revealed_positions = Vec::new();

        for &(sr, sc) in seeds {
            let idx = self.idx(sr, sc);
            if self.cells[idx].state != CellState::Hidden {
                continue;
            }
            if self.cells[idx].has_mine {
                self.trigger_loss(sr, sc, now);
                return RevealOutcome {
                    changed: true,
                    revealed_positions,
                    hit_mine: Some((sr, sc)),
                    won: false,
                };
            }
            self.cells[idx].state = CellState::Revealed;
            self.cells[idx].reveal_distance = 0;
            self.revealed_safe += 1;
            revealed_positions.push((sr, sc));
            if self.cells[idx].adjacent_mines == 0 {
                queue.push_back((sr, sc, 0u16));
            }
        }

        while let Some((cr, cc, dist)) = queue.pop_front() {
            for (nr, nc) in self.neighbors(cr, cc) {
                let n_idx = self.idx(nr, nc);
                if self.cells[n_idx].state != CellState::Hidden || self.cells[n_idx].has_mine {
                    continue;
                }
                let next_dist = dist.saturating_add(1);
                self.cells[n_idx].state = CellState::Revealed;
                self.cells[n_idx].reveal_distance = next_dist;
                self.revealed_safe += 1;
                revealed_positions.push((nr, nc));
                if self.cells[n_idx].adjacent_mines == 0 {
                    queue.push_back((nr, nc, next_dist));
                }
            }
        }

        let won = self.check_win(now);
        RevealOutcome {
            changed: !revealed_positions.is_empty(),
            revealed_positions,
            hit_mine: None,
            won,
        }
    }

    fn trigger_loss(&mut self, boom_r: usize, boom_c: usize, now: Instant) {
        self.status = GameStatus::Lost;
        self.exploded_at = Some((boom_r, boom_c));
        self.finish_secs = Some(self.elapsed_secs_at(now));
        for cell in &mut self.cells {
            if cell.has_mine && cell.state == CellState::Hidden {
                cell.state = CellState::Revealed;
            }
        }
    }

    fn check_win(&mut self, now: Instant) -> bool {
        let total_safe = self.config.rows * self.config.cols - self.config.mines;
        if self.revealed_safe >= total_safe && self.status == GameStatus::Playing {
            self.finish_secs = Some(self.elapsed_secs_at(now));
            self.status = GameStatus::Won;
            for cell in &mut self.cells {
                if cell.has_mine && cell.state == CellState::Hidden {
                    cell.state = CellState::Flagged;
                    self.flags_placed += 1;
                }
            }
            return true;
        }
        false
    }

    pub fn toggle_flag(&mut self, r: usize, c: usize) -> bool {
        if r >= self.config.rows || c >= self.config.cols {
            return false;
        }
        if matches!(self.status, GameStatus::Won | GameStatus::Lost) {
            return false;
        }
        let idx = self.idx(r, c);
        match self.cells[idx].state {
            CellState::Hidden => {
                self.cells[idx].state = CellState::Flagged;
                self.flags_placed += 1;
                true
            }
            CellState::Flagged => {
                self.cells[idx].state = CellState::Hidden;
                self.flags_placed = self.flags_placed.saturating_sub(1);
                true
            }
            CellState::Revealed => false,
        }
    }

    pub fn chord(&mut self, r: usize, c: usize) -> RevealOutcome {
        self.chord_at(r, c, Instant::now())
    }

    pub fn chord_at(&mut self, r: usize, c: usize, now: Instant) -> RevealOutcome {
        if r >= self.config.rows || c >= self.config.cols || self.status != GameStatus::Playing {
            return RevealOutcome::no_change();
        }
        let cell = *self.cell(r, c);
        if cell.state != CellState::Revealed || cell.adjacent_mines == 0 {
            return RevealOutcome::no_change();
        }

        let neighbors = self.neighbors(r, c);
        let flagged = neighbors
            .iter()
            .filter(|&&(nr, nc)| self.cell(nr, nc).state == CellState::Flagged)
            .count();
        if flagged != cell.adjacent_mines as usize {
            return RevealOutcome::no_change();
        }

        let targets: Vec<(usize, usize)> = neighbors
            .into_iter()
            .filter(|&(nr, nc)| self.cell(nr, nc).state == CellState::Hidden)
            .collect();
        if targets.is_empty() {
            return RevealOutcome::no_change();
        }
        self.flood_reveal_from(&targets, now)
    }

    pub fn mines_remaining(&self) -> isize {
        self.config.mines as isize - self.flags_placed as isize
    }

    pub fn elapsed_secs(&self) -> f32 {
        self.elapsed_secs_at(Instant::now())
    }

    pub fn elapsed_secs_at(&self, now: Instant) -> f32 {
        if let Some(done) = self.finish_secs {
            return done;
        }
        match self.start_time {
            Some(start) => now.saturating_duration_since(start).as_secs_f32(),
            None => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board_with_mines(rows: usize, cols: usize, mines: &[(usize, usize)]) -> Board {
        let cfg = BoardConfig {
            rows,
            cols,
            mines: mines.len(),
        };
        let mut board = Board::new(cfg);
        board.status = GameStatus::Playing;
        board.start_time = Some(Instant::now());
        for &(mr, mc) in mines {
            let idx = board.idx(mr, mc);
            board.cells[idx].has_mine = true;
        }
        for r in 0..rows {
            for c in 0..cols {
                let idx = board.idx(r, c);
                if !board.cells[idx].has_mine {
                    board.cells[idx].adjacent_mines = board
                        .neighbors(r, c)
                        .into_iter()
                        .filter(|&(nr, nc)| board.cell(nr, nc).has_mine)
                        .count() as u8;
                }
            }
        }
        board
    }

    #[test]
    fn first_click_never_hits_mine_and_keeps_3x3_safe_zone() {
        let cfg = BoardConfig::from_preset(Preset::Beginner);
        let mut board = Board::new(cfg);
        let now = Instant::now();

        let outcome = board.reveal_with_seed(4, 4, 42, now);

        assert!(outcome.changed);
        assert!(outcome.hit_mine.is_none());
        assert_eq!(board.status, GameStatus::Playing);

        for dr in -1isize..=1 {
            for dc in -1isize..=1 {
                let nr = (4isize + dr) as usize;
                let nc = (4isize + dc) as usize;
                assert!(
                    !board.cell(nr, nc).has_mine,
                    "mine placed in 3x3 safe zone at ({nr}, {nc})"
                );
            }
        }

        let total_mines = board.cells.iter().filter(|c| c.has_mine).count();
        assert_eq!(total_mines, cfg.mines);
    }

    #[test]
    fn flagging_prevents_reveal_and_updates_counter() {
        let mut board = board_with_mines(5, 5, &[(0, 0)]);
        assert_eq!(board.mines_remaining(), 1);
        assert!(board.toggle_flag(0, 0));
        assert_eq!(board.cell(0, 0).state, CellState::Flagged);
        assert_eq!(board.mines_remaining(), 0);

        let outcome = board.reveal(0, 0);
        assert!(!outcome.changed);

        assert!(board.toggle_flag(0, 0));
        assert_eq!(board.cell(0, 0).state, CellState::Hidden);
        assert_eq!(board.mines_remaining(), 1);
    }

    #[test]
    fn chord_opens_neighbors_when_flag_count_matches() {
        let mut board = board_with_mines(3, 3, &[(0, 0)]);
        board.reveal(1, 1);
        assert_eq!(board.cell(1, 1).adjacent_mines, 1);
        board.toggle_flag(0, 0);

        let outcome = board.chord(1, 1);
        assert!(outcome.changed);
        assert!(outcome.hit_mine.is_none());
        assert!(outcome.won);
        assert_eq!(board.status, GameStatus::Won);
    }

    #[test]
    fn wrong_flag_chord_triggers_loss_and_records_explosion() {
        let mut board = board_with_mines(3, 3, &[(0, 0)]);
        board.reveal(1, 1);
        board.toggle_flag(0, 1);

        let outcome = board.chord(1, 1);
        assert!(outcome.changed);
        assert_eq!(outcome.hit_mine, Some((0, 0)));
        assert_eq!(board.status, GameStatus::Lost);
        assert_eq!(board.exploded_at, Some((0, 0)));
    }

    #[test]
    fn timer_freezes_after_win() {
        use std::time::Duration;
        let t0 = Instant::now();
        let mut board = board_with_mines(2, 2, &[(0, 0)]);
        board.start_time = Some(t0);

        board.reveal_with_seed(0, 1, 1, t0 + Duration::from_secs(2));
        board.reveal_with_seed(1, 0, 1, t0 + Duration::from_secs(4));
        let out = board.reveal_with_seed(1, 1, 1, t0 + Duration::from_secs(5));
        assert!(out.won);
        assert!((board.elapsed_secs_at(t0 + Duration::from_secs(99)) - 5.0).abs() < 0.01);
    }
}
