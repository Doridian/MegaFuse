//! `func_0082FA`: a screen set up from nothing (the VDP cleared and
//! set, patterns and a map from the ROM), shown after a frame.

use super::wa_vint::Dma;
use crate::Game;

/// What `func_0082FA` leaves in the registers that its caller's yield
/// hands on (tools/recomp sees them read there).
#[derive(Clone, Copy)]
pub struct SetUpLeft {
    pub d0: u32,
    pub d1: u32,
    pub d2: u32,
    pub d3: u32,
    pub d4: u32,
    pub d6: u32,
    pub d7: u32,
    pub a1: u32,
    pub a2: u32,
    pub a4: u32,
}

/// The VDP's control and data ports.
const CONTROL: u32 = 0xC00004;
const DATA: u32 = 0xC00000;
/// The VDP's registers as the game keeps them, from register 0 (a
/// control port word each, register r at 2r on).
const REGS: u32 = 0xFFFF_F004;
/// The list of control port words written (`SETTINGS_COUNT`): those
/// below register 0x18 kept at `REGS` too.
const SETTINGS: u32 = 0x00_840C;
const SETTINGS_COUNT: u32 = 9;

/// The patterns: 0x310 words from the ROM at 0xD8000 to VRAM 0x20, by
/// DMA.
const PATTERNS: Dma = Dma {
    length_source: [0x9403_9310, 0x96C0_9500],
    source_high: 0x9706,
    command: [0x4020, 0x80],
    again: 0x4020_0000,
    from: 0x0D_8000,
};
/// The map: 4 rows of 12 words from the ROM (`func_008604`) to the
/// VRAM write command `MAP_AT`.
const MAP: u32 = 0x0D_8620;
const MAP_AT: u32 = 0x661C_0003;
const MAP_ROWS: u32 = 3;
const MAP_COLUMNS: u32 = 0xB;
/// The version register: bit 7 set on a console sold abroad, where two
/// more words (`ABROAD`) go to the VRAM write command `ABROAD_AT`.
const VERSION: u32 = 0xA10001;
const ABROAD_AT: u32 = 0x6630_0003;
const ABROAD: u32 = 0x0030_0031;

/// Set for what comes after: where `func_008286` takes its colours
/// from and its delay (`CYCLE_DELAY`, a byte), and the frames
/// `func_008238` counts down (`LEFT`, a word).
const CYCLE_AT: u32 = 0xFFFF_805E;
const LEFT: u32 = 0xFFFF_805C;
const CYCLE_DELAY: u32 = 0xFFFF_8060;
/// The palette as kept (its first colour cleared after the frame; a
/// long address).
const PALETTE: u32 = 0x00FF_5800;
/// The colours then put in the palette (`func_00856A`).
const COLOURS: u32 = 0x00_82B6;

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

impl Game {
    /// `func_0082FA`: interrupts masked; the picture off
    /// (`func_00855A`), VRAM, CRAM's colour 0 and VSRAM cleared
    /// (`func_00846C`); the registers of `SETTINGS` set, VRAM's tables
    /// cleared (`func_008490`); the patterns (`PATTERNS`, `wa_dma`),
    /// the map (`MAP`, `func_008604`) and abroad two more words;
    /// `CYCLE_AT`, `LEFT` and `CYCLE_DELAY` set; interrupts let in, a
    /// frame waited for (`func_007DFA`), the `PALETTE`'s colour 0 cleared and the
    /// colours of `COLOURS` (`func_00856A`).  `d4` is the register it
    /// starts from (its low word becomes the DMA's last setting).
    pub fn r_0082fa(&mut self, d4: u32) -> SetUpLeft {
        let ipl = self.ipl();
        self.set_ipl(ipl | 7);
        self.r_00855a();
        let (mut d1, d2, _, _) = self.r_00846c();
        let mut d2 = d2;
        for k in 0..SETTINGS_COUNT {
            let word = self.read16(SETTINGS + 2 * k);
            d1 = low_word(d1, word);
            let reg = word >> 7;
            d2 = low_word(d2, reg);
            if reg < 0x130 {
                let reg = reg & 0xFE;
                d2 = low_word(d2, reg);
                self.write16(REGS.wrapping_add(reg as i16 as i32 as u32), word);
            }
            self.write16(CONTROL, word);
        }
        let (_, d1, d2) = self.r_008490(d1);
        let on = self.wa_dma(&PATTERNS);
        let d4 = low_word(d4, on);
        let (d2, d3, _, d6, _, _) = self.r_008604(d2, MAP_AT, MAP_ROWS, MAP_COLUMNS, MAP);
        if (self.read8(VERSION) as i8) < 0 {
            self.write32(CONTROL, ABROAD_AT);
            self.write32(DATA, ABROAD);
        }
        self.write16(CYCLE_AT, 0x28);
        self.write16(LEFT, 0x12C);
        self.write8(CYCLE_DELAY, 0xA);
        self.set_ipl(0);
        self.r_007dfa();
        self.write16(PALETTE, 0);
        let (d0, a1) = self.r_00856a(COLOURS);
        let a2 = SETTINGS + 2 * SETTINGS_COUNT;
        SetUpLeft { d0, d1, d2, d3, d4, d6, d7: MAP_COLUMNS, a1, a2, a4: CONTROL }
    }

}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x0082FA => {
            let left = game.r_0082fa(regs.d4);
            (regs.d0, regs.d1, regs.d2, regs.d3, regs.d4) = (left.d0, left.d1, left.d2, left.d3, left.d4);
            (regs.d6, regs.d7, regs.a1, regs.a2, regs.a4) = (left.d6, left.d7, left.a1, left.a2, left.a4);
        }
        _ => return false,
    }
    true
}
