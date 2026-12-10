//! The pads, read in the vertical interrupt (`func_007E1E`): each port's
//! ID found from its lines (`func_007EE8`, `func_007F04`) and a reader
//! picked by it from the table at `loc_007EC8` (`func_007E92`); of
//! these, the one that reads four pads through port 1 nibble by nibble
//! (`.L007ED4`), and one record read that way (`func_007FF4`, with its
//! caller of its own `func_007FC2`).  The readers of a pad and the
//! nibbles' handshake are rewritten elsewhere (`g_pads.rs`,
//! `h_pad.rs`); these run only in the interrupt, so they are held to
//! the original by tools/port_check.py.

use crate::{Game, Regs};

/// The Z80's bus request (bit 8 written: the 68000 wants the bus; bit
/// 0 read: set until the Z80 has let it go).
const BUSREQ: u32 = 0xA11100;
const BUS_WANTED: u16 = 0x100;
const BUS_HELD: u8 = 1 << 0;

/// What the readers fill: a byte for each port (port 1, port 2: what
/// the port's reader gives back in d0's low byte), then 4 bytes for
/// each port (a reader of four pads keeps their kinds there), then
/// `RECORD_COUNT` records of `RECORD_SIZE` bytes, a port's first at
/// `RECORDS` + its offset (0 or 4) times `RECORD_SIZE`.  Each record's
/// word is set to 0xFFFF (nothing) before the ports are read.
const PADS: u32 = 0xFFFF_8000;
const KINDS: u32 = 2;
const RECORDS: u32 = 0xA;
const RECORD_SIZE: u32 = 0xA;
const RECORD_COUNT: u32 = 8;
/// The first record's word (`PADS` + `RECORDS`): negative, the second
/// port isn't read (nor more than one pad of the four of port 1).
const FIRST_RECORD: u32 = 0xFFFF_800A;
/// Negative: the pads are read by `func_00912A` (the four of an
/// adaptor), not port by port.
const ADAPTOR: u32 = 0xFFFF_80C2;

/// Port 1's data byte (port 2's 2 bytes on); its control byte is 6
/// bytes on.
const PORT_1: u32 = 0xA10003;
const TO_CONTROL: u32 = 6;
/// Data written to find a port's ID: TH, TR and TL high, then TR and
/// TL only.
const ID_HIGH: u8 = 0x70;
const ID_LOW: u8 = 0x30;
/// The table of readers, a 4-byte entry for each two IDs.
const READERS: u32 = 0x007EC8;

/// TR and TH: the data written around the nibble reads, the control
/// that makes them outputs, and TL (bit 4) read.
const TR: u8 = 0x20;
const TR_TH: u8 = 0x60;
const TL: u8 = 1 << 4;
/// The handshake's tries (d7's low word).
const TRIES: u16 = 0xFF;

/// The word a record of `func_007FF4`'s starts with.
const FOUND_2: u16 = 2;
/// The bits of its first byte (the buttons kept, `func_007F4A`) that
/// `func_007FF4` takes for its two bytes' signs (set: less 0x100) and
/// for clearing them.
const SIGN_1: u8 = 1 << 0;
const SIGN_2: u8 = 1 << 1;
const CLEAR_1: u8 = 1 << 2;
const CLEAR_2: u8 = 1 << 3;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

fn sext(w: u16) -> u32 {
    w as i16 as i32 as u32
}

/// What a port's reader (`call_port_reader`, `READERS`) is given: d0
/// (its low word the reader's offset), d1 (`func_007EE8`'s reads), d7,
/// the port (a0), its first record (a1) and its kinds (a2).
#[derive(Clone, Copy)]
pub struct PortRead {
    pub d0: u32,
    pub d1: u32,
    pub d7: u32,
    pub port: u32,
    pub record: u32,
    pub kinds: u32,
}

impl PortRead {
    /// From the original's registers.
    pub fn of(r: &Regs) -> PortRead {
        PortRead { d0: r.d0, d1: r.d1, d7: r.d7, port: r.a0, record: r.a1, kinds: r.a2 }
    }
}

impl Game {
    /// `func_007E1E`, in the vertical interrupt: with the Z80's bus
    /// taken (given back as it was), the port bytes, the kinds and the
    /// records' words set to 0xFFFF; then the pads read: by
    /// `func_00912A` when `ADAPTOR` is negative, else port 1
    /// (`func_007E92`, its d0 kept at `PADS`) and, unless that left
    /// `FIRST_RECORD` negative, port 2 (at `PADS` + 1).  Gives back d0
    /// (the last reader's).
    pub fn r_007e1e(&mut self, d1: u32, d7: u32) -> u32 {
        let bus = self.read16(BUSREQ) ^ BUS_WANTED;
        self.write16(BUSREQ, BUS_WANTED);
        self.write16(PADS, 0xFFFF);
        self.write32(PADS + KINDS, 0xFFFF_FFFF);
        self.write32(PADS + KINDS + 4, 0xFFFF_FFFF);
        for k in 0..RECORD_COUNT {
            self.write16(PADS + RECORDS + k * RECORD_SIZE, 0xFFFF);
        }
        while self.read8(BUSREQ) & BUS_HELD != 0 {
            self.pass(30);
        }
        let d0 = if (self.read8(ADAPTOR) as i8) < 0 {
            self.r_00912a(d1)
        } else {
            let mut d0 = self.r_007e92(0, d7, PADS);
            self.write8(PADS, d0 as u8);
            if (self.read16(FIRST_RECORD) as i16) >= 0 {
                d0 = self.r_007e92(4, d7, PADS);
                self.write8(PADS + 1, d0 as u8);
            }
            d0
        };
        self.write16(BUSREQ, bus);
        d0
    }

    /// `func_007E92`: the port at `offset` (d0: 0 port 1, 4 port 2)
    /// read: its ID (`func_007EE8`) picks the reader (`READERS`, by
    /// the ID's bits 1-3), given the port (a0), its first record (a1)
    /// and its kinds (a2), d1 as `func_007EE8` leaves it and d7.
    /// Gives back d0: the ID in its low word, unless the reader
    /// returned from this routine's caller too (then the reader's).
    pub fn r_007e92(&mut self, offset: u32, d7: u32, pads: u32) -> u32 {
        let offset = offset as u16;
        let kinds = pads.wrapping_add(KINDS).wrapping_add(sext(offset));
        let d1 = u32::from(offset) * RECORD_SIZE;
        let record = pads.wrapping_add(RECORDS).wrapping_add(sext(d1 as u16));
        let port = PORT_1.wrapping_add(sext((offset >> 1) & 0xFFFE));
        let (d0, d1) = self.r_007ee8(d1, port);
        let id = d0 as u16;
        let read = PortRead { d0: low_word(d0, (id & 0xE) * 2), d1, d7, port, record, kinds };
        let d0 = self.call_port_reader(READERS.wrapping_add(sext(read.d0 as u16)), read);
        low_word(d0, id)
    }

    /// `func_007EE8`: the ID of the port at `port` (a0): its lines
    /// read with TH high (`func_007F04`, d1 then swapped) and with TH
    /// low (the second read's in d1's low byte).  Gives back d0 (0-15:
    /// for each read, whether bits 2-3 and bits 0-1 aren't 0) and d1.
    pub fn r_007ee8(&mut self, d1: u32, port: u32) -> (u32, u32) {
        self.write8(port, ID_HIGH);
        let (d0, d1) = self.r_007f04(0, d1, port);
        let d1 = d1.rotate_left(16);
        self.write8(port, ID_LOW);
        let d0 = low_word(d0, (d0 as u16).wrapping_add(d0 as u16));
        self.r_007f04(d0, d1, port)
    }

    /// `func_007F04`: the port at `port` read into d1's low byte; two
    /// bits onto d0's low word: shifted up, plus 1 if the read's bits
    /// 2-3 aren't 0; shifted up again, plus 1 if its bits 0-1 aren't.
    /// Gives back d0 and d1.
    pub fn r_007f04(&mut self, d0: u32, d1: u32, port: u32) -> (u32, u32) {
        let read = self.read8(port);
        let mut id = d0 as u16;
        if read & 0xC != 0 {
            id = id.wrapping_add(1);
        }
        id = id.wrapping_add(id);
        if read & 0x3 != 0 {
            id = id.wrapping_add(1);
        }
        (low_word(d0, id), low_byte(d1, read))
    }

    /// `.L007ED4` (`.L008090`), the reader for ID 6-7: four pads
    /// through the port (a0), nibble by nibble (TR handshakes,
    /// `func_0081AE`, `func_00819A`, `func_008194`; any that runs out
    /// ends it): if TL is high, two nibbles skipped, four kept at the
    /// kinds (a2, then masked to their low nibbles); then the records
    /// from a1 by those kinds (`func_008114`): one, and the other three
    /// unless that left `FIRST_RECORD` negative.  The port is left with
    /// TR and TH high.  Gives back d0.
    pub fn r_007ed4(&mut self, read: PortRead) -> u32 {
        let port = read.port;
        let mut d0 = read.d0;
        let mut d7 = read.d7;
        self.write8(port, TR);
        self.write8(port + TO_CONTROL, TR_TH);
        d7 = low_word(d7, TRIES);
        'read: {
            if self.read8(port) & TL == 0 {
                break 'read;
            }
            let mut timed_out;
            (d0, d7, timed_out) = self.r_0081ae(d0, d7, port);
            if timed_out {
                break 'read;
            }
            d0 = low_byte(d0, d0 as u8 & 0xF);
            (d0, d7, timed_out) = self.r_00819a(d0, d7, port);
            if timed_out {
                break 'read;
            }
            d0 = low_byte(d0, d0 as u8 & 0xF);
            let kinds = read.kinds;
            (d0, d7, timed_out) = self.r_0081ae(d0, d7, port);
            if timed_out {
                break 'read;
            }
            self.write8(kinds, d0 as u8);
            (d0, d7, timed_out) = self.r_00819a(d0, d7, port);
            if timed_out {
                break 'read;
            }
            self.write8(kinds + 1, d0 as u8);
            (d0, d7, timed_out) = self.r_0081ae(d0, d7, port);
            if timed_out {
                break 'read;
            }
            self.write8(kinds + 2, d0 as u8);
            let mut d6;
            (d0, d6, d7, timed_out) = self.r_008194(d0, 0, d7, port);
            if timed_out {
                break 'read;
            }
            self.write8(kinds + 3, d0 as u8);
            let both = self.read32(kinds) & 0x0F0F_0F0F;
            self.write32(kinds, both);
            let (mut d1, mut record, mut next) = (read.d1, read.record, kinds);
            (d0, d1, d6, d7, record, next, timed_out) = self.r_008114(d1, d6, d7, port, record, next);
            if timed_out || (self.read16(FIRST_RECORD) as i16) < 0 {
                break 'read;
            }
            for _ in 0..3 {
                (d0, d1, d6, d7, record, next, timed_out) = self.r_008114(d1, d6, d7, port, record, next);
                if timed_out {
                    break 'read;
                }
            }
        }
        self.write8(port, TR_TH);
        d0
    }

    /// `func_007FC2`: the port (a0) set up as `.L007ED4` does; if TL
    /// is high, after a TR handshake (`func_0081AE`) and a nibble
    /// (`func_008194`), a record at a1 (`func_007FF4`).  The port is
    /// left with TR and TH high.  (Nothing calls it: reviewed by
    /// reading.)
    pub fn r_007fc2(&mut self, d0: u32, d1: u32, d7: u32, port: u32, record: u32) {
        self.write8(port, TR);
        self.write8(port + TO_CONTROL, TR_TH);
        if self.read8(port) & TL != 0 {
            let d7 = low_word(d7, TRIES);
            let (d0, d7, timed_out) = self.r_0081ae(d0, d7, port);
            if !timed_out {
                let (d0, d6, d7, timed_out) = self.r_008194(d0, 0, d7, port);
                if !timed_out {
                    self.r_007ff4(d0, d1, d6, d7, port, record);
                }
            }
        }
        self.write8(port, TR_TH);
    }

    /// `func_007FF4`: a record of kind 2 at `record` (a1) from 8
    /// nibbles of the port (`func_008194`, `func_008022`; any that runs
    /// out ends it, timed out): `FOUND_2`; the first two nibbles (low
    /// first) as a byte of buttons (`func_007F4A`); the next four as a
    /// word (first nibble highest); then its high byte and its low
    /// byte as words: less 0x100 if the buttons' `SIGN_1` / `SIGN_2`,
    /// their low byte cleared if `CLEAR_1` / `CLEAR_2`, and the second
    /// negated.  Gives back d0 (the first of those words), d1, d6, d7,
    /// a1 (past the record) and whether a wait ran out (the original's
    /// C).
    pub fn r_007ff4(&mut self, d0: u32, d1: u32, d6: u32, d7: u32, port: u32, record: u32) -> (u32, u32, u32, u32, u32, bool) {
        let (d0, d6, d7, timed_out) = self.r_008194(d0, d6, d7, port);
        if timed_out {
            return (d0, d1, d6, d7, record, true);
        }
        let d0 = low_word(d0, d0 as u16 & 0xF);
        let d2 = u32::from(d0 as u8);
        let (d0, d6, d7, timed_out) = self.r_008194(d0, d6, d7, port);
        if timed_out {
            return (d0, d1, d6, d7, record, true);
        }
        let d0 = low_byte(d0, (d0 as u8) << 4);
        let d2 = low_byte(d2, d2 as u8 | d0 as u8).rotate_left(16);
        let (d0, d2, d6, d7, timed_out) = self.r_008022(d0, d2, d6, d7, port);
        if timed_out {
            return (d0, d1, d6, d7, record, true);
        }
        let d2 = low_word(d2, (d2 as u16) << 4);
        let (d0, d2, d6, d7, timed_out) = self.r_008022(d0, d2, d6, d7, port);
        if timed_out {
            return (d0, d1, d6, d7, record, true);
        }
        self.write16(record, FOUND_2);
        let word = d2 as u16;
        let buttons = (d2 >> 16) as u8;
        let (d1, at) = self.r_007f4a(low_byte(d0, buttons), d1, record + 2);
        self.write16(at, word);
        let at = at + 2;
        let flags = self.read8(at - 4);
        let mut first = u16::from(self.read8(at - 2));
        let mut second = word & 0xFF;
        if flags & SIGN_1 != 0 {
            first = first.wrapping_sub(0x100);
        }
        if flags & CLEAR_1 != 0 {
            first &= 0xFF00;
        }
        if flags & SIGN_2 != 0 {
            second = second.wrapping_sub(0x100);
        }
        if flags & CLEAR_2 != 0 {
            second &= 0xFF00;
        }
        second = second.wrapping_neg();
        self.write16(at, first);
        self.write16(at + 2, second);
        (u32::from(first), d1, d6, d7, at + 4, false)
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x007E1E => regs.d0 = game.r_007e1e(regs.d1, regs.d7),
        0x007E92 => regs.d0 = game.r_007e92(regs.d0, regs.d7, regs.a1),
        0x007ED4 => regs.d0 = game.r_007ed4(PortRead::of(regs)),
        0x007EE8 => (regs.d0, regs.d1) = game.r_007ee8(regs.d1, regs.a0),
        0x007F04 => (regs.d0, regs.d1) = game.r_007f04(regs.d0, regs.d1, regs.a0),
        0x007FC2 => game.r_007fc2(regs.d0, regs.d1, regs.d7, regs.a0, regs.a1),
        0x007FF4 => {
            (regs.d0, regs.d1, regs.d6, regs.d7, regs.a1, regs.c) =
                game.r_007ff4(regs.d0, regs.d1, regs.d6, regs.d7, regs.a0, regs.a1)
        }
        _ => return false,
    }
    true
}
