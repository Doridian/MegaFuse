//! A walk out from the cell at `CELL_X`, `CELL_Y` in each of the four
//! directions (0 up, 1 right, 2 down, 3 left), up to `REACH` cells, the
//! cells met marked through `func_00625C` (`f_cell_timers.rs`) and
//! handed on by what is in them (`func_0060CC`, `func_006112`).

use super::g_objects::Slot;
use crate::Game;

/// What `func_006112` leaves that `func_0060CC` hands to the next
/// walk: d0, d1 and d2 as left, the sprite record (d5, a5) and the
/// task (d6, a6).
#[derive(Clone, Copy)]
pub struct Walked {
    pub d0: u32,
    pub d1: u32,
    pub d2: u32,
    pub sprite: Slot,
    pub task: Slot,
}

/// What `func_0060CC` leaves that its callers read: d0, d1 and d2 as
/// the walks leave them, and the task's index (d6).
#[derive(Clone, Copy)]
pub struct Spread {
    pub d0: u32,
    pub d1: u32,
    pub d2: u32,
    pub task_index: u32,
}

/// Flags: while bit 3 is set, `func_0060CC` does nothing.
const FLAGS: u32 = 0xFF9540;
const FLAGS_NO_WALK: u8 = 1 << 3;
/// The cell at `CELL_AT`'s address in the cell map, kept by
/// `func_00167A` (a long; `a_cells.rs`).
const CELL_AT: u32 = 0xFF9ED6;
/// A cell (column, row; a word together).
const CELL_X: u32 = 0xFF9F08;
const CELL_Y: u32 = 0xFF9F09;
/// The map's width (in cells, a byte).
const WIDTH: u32 = 0xFF9EB2;
/// The direction being walked (0 to 3), how many cells a walk goes,
/// and how many it has still to go.
const DIRECTION: u32 = 0xFFAABD;
const REACH: u32 = 0xFFAABE;
const TO_GO: u32 = 0xFFAABF;
/// Compared with 2 after a cell holding 2 is marked (`func_00D8BE`).
const MODE: u32 = 0xFF953A;

/// Steps by direction, column (D_00620E) and row (D_006212), signed
/// bytes.
const STEP_X: u32 = 0x00620E;
const STEP_Y: u32 = 0x006212;
/// The routines that move `CELL_AT` a cell in each direction (a long
/// each: `func_006238`, `func_006244`, `func_00624A`, `func_006256`).
const MOVES: u32 = 0x006228;

/// The command `func_0060CC` sends the Z80 (`func_0034B6`).
const WALK_COMMAND: u8 = 0x31;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

impl Game {
    /// `func_0060CC`: unless `FLAGS` says not to, the cell at `CELL_AT`
    /// marked with 6 (8 put in it first, if it wasn't empty), the Z80
    /// sent `WALK_COMMAND`, and the walk made in each direction
    /// (`func_006112`), from `sprite` (d5, a5) and `task` (d6, a6).
    /// Gives back what the walks leave ([`Spread`]).
    pub fn r_0060cc(&mut self, d0: u32, d1: u32, d2: u32, sprite: Slot, task: Slot) -> Spread {
        if self.read8(FLAGS) & FLAGS_NO_WALK != 0 {
            return Spread { d0, d1, d2, task_index: task.index };
        }
        let mut d0 = d0;
        let cell = self.read32(CELL_AT);
        let held = self.read8(cell);
        d0 = low_byte(d0, held);
        if held != 0 {
            self.r_001984();
            d0 = low_byte(d0, 6);
            self.r_00625c(d0);
        }
        d0 = low_byte(d0, WALK_COMMAND);
        self.r_0034b6(d0);
        let mut walked = Walked { d0, d1, d2, sprite, task };
        self.write8(DIRECTION, 0);
        for direction in 1..=4u8 {
            let Walked { d0, d1, d2, sprite, task } = walked;
            walked = self.r_006112(d0, d1, d2, sprite, task);
            self.write8(DIRECTION, direction);
        }
        Spread { d0: walked.d0, d1: walked.d1, d2: walked.d2, task_index: walked.task.index }
    }

    /// `func_006112`: the walk in direction `DIRECTION` from `CELL_X`,
    /// `CELL_Y` (put back after): each cell on until `REACH` of them,
    /// marked (`func_00625C`) with 7 in it (`func_00198E`), the mark
    /// the direction's axis plus 4, or the direction itself at the
    /// last.  It stops at a cell holding 0, 4 or 8; one holding 1 goes
    /// to `func_005E0E`, 2 to `func_0065B6` (and is marked with 3 in
    /// it, unless that says not to), 5 to `func_0066FE`.  A last cell
    /// holding 7 has the next one looked at too.  From d0, d1, d2,
    /// `sprite` (d5, a5) and `task` (d6, a6); gives back what it leaves
    /// of them ([`Walked`]).
    pub fn r_006112(&mut self, d0: u32, d1: u32, d2: u32, sprite: Slot, task: Slot) -> Walked {
        let (mut d0, mut d1, mut d2) = (d0, d1, d2);
        let (mut d5, mut a5, mut d6, mut a6) = (sprite.index, sprite.addr, task.index, task.addr);
        let value = self.read8(REACH);
        self.write8(TO_GO, value);
        let start = self.read16(CELL_X);
        loop {
            (d0, d1) = self.r_0061f6(d0, d1);
            self.r_00167a();
            let cell = self.read32(CELL_AT);
            let held = self.read8(cell);
            d0 = low_byte(d0, held);
            match held {
                0 | 4 | 8 => break,
                1 => {
                    self.r_005e0e(d6, a6);
                    break;
                }
                2 => {
                    let shown = self.r_0065b6(d0, d1, d2, d5, d6, a5);
                    let stop = shown.is_some();
                    if let Some(shown) = shown {
                        d0 = shown.d0;
                        if let Some(t) = shown.task {
                            (d2, d5, d6, a5, a6) = (t.d2, t.d5, t.d6, t.a5, t.a6);
                        }
                    }
                    if !stop {
                        self.r_001998();
                        d0 = low_byte(d0, 7);
                        self.r_00625c(d0);
                        if self.read8(MODE) == 2 {
                            let sprite = Slot { index: d5, addr: a5 };
                            let shown = self.r_00d8be(d0, d1, d2, sprite, d6);
                            (d0, d1, d2) = (shown.d0, shown.d1, shown.d2);
                            (d5, a5, d6, a6) = (shown.sprite.index, shown.sprite.addr, shown.task.index, shown.task.addr);
                        }
                    }
                    break;
                }
                5 => {
                    d2 = self.r_0066fe(d0, d2);
                    break;
                }
                _ => {}
            }
            let to_go = self.read8(TO_GO).wrapping_sub(1);
            self.write8(TO_GO, to_go);
            let along = (self.read8(DIRECTION) & 1) | 4;
            if to_go != 0 {
                self.r_00198e();
                d0 = low_byte(d0, along);
                self.r_00625c(d0);
                continue;
            }
            // the last cell
            let cell = self.read32(CELL_AT);
            let held = self.read8(cell);
            d0 = low_byte(d0, held);
            if held == 7 {
                d0 = self.r_006216(d0);
                let cell = self.read32(CELL_AT);
                let next = self.read8(cell);
                d0 = low_byte(d0, next);
                if next >= 7 {
                    self.r_00198e();
                    d0 = low_byte(d0, along);
                    self.r_00625c(d0);
                    break;
                }
            } else {
                self.r_00198e();
            }
            d0 = low_byte(d0, self.read8(DIRECTION));
            self.r_00625c(d0);
            break;
        }
        self.write16(CELL_X, start);
        Walked { d0, d1, d2, sprite: Slot { index: d5, addr: a5 }, task: Slot { index: d6, addr: a6 } }
    }

    /// `func_0061F6`: `CELL_X`, `CELL_Y` a step in direction
    /// `DIRECTION`.  Gives back d0 (the direction, a word) and d1 (the
    /// row's step).
    pub fn r_0061f6(&mut self, d0: u32, d1: u32) -> (u32, u32) {
        let direction = self.read8(DIRECTION) as i8 as i16;
        let d0 = low_word(d0, direction as u16);
        let at = i32::from(direction) as u32;
        let step_x = self.read8(STEP_X.wrapping_add(at));
        let value = self.read8(CELL_X).wrapping_add(step_x);
        self.write8(CELL_X, value);
        let step_y = self.read8(STEP_Y.wrapping_add(at));
        let value = self.read8(CELL_Y).wrapping_add(step_y);
        self.write8(CELL_Y, value);
        (d0, low_byte(d1, step_y))
    }

    /// `func_006216`: `CELL_AT` moved a cell in direction `DIRECTION`
    /// (through `MOVES`).  Gives back d0.
    pub fn r_006216(&mut self, d0: u32) -> u32 {
        let index = self.read8(DIRECTION).wrapping_mul(4) as i8 as i16;
        let d0 = low_word(d0, index as u16);
        let routine = self.read32(MOVES.wrapping_add(i32::from(index) as u32));
        match self.call_cell_move(routine) {
            Some(width) => u32::from(width),
            None => d0,
        }
    }

    /// `CELL_AT` moved by `by`.
    fn move_cell_at(&mut self, by: i32) {
        let at = self.read32(CELL_AT);
        self.write32(CELL_AT, at.wrapping_add(by as u32));
    }

    /// `func_006238`: `CELL_AT` a row up.  Gives back the map's width
    /// (the original's d0).
    pub fn r_006238(&mut self) -> Option<u8> {
        let width = self.read8(WIDTH);
        self.move_cell_at(-i32::from(width));
        Some(width)
    }

    /// `func_006244`: `CELL_AT` a cell right.
    pub fn r_006244(&mut self) -> Option<u8> {
        self.move_cell_at(1);
        None
    }

    /// `func_00624A`: `CELL_AT` a row down.  Gives back the map's width
    /// (the original's d0).
    pub fn r_00624a(&mut self) -> Option<u8> {
        let width = self.read8(WIDTH);
        self.move_cell_at(i32::from(width));
        Some(width)
    }

    /// `func_006256`: `CELL_AT` a cell left.
    pub fn r_006256(&mut self) -> Option<u8> {
        self.move_cell_at(-1);
        None
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x0060CC => {
            let sprite = Slot { index: regs.d5, addr: regs.a5 };
            let task = Slot { index: regs.d6, addr: regs.a6 };
            let spread = game.r_0060cc(regs.d0, regs.d1, regs.d2, sprite, task);
            (regs.d0, regs.d1, regs.d2, regs.d6) = (spread.d0, spread.d1, spread.d2, spread.task_index);
        }
        0x006112 => {
            let sprite = Slot { index: regs.d5, addr: regs.a5 };
            let task = Slot { index: regs.d6, addr: regs.a6 };
            let walked = game.r_006112(regs.d0, regs.d1, regs.d2, sprite, task);
            (regs.d0, regs.d1, regs.d2) = (walked.d0, walked.d1, walked.d2);
            (regs.d5, regs.a5, regs.d6, regs.a6) = (walked.sprite.index, walked.sprite.addr, walked.task.index, walked.task.addr);
        }
        0x0061F6 => (regs.d0, regs.d1) = game.r_0061f6(regs.d0, regs.d1),
        0x006216 => regs.d0 = game.r_006216(regs.d0),
        0x006238 => {
            if let Some(width) = game.r_006238() {
                regs.d0 = u32::from(width);
            }
        }
        0x006244 => {
            if let Some(width) = game.r_006244() {
                regs.d0 = u32::from(width);
            }
        }
        0x00624A => {
            if let Some(width) = game.r_00624a() {
                regs.d0 = u32::from(width);
            }
        }
        0x006256 => {
            if let Some(width) = game.r_006256() {
                regs.d0 = u32::from(width);
            }
        }
        _ => return false,
    }
    true
}
