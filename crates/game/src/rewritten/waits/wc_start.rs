//! The reset's start of the Z80 (`func_003486`, from `func_007AAE`).

use crate::Game;

/// The pause's turns (a `dbra` from 0x8000) and what one takes: a
/// `movem.l` of the 16 registers to the stack (136 cycles), back (140),
/// the `dbra` (10).
const PAUSE_TURNS: u32 = 0x8001;
const TURN_CYCLES: u32 = 136 + 140 + 10;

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
    /// pause: it is spent turn by turn.  Gives back d2-d5 and a2-a5 as
    /// they came and a1 past the program's copy.
    pub fn r_003486(&mut self, d0: u32, _d1: u32, d2: u32, d3: u32, d4: u32, d5: u32, _d6: u32, _d7: u32, a2: u32, a3: u32, a4: u32, a5: u32, _a6: u32) -> (u32, u32, u32, u32, u32, u32, u32, u32, u32) {
        // the jsr
        self.pass(20);
        let (_, a1) = self.r_00b7f4(d0);
        // the move.w of the count
        self.pass(8);
        for _ in 0..PAUSE_TURNS {
            self.pass(TURN_CYCLES);
        }
        // the last dbra's extra
        self.pass(4);
        (d2, d3, d4, d5, a1, a2, a3, a4, a5)
    }
}
