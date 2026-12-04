//! The frame: the main loop waits for the vertical blank.

use crate::Game;

/// Set by the main loop before it waits; the vertical interrupt's
/// handler (`func_007C5A`) clears it.
const WAITING: u32 = 0xFF805A;

impl Game {
    /// `func_007DFA`: waits for the vertical interrupt, the main loop's
    /// one wait.  The 68000 does nothing meanwhile: the hardware runs to
    /// the interrupt and its handler runs.
    pub fn r_007dfa(&mut self) {
        self.write8(WAITING, 1);
        while self.read8(WAITING) != 0 {
            self.idle();
        }
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, _regs: &mut crate::Regs) -> bool {
    match entry {
        0x007DFA => game.r_007dfa(),
        _ => return false,
    }
    true
}
