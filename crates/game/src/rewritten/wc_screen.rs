//! `func_0120B4`, the routine `func_01208E` leaves the start's task
//! (`func_00053E`) once `func_011FD4` has started: when it runs it
//! goes on to screen 6 or screen 7.  Screen 7 is `loc_01151A`;
//! screen 6 is the tail of `func_01159A` (`.L0115E8`), reached from
//! here only, so its set-up is here (`wc_screen_6`).

use crate::{Game, Regs};

/// Flags: bit 1, the records go by side (`p_choice.rs`).
const FLAGS: u32 = 0xFFFF_9540;
const BY_SIDE: u8 = 1 << 1;
/// The number of records counted (a byte; `p_choice.rs`).
const RECORDS: u32 = 0xFFFF_9541;
/// By side, `func_011FD4` leaves the counts of the records in on side
/// 1 (`IN_SIDE_1`) and on side 0 (`IN_SIDE_0`).
const IN_SIDE_1: u32 = 0xFFFF_AC8A;
const IN_SIDE_0: u32 = 0xFFFF_AC8B;
/// The last record in (its index, `func_011FD4`); by side, the side
/// with records in: 0, or `SIDE_1` (a record's side bit).
const LAST_IN: u32 = 0xFFFF_AD41;
const SIDE_1: u8 = 1 << 6;
/// A byte cleared by side here and by the screens' set-ups.
const CLEARED_80DF: u32 = 0xFFFF_80DF;

/// The screen shown (a byte).
const SCREEN: u32 = 0xFFFF_AD3A;
/// The list `func_0094D8` loads graphics by (a long), and screen 6's
/// lists in the ROM: its own (D_01169E), then by side (D_0116BC), or
/// one by one (D_0116B6) and one by the number of records, 2-5
/// (D_0116C2, a long each from the first, for 2).
const LOAD_LIST: u32 = 0xFFFF_92FA;
const LIST_6: u32 = 0x01169E;
const LIST_6_BY_SIDE: u32 = 0x0116BC;
const LIST_6_ONE_BY_ONE: u32 = 0x0116B6;
const LISTS_BY_RECORDS: u32 = 0x0116C2;
const FIRST_RECORDS: u32 = 2;

/// Screen 6's task: routine func_0118C4, priority 8, its count (byte
/// 0x16) 0.
const TASK_6: u32 = 0x0118C4;
const TASK_PRIORITY: u8 = 8;
const TASK_COUNT: u32 = 0x16;
/// Screen 6's sound command.
const SOUND_6: u8 = 0x19;
/// What `func_0113A2` draws by: the tiles' word, a second tile word,
/// the VRAM address's low byte.
const TILE: u32 = 0xFFFF_80D0;
const TILE_2: u32 = 0xFFFF_80D2;
const AT_LOW: u32 = 0xFFFF_80C9;
/// The list of lines `func_00AB12` goes through (`j_lines.rs`), set to
/// an empty one (D_00ABA4: 0xFF).
const LINES: u32 = 0xFFFF_A40A;
const NO_LINES: u32 = 0x00ABA4;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

impl Game {
    /// `func_0120B4`, a task's routine: nothing while the objects are
    /// stopped (`func_001BB4`); else `func_011FD4`, then screen 6
    /// (`wc_screen_6`) or 7 (`func_01151A`).  One by one: screen 6
    /// when `func_011FD4` counted records in (d0), else 7.  By side:
    /// `CLEARED_80DF` cleared, screen 6 with `LAST_IN` 0 when side 0
    /// has records in, with `LAST_IN` `SIDE_1` when only side 1 has,
    /// else screen 7 (`LAST_IN` `SIDE_1`).  Gives back the registers,
    /// X and C as the screen's set-up leaves them.
    pub fn r_0120b4(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let (c, stopped) = self.r_001bb4();
        r.c = c;
        if stopped {
            return;
        }
        (r.d0, r.d4, r.d6, r.a4, r.a6, r.x, r.c) = self.r_011fd4(r.d0, r.d4, r.d5, r.d6, r.a6);
        let screen_6 = if self.read8(FLAGS) & BY_SIDE != 0 {
            self.write8(CLEARED_80DF, 0);
            self.write8(LAST_IN, 0);
            let side_0 = self.read8(IN_SIDE_0);
            r.d0 = low_byte(r.d0, side_0);
            if side_0 != 0 {
                true
            } else {
                self.write8(LAST_IN, SIDE_1);
                let side_1 = self.read8(IN_SIDE_1);
                r.d0 = low_byte(r.d0, side_1);
                side_1 != 0
            }
        } else {
            r.d0 as u8 != 0
        };
        // the last `move.b`/`tst.b` clears C
        r.c = false;
        if screen_6 {
            self.wc_screen_6(r);
        } else {
            self.wc_family(r, Self::r_01151a);
        }
    }

    /// A routine of a family (`&mut Regs`) on a copy of `r`: what it
    /// gives back (the registers, X, C) copied to `r`, its N, Z, V and
    /// unwound not (this routine's callers get them as they were).
    fn wc_family(&mut self, r: &mut Regs, f: fn(&mut Self, &mut Regs)) {
        let mut copy = Regs { unwound: false, ..*r };
        f(self, &mut copy);
        *r = Regs { n: r.n, z: r.z, v: r.v, unwound: r.unwound, ..copy };
    }

    /// `func_0094D8` on the list `list`, on all the registers.  True
    /// when the game restarted meanwhile.
    fn wc_load(&mut self, r: &mut Regs, list: u32) -> bool {
        self.write32(LOAD_LIST, list);
        (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c) =
            self.r_0094d8(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x);
        self.restarted.is_some()
    }

    /// Screen 6 (`.L0115E8`, the tail of `func_01159A`): cleared
    /// (`func_01052E`), its lists loaded (its own, then the one by
    /// side, or the one-by-one one and the one by the number of
    /// records), the objects' marks (`func_0116E4`, `func_01179C`), a
    /// task `TASK_6`, its sound, a block (`func_0113A2`), the window
    /// (`func_00B4C6`), no lines, then `func_011360`.  Stops after a
    /// load if the game restarted.
    fn wc_screen_6(&mut self, r: &mut Regs) {
        self.write8(CLEARED_80DF, 0);
        (r.d0, r.d1, r.d6, r.a0, r.a6, r.x) =
            self.r_01052e(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x);
        self.write8(SCREEN, 6);
        if self.wc_load(r, LIST_6) {
            return;
        }
        if self.read8(FLAGS) & BY_SIDE != 0 {
            if self.wc_load(r, LIST_6_BY_SIDE) {
                return;
            }
        } else {
            if self.wc_load(r, LIST_6_ONE_BY_ONE) {
                return;
            }
            // the records times 4 (`add.b` twice: X the second's carry),
            // a signed word
            let records = self.read8(RECORDS);
            let twice = records.wrapping_add(records);
            let offset = twice.wrapping_add(twice);
            r.x = offset < twice;
            r.d0 = low_word(r.d0, offset as i8 as u16);
            r.a0 = LISTS_BY_RECORDS;
            let at = LISTS_BY_RECORDS.wrapping_sub(FIRST_RECORDS * 4).wrapping_add(offset as i8 as u32);
            let list = self.read32(at);
            if self.wc_load(r, list) {
                return;
            }
        }
        (r.d0, r.d1, r.d3, r.d4, r.a0) = self.r_0116e4(r.d0, r.d1, r.d3, r.d4, r.a0, r.a6);
        (r.d0, r.d2, r.d4, r.d5, r.d6, r.a0, r.a4, r.a5) =
            self.r_01179c(r.d0, r.d1, r.d2, r.d4, r.d5, r.d6, r.a0, r.a5);
        let made = self.r_0003e8(r.d4, r.d5, r.d6, TASK_PRIORITY, TASK_6);
        r.c = made.is_err();
        (r.d6, r.a6) = made.unwrap_or_else(|left| left);
        self.write8(r.a6.wrapping_add(TASK_COUNT), 0);
        r.d0 = low_byte(r.d0, SOUND_6);
        self.r_0034b6(r.d0);
        self.write16(TILE, 0xA01E);
        self.write16(TILE_2, 0x8011);
        self.write8(AT_LOW, 0x4C);
        (r.d0, r.d1, r.a0, r.a6, r.x) = self.r_0113a2(r.d0, r.d1, r.a0, r.a6);
        self.wc_family(r, Self::r_00b4c6);
        self.write32(LINES, NO_LINES);
        (r.d0, r.d1, r.d2, r.d4, r.d5, r.d6, r.a0, r.a1, r.a4, r.a5, r.a6, r.x, r.c) =
            self.r_011360(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x);
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x0120B4 => game.r_0120b4(regs),
        _ => return false,
    }
    true
}
