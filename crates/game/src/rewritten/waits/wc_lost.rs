//! `func_003242`, the task `func_00320A` makes (priority 0x20): what
//! follows when it runs, by a count it takes 1 from.

use crate::{Game, Regs};

/// A count (a byte) `func_003242` takes 1 from each time it runs;
/// when it goes below 0 the routine runs `func_01B816`, the screen when
/// the lives run out.  (The scripts start it at 3.)
const LIVES: u32 = 0xFFFF_9543;
/// Flags of the game; bit 7 clear sends `func_003242` to `loc_0098FC`.
const FLAGS: u32 = 0xFFFF_9540;
const FLAG_7: u8 = 1 << 7;
/// A number (a byte): 5 sends `func_003242` to `func_0127C2`, the rest
/// to `func_018860`.
const NUMBER: u32 = 0xFFFF_953A;
const NUMBER_5: u8 = 5;

impl Game {
    /// `func_003242`, a task's routine: `LIVES` taken 1 from; below 0,
    /// `func_01B816`; else with bit 7 of `FLAGS` clear `loc_0098FC`;
    /// else `func_0127C2` when `NUMBER` is 5, `func_018860` when not.
    /// Gives back what the routine run leaves (X and C its own).
    pub fn r_003242(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let count = self.read8(LIVES);
        let left = count.wrapping_sub(1);
        self.write8(LIVES, left);
        if (left as i8) < 0 {
            // subq's X: the borrow, out of 0
            let x = count == 0;
            (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c) =
                self.r_01b816(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, x);
            return;
        }
        if self.read8(FLAGS) & FLAG_7 == 0 {
            // The console time the original spends to get here: subq.b
            // (16 cycles), bpl.w taken (10), btst.b (16), bne.w not
            // taken (12), bra.w (10).  loc_0098FC restarts the stage over
            // many frames and its random numbers take in the time, so
            // without these 64 cycles they come out otherwise.
            self.spend(64);
            (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c) =
                self.r_0098fc(r.d2, r.d3, r.d4, r.d5, r.d7, r.a1, r.a2, r.a3, r.a4, r.a5);
        } else if self.read8(NUMBER) == NUMBER_5 {
            (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c) =
                self.r_0127c2(r.d2, r.d3, r.d4, r.d5, r.d7, r.a1, r.a2, r.a3, r.a4, r.a5);
        } else {
            (r.d0, r.d1, r.d6, r.a0, r.a6, r.x, r.c) =
                self.r_018860(r.d2, r.d3, r.d4, r.d5, r.d7, r.a1, r.a2, r.a3, r.a4, r.a5);
        }
    }
}
