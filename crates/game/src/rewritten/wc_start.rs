//! The reset's start of the Z80 (`func_003486`, from `func_007AAE`).

use crate::Game;

/// The pause's turns (a `dbra` from 0x8000).  One takes a `movem.l`
/// of the 16 registers to the stack (136 cycles), back (140), the `dbra`
/// (10).
const PAUSE_TURNS: u32 = 0x8001;

impl Game {
    /// `func_003486`, called by the reset (`func_007AAE`, at power on
    /// and at a soft reset) between the checksum and the clearing of
    /// work RAM: the Z80's program loaded and the Z80 started
    /// (`func_00B7F4`), then a pause: `PAUSE_TURNS` turns of a
    /// `movem.l` of every register to the stack and back, which leaves
    /// them all as they were, about 73 frames.  At power on the
    /// interrupts are masked meanwhile; at a soft reset they aren't
    /// (the reset sets the status register only on the power-on path),
    /// so the vertical blank's handler runs some 74 times in the
    /// pause: it passes turn by turn, an instruction at a time
    /// ([`Game::tick`]).  Gives back d2-d5 and a2-a5 as they came and
    /// a1 past the program's copy.
    #[allow(clippy::too_many_arguments)]
    pub fn r_003486(&mut self, d0: u32, _d1: u32, d2: u32, d3: u32, d4: u32, d5: u32, _d6: u32, _d7: u32, a2: u32, a3: u32, a4: u32, a5: u32, _a6: u32) -> (u32, u32, u32, u32, u32, u32, u32, u32, u32) {
        // the jsr
        self.tick(20);
        let (_, a1) = self.r_00b7f4(d0);
        // the move.w of the count
        self.tick(8);
        for turn in (0..PAUSE_TURNS).rev() {
            // movem.l to the stack (8, the registers 128), back (12, 128)
            self.tick_long(8, 128);
            self.tick_long(12, 128);
            // the dbra, 4 more for the last
            self.tick(if turn == 0 { 14 } else { 10 });
        }
        // the rts
        self.tick(16);
        (d2, d3, d4, d5, a1, a2, a3, a4, a5)
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x003486 => {
            (
                regs.d2, regs.d3, regs.d4, regs.d5, regs.a1, regs.a2, regs.a3, regs.a4, regs.a5,
            ) = game.r_003486(
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a2,
                regs.a3, regs.a4, regs.a5, regs.a6,
            )
        }
        _ => return false,
    }
    true
}
