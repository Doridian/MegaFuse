//! Look-ups of a pointer by an index in a table of longs.

use crate::Game;

/// `func_001CFA`'s table (D_001D1E).
const TABLE_1D1E: u32 = 0x001D1E;
/// `func_0005F8`'s table (D_00062E).
const TABLE_062E: u32 = 0x00062E;

/// The condition codes a look-up leaves: those of the index's low word
/// (the `move.w` that saves and restores it), V and C clear, X clear
/// (index x 4 doesn't carry out of the word).
fn index_flags(index: u32) -> (bool, bool, bool, bool, bool) {
    let w = index as u16;
    (false, w & 0x8000 != 0, w == 0, false, false)
}

impl Game {
    /// The long at `table` + 4 x the low byte of `index`.
    fn long_by_index(&mut self, table: u32, index: u32) -> u32 {
        self.read32(table + 4 * (index & 0xFF))
    }

    /// `func_001CFA`: a4 = D_001D1E[d4 & 0xFF]; d4 is kept.
    /// The callers read X after it.
    pub fn r_001cfa(&mut self, d4: u32) -> (u32, u32, bool) {
        let a4 = self.long_by_index(TABLE_1D1E, d4);
        let (x, ..) = index_flags(d4);
        (d4, a4, x)
    }

    /// `func_0005F8`: a6 = D_00062E[d6 & 0xFF]; d6 is kept.
    /// The callers read X after it.
    pub fn r_0005f8(&mut self, d6: u32) -> (u32, u32, bool) {
        let a6 = self.long_by_index(TABLE_062E, d6);
        let (x, ..) = index_flags(d6);
        (d6, a6, x)
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x0005F8 => (regs.d6, regs.a6, regs.x) = game.r_0005f8(regs.d6),
        0x001CFA => (regs.d4, regs.a4, regs.x) = game.r_001cfa(regs.d4),
        _ => return false,
    }
    true
}
