//! A pad port read nibble by nibble (0x8022-0x81C3): TR set or cleared
//! by turns, TL waited for to follow it (with a budget of tries), the
//! nibble read; and the records the nibbles make (`func_008114`).  C
//! set means a wait ran out.  No script calls these (none plugs in
//! what they read): reviewed by reading.

use crate::{Game, Regs};

/// The data port's TR (bit 5, written) and TL (bit 4, read).
const TR: u8 = 1 << 5;
const TL: u8 = 1 << 4;

/// The branches a record's routine is picked from by its kind
/// (`call_pad_record`).
const RECORDS: u32 = 0x008126;

/// The pad port's read as a record's routine (`call_pad_record`) takes
/// it and gives it back: d0 (its low byte the last read), d1 (the
/// buttons' byte), d6 (TR's turn, bit 0), d7 (the wait's tries left),
/// the data port and where the record goes.
#[derive(Clone, Copy)]
pub struct PadRead {
    pub d0: u32,
    pub d1: u32,
    pub d6: u32,
    pub d7: u32,
    pub port: u32,
    pub to: u32,
}

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

impl Game {
    /// TR to `tr` on the data port `port`, then TL waited for to be
    /// `tl`: each try that finds it not costs one of `tries` (d7's low
    /// word), until they run out (it goes to 0xFFFF).  Else the port
    /// read again.  Gives back d0 (its low byte the last read), d7 and
    /// whether they ran out (the original's C).
    fn handshake(&mut self, d0: u32, tries: u32, port: u32, tr: u8, tl: u8) -> (u32, u32, bool) {
        self.write8(port, tr);
        let mut d0 = d0;
        let mut left = tries as u16;
        loop {
            let read = self.read8(port);
            d0 = low_byte(d0, read);
            if read & TL == tl {
                break;
            }
            left = left.wrapping_sub(1);
            if left == 0xFFFF {
                return (d0, low_word(tries, left), true);
            }
            self.pass(28);
        }
        let read = self.read8(port);
        (low_byte(d0, read), low_word(tries, left), false)
    }

    /// `func_00819A`: TR set, TL waited for to rise (`handshake`).
    pub fn r_00819a(&mut self, d0: u32, d7: u32, port: u32) -> (u32, u32, bool) {
        self.handshake(d0, d7, port, TR, TL)
    }

    /// `func_0081AE`: TR cleared, TL waited for to fall (`handshake`).
    pub fn r_0081ae(&mut self, d0: u32, d7: u32, port: u32) -> (u32, u32, bool) {
        self.handshake(d0, d7, port, 0, 0)
    }

    /// `func_0081C2`: where a wait that ran out returns (with C set,
    /// timed out, which the adapter puts back).
    pub fn r_0081c2(&mut self) {}

    /// `func_008194`: the next nibble: d6's bit 0 flipped, TR set if it
    /// was clear (`func_00819A`), else cleared (`func_0081AE`).  Gives
    /// back d0 (the read), d6, d7 and whether the wait ran out.
    pub fn r_008194(&mut self, d0: u32, d6: u32, d7: u32, port: u32) -> (u32, u32, u32, bool) {
        let d6 = d6 ^ 1;
        let (d0, d7, timed_out) = if d6 & 1 == 0 { self.r_0081ae(d0, d7, port) } else { self.r_00819a(d0, d7, port) };
        (d0, d6, d7, timed_out)
    }

    /// `func_008176`: two nibbles (`func_008194`), the first low, as a
    /// byte inverted (the pad's buttons are set when let go) into d1's
    /// low byte.  Gives back d0, d1, d6, d7 and whether a wait ran out.
    pub fn r_008176(&mut self, d0: u32, d1: u32, d6: u32, d7: u32, port: u32) -> (u32, u32, u32, u32, bool) {
        let (d0, d6, d7, timed_out) = self.r_008194(d0, d6, d7, port);
        if timed_out {
            return (d0, d1, d6, d7, true);
        }
        let d0 = low_word(d0, d0 as u16 & 0xF);
        let d1 = low_word(d1, d0 as u16);
        let (d0, d6, d7, timed_out) = self.r_008194(d0, d6, d7, port);
        if timed_out {
            return (d0, d1, d6, d7, true);
        }
        let d0 = low_word(d0, (d0 as u16) << 4);
        let d1 = low_byte(d1, !(d1 as u8 | d0 as u8));
        (d0, d1, d6, d7, false)
    }

    /// `func_008022`: two nibbles (`func_008194`) onto d2: the first
    /// into its low byte, d2's low word shifted up 4, the second into
    /// its low byte.  Gives back d0, d2, d6, d7 and whether a wait ran
    /// out.
    pub fn r_008022(&mut self, d0: u32, d2: u32, d6: u32, d7: u32, port: u32) -> (u32, u32, u32, u32, bool) {
        let (d0, d6, d7, timed_out) = self.r_008194(d0, d6, d7, port);
        if timed_out {
            return (d0, d2, d6, d7, true);
        }
        let d0 = low_byte(d0, d0 as u8 & 0xF);
        let d2 = low_byte(d2, d2 as u8 | d0 as u8);
        let (d0, d6, d7, timed_out) = self.r_008194(d0, d6, d7, port);
        if timed_out {
            return (d0, d2, d6, d7, true);
        }
        let d2 = low_word(d2, (d2 as u16) << 4);
        let d0 = low_word(d0, d0 as u16 & 0xF);
        let d2 = low_byte(d2, d2 as u8 | d0 as u8);
        (d0, d2, d6, d7, false)
    }

    /// `func_008114`: by the next byte at `kinds` (a2), a record at
    /// `to` (a1) read from the pad port: 0 a byte (`func_008126`), 1 a
    /// byte and a nibble (`func_00812A`), 2 `func_007FF4`'s; others
    /// skip the record (10 bytes).  Gives back d0 (the kind, or what
    /// the record's routine leaves), d1, d6, d7, a1, a2 and whether a
    /// wait ran out (the original's C).
    pub fn r_008114(&mut self, d1: u32, d6: u32, d7: u32, port: u32, to: u32, kinds: u32) -> (u32, u32, u32, u32, u32, u32, bool) {
        let kind = self.read8(kinds);
        let kinds = kinds.wrapping_add(1);
        let d0 = u32::from(kind);
        if kind > 2 {
            return (d0, d1, d6, d7, to.wrapping_add(10), kinds, false);
        }
        // the jump into the table of branches at 0x8126, by the kind
        let read = PadRead { d0: d0 * 4, d1, d6, d7, port, to };
        let (read, timed_out) = self.call_pad_record(RECORDS + read.d0, read);
        (read.d0, read.d1, read.d6, read.d7, read.to, kinds, timed_out)
    }

    /// `func_008126`, a record of kind 0: a byte (`func_008176`); the
    /// word 0, then the byte through `func_007F4A`; 6 bytes skipped.
    /// Gives back the read as it is left (`to` past the record) and
    /// whether a wait ran out.
    pub fn r_008126(&mut self, read: PadRead) -> (PadRead, bool) {
        let PadRead { d0, d1, d6, d7, port, to } = read;
        let (d0, d1, d6, d7, timed_out) = self.r_008176(d0, d1, d6, d7, port);
        if timed_out {
            return (PadRead { d0, d1, d6, d7, port, to }, true);
        }
        self.write16(to, 0);
        let d0 = low_byte(d0, d1 as u8);
        let (d1, to) = self.r_007f4a(d0, d1, to.wrapping_add(2));
        (PadRead { d0, d1, d6, d7, port, to: to.wrapping_add(6) }, false)
    }

    /// `func_00812E`, a record of kind 2: `func_007FF4`'s.
    pub fn r_00812e(&mut self, read: PadRead) -> (PadRead, bool) {
        let PadRead { d0, d1, d6, d7, port, to } = read;
        let (d0, d1, d6, d7, to, timed_out) = self.r_007ff4(d0, d1, d6, d7, port, to);
        (PadRead { d0, d1, d6, d7, port, to }, timed_out)
    }

    /// `func_00812A`, a record of kind 1: a byte (`func_008176`, its C
    /// not looked at) and a nibble, inverted; the word 1, then the byte
    /// and the nibble through `func_007F4A`; 4 bytes skipped.  Gives
    /// back the read as it is left and whether the nibble's wait ran
    /// out.
    pub fn r_00812a(&mut self, read: PadRead) -> (PadRead, bool) {
        let PadRead { d0, d1, d6, d7, port, to } = read;
        let (d0, d1, d6, d7, _) = self.r_008176(d0, d1, d6, d7, port);
        let (d0, d6, d7, timed_out) = self.r_008194(d0, d6, d7, port);
        if timed_out {
            return (PadRead { d0, d1, d6, d7, port, to }, true);
        }
        let nibble = !(d0 as u8) & 0xF;
        let d0 = low_word(d0, u16::from(nibble));
        self.write16(to, 1);
        let d0 = low_byte(d0, d1 as u8);
        let (d1, to) = self.r_007f4a(d0, d1, to.wrapping_add(2));
        let d0 = low_byte(d0, nibble);
        let (d1, to) = self.r_007f4a(d0, d1, to);
        (PadRead { d0, d1, d6, d7, port, to: to.wrapping_add(4) }, false)
    }
}

/// A pad record's routine's adapter: the read from the original's
/// registers, what it leaves back in them (C: a wait ran out).
fn pad_record(regs: &mut Regs, routine: fn(&mut Game, PadRead) -> (PadRead, bool), game: &mut Game) {
    let read = PadRead { d0: regs.d0, d1: regs.d1, d6: regs.d6, d7: regs.d7, port: regs.a0, to: regs.a1 };
    let (read, timed_out) = routine(game, read);
    (regs.d0, regs.d1, regs.d6, regs.d7, regs.a1, regs.c) = (read.d0, read.d1, read.d6, read.d7, read.to, timed_out);
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x008022 => {
            (regs.d0, regs.d2, regs.d6, regs.d7, regs.c) =
                game.r_008022(regs.d0, regs.d2, regs.d6, regs.d7, regs.a0)
        }
        0x008114 => {
            (regs.d0, regs.d1, regs.d6, regs.d7, regs.a1, regs.a2, regs.c) =
                game.r_008114(regs.d1, regs.d6, regs.d7, regs.a0, regs.a1, regs.a2)
        }
        0x008126 => pad_record(regs, Game::r_008126, game),
        0x00812A => pad_record(regs, Game::r_00812a, game),
        0x00812E => pad_record(regs, Game::r_00812e, game),
        0x008176 => {
            (regs.d0, regs.d1, regs.d6, regs.d7, regs.c) =
                game.r_008176(regs.d0, regs.d1, regs.d6, regs.d7, regs.a0)
        }
        0x008194 => {
            (regs.d0, regs.d6, regs.d7, regs.c) = game.r_008194(regs.d0, regs.d6, regs.d7, regs.a0)
        }
        0x00819A => (regs.d0, regs.d7, regs.c) = game.r_00819a(regs.d0, regs.d7, regs.a0),
        0x0081AE => (regs.d0, regs.d7, regs.c) = game.r_0081ae(regs.d0, regs.d7, regs.a0),
        0x0081C2 => {
            game.r_0081c2();
            regs.c = true;
        }
        _ => return false,
    }
    true
}
