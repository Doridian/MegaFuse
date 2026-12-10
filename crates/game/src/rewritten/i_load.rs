//! A list of things to load (`func_0094D8`): pairs of an entry of a
//! table (packed data and a length) and a command that does something
//! with the data, decoded a byte at a time (`decode.rs`): patterns to
//! VRAM, colours, a map to plane A.

use crate::{Game, Regs};

/// The list's address (a long).  Its bytes: 0xFF ends it, 0xFE then
/// an index picks the table (`TABLES`), else an index into the table
/// then the command's index (`COMMANDS`), each command reading what
/// else it takes from the list.
const LIST: u32 = 0xFFFF_92FA;
const END: u8 = 0xFF;
const PICK_TABLE: u8 = 0xFE;
/// The tables (longs in the ROM, `D_009554`).
const TABLES: u32 = 0x009554;
/// The commands (longs in the ROM, `D_00958A`).
const COMMANDS: u32 = 0x00958A;
/// The table in use (a long).  Its entries: 6 bytes, the data's
/// address (a long; bit 31 set: run-packed, else LZ) and its length (a
/// word).
const TABLE: u32 = 0xFFFF_9302;
const ENTRY_SIZE: u32 = 6;
/// The entry picked: the data's address (`decode.rs`'s `SOURCE`), its
/// top byte with the run-packed bit, and its length (a word).
const SOURCE: u32 = 0xFFFF_930A;
const RUNS: u8 = 0x80;
const LENGTH: u32 = 0xFFFF_9308;
/// The length's low byte: bit 7 set, `func_009692` reads two bytes
/// more of the list.
const LENGTH_LOW: u32 = 0xFFFF_9309;
/// The routine that gives the next byte of the data (a long), and the
/// two it is set to: the LZ decoder's and the run decoder's.
const NEXT_BYTE: u32 = 0xFFFF_92FE;
const LZ_BYTE: u32 = 0x000CF4;
const RUN_BYTE: u32 = 0x000D8E;
/// A byte: its bit 0 x 0x1000 is added to `func_0095BA`'s pattern, and
/// to `func_009648`'s first colour.
const BANK: u32 = 0xFFFF_9306;

/// Where the patterns are decoded to, and the copy to VRAM made of
/// them (`i_queue.rs`'s entry: source, VRAM address, length).
const PATTERNS: u32 = 0x00FF_6000;
const COPY_SOURCE: u32 = 0xFFFF_A94E;
const COPY_TARGET: u32 = 0xFFFF_A952;
const COPY_LENGTH: u32 = 0xFFFF_A954;
/// The first pattern's number in a command is this more than its
/// index.
const PATTERN_BIAS: u16 = 0x1000;

/// The colour `func_0093FC` starts at (`i_palette.rs`).
const FIRST: u32 = 0xFFFF_80D0;
const FIRST_LOW: u32 = 0xFFFF_80D1;
/// The map's place (a word, plane A from 0xE000) for `func_0100AE`.
const PLACE: u32 = 0xFFFF_80C8;
const PLANE_A: u16 = 0xE000;
/// A word added to `func_009658`'s place: its bits 6-15 to the row,
/// its low byte to the column (`FOLLOW_LOW`).
const FOLLOW: u32 = 0xFFFF_9ECE;
const FOLLOW_LOW: u32 = 0xFFFF_9ECF;
/// Where `func_009622` and `func_00962A` keep the entry's address.
const KEPT_1: u32 = 0xFFFF_9E6C;
const KEPT_2: u32 = 0xFFFF_9E70;

/// The backdrop's colour while the list is loaded, then the default.
const BACKDROP_BUSY: u16 = 0x000E;
const BACKDROP_DEFAULT: u16 = 0xFFFF;

/// The original's time around the decoder (`decode.rs`'s `LZ_BITS`):
/// `func_00956C`'s word, but for the decoder's two bytes (its caller's
/// `jsr` 20, 150), and `func_0095D0`'s loop for each (`move.w` 8,
/// `dbra` 10).
const LOAD_WORD: u32 = 170;
const PATTERN_WORD: u32 = 18;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

impl Game {
    /// `func_0094D8`: the list at `LIST` loaded: for each entry its
    /// data's decoder started (LZ, or runs for one with `RUNS` set,
    /// that bit cleared) and its command run (`call_list_command`, the
    /// list's address after the entry handed on).  The backdrop is
    /// `BACKDROP_BUSY` meanwhile.  The original keeps the registers
    /// but d5-d7, a5 and a6, which only the decoder's routines could
    /// change and don't; the commands' writes depend on no register's
    /// high word, so it takes none.
    pub fn r_0094d8(&mut self) {
        self.r_000296(BACKDROP_BUSY);
        let mut list = self.read32(LIST);
        loop {
            let op = self.read8(list);
            list += 1;
            if op == END {
                self.r_000296(BACKDROP_DEFAULT);
                return;
            }
            if op == PICK_TABLE {
                let index = self.i_list_index(list);
                list += 1;
                let table = self.read32(TABLES + index);
                self.write32(TABLE, table);
                continue;
            }
            self.r_0096ac(u32::from(op));
            self.write32(NEXT_BYTE, LZ_BYTE);
            self.r_000cba();
            let top = self.read8(SOURCE);
            self.write8(SOURCE, top & !RUNS);
            if top & RUNS != 0 {
                self.r_000d7a();
                self.write32(NEXT_BYTE, RUN_BYTE);
            }
            let index = self.i_list_index(list);
            list += 1;
            let command = self.read32(COMMANDS + index);
            list = self.call_list_command(command, list);
            if self.restarted.is_some() {
                return;
            }
        }
    }

    /// The list's byte at `list` x 4 (a table's offset).
    fn i_list_index(&mut self, list: u32) -> u32 {
        u32::from(self.read8(list)) * 4
    }

    /// `func_00956C`: a word of the data (two bytes, `NEXT_BYTE`'s
    /// routine twice, the first the high byte).  d2 is kept.  On the
    /// registers (the decoder, `decode.rs`, runs on them; their flags
    /// as they were): d0's low word the word.
    pub fn r_00956c(&mut self, regs: &mut Regs) {
        let kept = *regs;
        i_flags_back(regs, &Regs::default());
        self.i_load_word(regs);
        regs.d2 = kept.d2;
        i_flags_back(regs, &kept);
    }

    /// `func_00956C`'s word, the decoder's registers made here (what
    /// it writes depends on none of them).
    pub(super) fn i_word(&mut self) -> u16 {
        let mut regs = Regs::default();
        self.r_00956c(&mut regs);
        regs.d0 as u16
    }

    /// `func_00956C` on `r` (d2 changed: the caller keeps it).
    fn i_load_word(&mut self, r: &mut Regs) {
        self.spend(LOAD_WORD);
        r.a0 = self.read32(NEXT_BYTE);
        let routine = r.a0;
        r.unwound = false;
        self.call_family_16(routine, r);
        if r.unwound || self.restarted.is_some() {
            return;
        }
        // asl.w #8 of d2 with the byte in its low byte
        let high = (r.d2 as u16 & 0xFF00) | u16::from(r.d0 as u8);
        r.d2 = low_word(r.d2, high << 8);
        r.a0 = self.read32(NEXT_BYTE);
        let routine = r.a0;
        self.call_family_16(routine, r);
        if r.unwound || self.restarted.is_some() {
            return;
        }
        r.d2 = low_byte(r.d2, r.d0 as u8);
        r.d0 = low_word(r.d0, r.d2 as u16);
    }

    /// `func_0095BA`, a command: patterns (the list's next word, plus
    /// `BANK`'s bit 0 x 0x1000, is the first one's number) loaded
    /// (`func_0095D0`).  Gives back the list past the word.
    pub fn r_0095ba(&mut self, list: u32) -> u32 {
        let first = self.read16(list);
        let bank = (u16::from(self.read8(BANK)) << 12) & 0x1000;
        self.r_0095d0(first.wrapping_add(bank));
        list + 2
    }

    /// `func_0095CE` (and `loc_009632`, `func_0096AA`), a command:
    /// patterns (the list's next word the first one's number) loaded
    /// (`func_0095D0`).  Gives back the list past the word.
    pub fn r_0095ce(&mut self, list: u32) -> u32 {
        let first = self.read16(list);
        self.r_0095d0(first);
        list + 2
    }

    /// `func_0095D0`: `LENGTH` words of the data (`func_00956C`) to
    /// `PATTERNS`, then copied to VRAM from pattern `first` less
    /// `PATTERN_BIAS` (`COPY_SOURCE`, `COPY_TARGET`, `COPY_LENGTH` for
    /// `func_00B9D0`).
    pub fn r_0095d0(&mut self, first: u16) {
        let target = first.wrapping_sub(PATTERN_BIAS).wrapping_mul(2);
        self.write16(COPY_TARGET, target);
        self.write32(COPY_SOURCE, PATTERNS);
        let length = self.read16(LENGTH);
        self.write16(COPY_LENGTH, length);
        // the count (dbra: 0 is 0x10000)
        let mut left = length.wrapping_sub(1);
        let mut at = PATTERNS;
        loop {
            let word = self.i_word();
            if self.restarted.is_some() {
                break;
            }
            self.write16(at, word);
            self.spend(PATTERN_WORD);
            at += 2;
            left = left.wrapping_sub(1);
            if left == 0xFFFF {
                self.r_00b9d0();
                break;
            }
        }
    }

    /// `func_00960A`, a command: colours (`func_0093FC`, `LENGTH` of
    /// them) from the list's next byte on (`FIRST_LOW`); the byte after
    /// is skipped.  Gives back the list past them.
    pub fn r_00960a(&mut self, list: u32) -> u32 {
        let first = self.read8(list);
        self.write8(FIRST_LOW, first);
        self.write8(FIRST, 0);
        let length = self.read16(LENGTH);
        self.r_0093fc(u32::from(length));
        list + 2
    }

    /// `func_009620` (and `func_009634`), a command: nothing (no
    /// script's list has it).
    pub fn r_009620(&mut self, list: u32) -> u32 {
        list
    }

    pub fn r_009634(&mut self) {}

    /// `func_009622`, a command: the entry's address kept in `KEPT_1`.
    pub fn r_009622(&mut self, list: u32) -> u32 {
        let source = self.read32(SOURCE);
        self.write32(KEPT_1, source);
        list
    }

    /// `func_00962A`, a command: the entry's address kept in `KEPT_2`.
    pub fn r_00962a(&mut self, list: u32) -> u32 {
        let source = self.read32(SOURCE);
        self.write32(KEPT_2, source);
        list
    }

    /// `loc_009632`, a command: `func_0095CE`.
    pub fn r_009632(&mut self, list: u32) -> u32 {
        self.r_0095ce(list)
    }

    /// `func_0096AA`, a command: `func_0095CE` (no script's list has
    /// it).
    pub fn r_0096aa(&mut self, list: u32) -> u32 {
        self.r_0095ce(list)
    }

    /// `func_009636`, a command: a map to plane A (`func_009674`) at
    /// the list's next word (after `func_009692`).
    pub fn r_009636(&mut self, list: u32) -> u32 {
        let (_, list) = self.r_009692(0, list);
        let place = self.read16(list);
        self.r_009674(place);
        list + 2
    }

    /// `func_009640`, a command: a map to plane A at the list's next
    /// word moved by `FOLLOW` (`func_009658`, after `func_009692`).  No
    /// script's list has it.
    pub fn r_009640(&mut self, list: u32) -> u32 {
        let (_, list) = self.r_009692(0, list);
        self.r_009658(list)
    }

    /// `func_009648`, a command: as `func_009640`, its first colour
    /// moved on by `BANK`'s bit 0.
    pub fn r_009648(&mut self, list: u32) -> u32 {
        let (_, list) = self.r_009692(0, list);
        let bank = self.read8(BANK) & 1;
        let first = self.read8(FIRST_LOW);
        self.write8(FIRST_LOW, first.wrapping_add(bank));
        self.r_009658(list)
    }

    /// `func_009658`: the list's next word (a place: row x 0x40 +
    /// column) moved by `FOLLOW` (the column within the row's 0x40),
    /// then `func_009674`.  Gives back the list past the word.
    pub fn r_009658(&mut self, list: u32) -> u32 {
        let place = self.read16(list);
        let column = (place as u8).wrapping_add(self.read8(FOLLOW_LOW));
        let column = u16::from(column) & 0x3F;
        let row = self.read16(FOLLOW) & 0xFFC0;
        self.r_009674((place & 0xFFC0).wrapping_add(row) | column);
        list + 2
    }

    /// `func_009674`: a map (`LENGTH` cells of the data) to plane A at
    /// `place` (`PLACE`, `func_0100AE`).
    pub fn r_009674(&mut self, place: u16) {
        let place = place.wrapping_mul(2).wrapping_add(PLANE_A);
        self.write16(PLACE, place);
        let length = self.read16(LENGTH);
        self.r_0100ae(length);
    }

    /// `func_009692`: when `LENGTH_LOW` has bit 7 set, the list's next
    /// byte less 1, with bit 7 set, to `FIRST_LOW`, and the byte after
    /// into d0.  Gives back d0 and a4.
    pub fn r_009692(&mut self, d0: u32, a4: u32) -> (u32, u32) {
        if self.read8(LENGTH_LOW) & 0x80 == 0 {
            return (d0, a4);
        }
        let first = self.read8(a4).wrapping_sub(1) | 0x80;
        self.write8(FIRST_LOW, first);
        (low_byte(d0, self.read8(a4 + 1)), a4 + 2)
    }

    /// `func_0096AC`: entry `d0` (its low byte) of the table in use
    /// (`func_0096B0`).
    pub fn r_0096ac(&mut self, d0: u32) {
        let table = self.read32(TABLE);
        self.r_0096b0(d0, table);
    }

    /// `func_0096B0`: entry `d0` (its low byte) of the table at `a0`
    /// picked: `SOURCE` and `LENGTH`.
    pub fn r_0096b0(&mut self, d0: u32, a0: u32) {
        let entry = a0.wrapping_add((d0 & 0xFF) * ENTRY_SIZE);
        let source = self.read32(entry);
        self.write32(SOURCE, source);
        let length = self.read16(entry + 4);
        self.write16(LENGTH, length);
    }
}

/// The flags of `kept` (and whether it unwound) back in `r`: the
/// loading routines hand the registers through the decoder and the
/// commands, but not their flags.
pub(super) fn i_flags_back(r: &mut Regs, kept: &Regs) {
    (r.x, r.n, r.z, r.v, r.c, r.unwound) = (kept.x, kept.n, kept.z, kept.v, kept.c, kept.unwound);
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x0094D8 => game.r_0094d8(),
        0x00956C => game.r_00956c(regs),
        0x0095BA => regs.a4 = game.r_0095ba(regs.a4),
        0x0095CE => regs.a4 = game.r_0095ce(regs.a4),
        0x0095D0 => game.r_0095d0(regs.d0 as u16),
        0x00960A => regs.a4 = game.r_00960a(regs.a4),
        0x009620 => regs.a4 = game.r_009620(regs.a4),
        0x009622 => regs.a4 = game.r_009622(regs.a4),
        0x00962A => regs.a4 = game.r_00962a(regs.a4),
        0x009632 => regs.a4 = game.r_009632(regs.a4),
        0x009634 => game.r_009634(),
        0x009636 => regs.a4 = game.r_009636(regs.a4),
        0x009640 => regs.a4 = game.r_009640(regs.a4),
        0x009648 => regs.a4 = game.r_009648(regs.a4),
        0x009658 => regs.a4 = game.r_009658(regs.a4),
        0x009674 => game.r_009674(regs.d0 as u16),
        0x009692 => (regs.d0, regs.a4) = game.r_009692(regs.d0, regs.a4),
        0x0096AA => regs.a4 = game.r_0096aa(regs.a4),
        0x0096AC => game.r_0096ac(regs.d0),
        0x0096B0 => game.r_0096b0(regs.d0, regs.a0),
        _ => return false,
    }
    true
}
