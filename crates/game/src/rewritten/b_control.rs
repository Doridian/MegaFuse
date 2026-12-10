//! What an object is asked to do this frame (`REQUEST`, from its pad
//! bytes) and how fast it goes (`SPEED_NEG`, `SPEED_POS`): `func_00211C`
//! and the changes it makes by an object's `EFFECT` (0x22DC-0x23B9).
//!
//! No script reaches the `MODE` with bit 0, so the effects (and
//! `func_00211C`'s part for them) are checked by reading only.

use crate::{Game, Regs};

/// The request: bits 0-3 the ways (`b_walk.rs`), bit 4 and bit 5 more;
/// `REQUEST_2` a second byte set with it.
const REQUEST: u32 = 0xFFFF_A932;
const REQUEST_2: u32 = 0xFFFF_A933;
/// Two bytes set with it: `ARG_A934` from the object's byte 0x2E,
/// `ARG_A935` 0x98 (`func_0023AC` and `func_0023B2` change it).
const ARG_A934: u32 = 0xFFFF_A934;
const ARG_A935: u32 = 0xFFFF_A935;
/// The speeds (words), for a way taking away and one adding.
const SPEED_NEG: u32 = 0xFFFF_9EEA;
const SPEED_POS: u32 = 0xFFFF_9EEC;
/// The speeds by the object's byte 0x10 (bits 0-1), words in the ROM
/// (`D_0021A6`, `D_0021AE`).
const SPEEDS_POS: u32 = 0x0021A6;
const SPEEDS_NEG: u32 = 0x0021AE;
/// The changes by `EFFECT` (1 on), longs in the ROM (`D_0022B8`).
const EFFECTS: u32 = 0x0022B8;
/// By way (bits 0-1 of the object's facing): the request's low nibble
/// when it asks for no way (`func_002354`; bytes in the ROM).
const FACING_REQUEST: u32 = 0x009C68;

/// Flags of the game: bit 0 the speeds come from the effects, bit 6
/// every object's request is `ALL_REQUEST`.
const MODE: u32 = 0xFFFF_9540;
const ALL_REQUEST: u32 = 0xFFFF_954F;
/// When this is 0x39, the speeds start at 0x400 (not 0x100).
const STAGE: u32 = 0xFFFF_953F;
/// 8 bytes an object (by index): bytes 2 and 3 its requests.
const PADS: u32 = 0xFFFF_AD0A;
/// Bytes by object index: the effect it has (0 none), and two counts.
const EFFECT: u32 = 0xFFFF_9E92;
const EFFECT_COUNT: u32 = 0xFFFF_9E8D;
const EFFECT_LEFT: u32 = 0xFFFF_9E97;
/// For an index of 5 on, the index whose effects it takes (bytes, from
/// index 5).
const OWNERS: u32 = 0xFFFF_A968;
/// For an index of 5 on, a byte: 1 lets `func_002354` keep a request
/// with bit 4.
const KINDS: u32 = 0xFFFF_A96E;
/// While this isn't 0, the speeds are 0x600 and the request isn't
/// swapped (`func_002316`).
const FAST: u32 = 0xFFFF_A940;
/// Counts the frames `func_00211C` calls `func_0087F6`.
const DRIVEN: u32 = 0xFFFF_A943;
/// The object being run (index and address), and the one asked
/// (`b_walk.rs`).
const CURRENT: u32 = 0xFFFF_A42C;
const CURRENT_ADDR: u32 = 0xFFFF_A42E;
const WALKER: u32 = 0xFFFF_A93F;
/// The running object's sprite record (index and address).
const SLOT_INDEX: u32 = 0xFFFF_8A57;
const SLOT_ADDR: u32 = 0xFFFF_8A5A;

/// An object's fields.
/// Bits 0-1: which speeds (`SPEEDS_POS`, `SPEEDS_NEG`).
const OBJ_SPEED: u32 = 0x10;
const OBJ_FACING: u32 = 0x14;
/// Bit 4: driven by `func_0087F6`, its pad not read.
const OBJ_FLAGS: u32 = 0x2D;
const OBJ_2E: u32 = 0x2E;
/// A byte `func_00211C` clears and counts up after `func_00190A`.
const OBJ_00: u32 = 0x00;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

/// A register's low byte sign-extended into its low word.
fn ext(reg: u32) -> u32 {
    low_word(reg, reg as u8 as i8 as u16)
}

/// `table` + the low word of `index` (signed).
fn at(table: u32, index: u32) -> u32 {
    table.wrapping_add(index as u16 as i16 as u32)
}

/// The registers `func_00211C` changes, as they come in: d0, d1, d4 and
/// a0 by the request and the effect, d5 and a5 the slot's (outside the
/// mode with bit 0), d7 as `func_0087F6` leaves it.
#[derive(Clone, Copy)]
pub struct Request {
    pub d0: u32,
    pub d1: u32,
    pub d4: u32,
    pub d5: u32,
    pub d7: u32,
    pub a0: u32,
    pub a5: u32,
}

impl Request {
    /// Taken from `regs`.
    pub fn of(r: &Regs) -> Request {
        Request { d0: r.d0, d1: r.d1, d4: r.d4, d5: r.d5, d7: r.d7, a0: r.a0, a5: r.a5 }
    }

    /// Put in `regs` as the original leaves them.
    pub fn put(self, r: &mut Regs) {
        (r.d0, r.d1, r.d4, r.d5, r.d7, r.a0, r.a5) = (self.d0, self.d1, self.d4, self.d5, self.d7, self.a0, self.a5);
    }
}

/// What an effect's routine (`call_effect`, `EFFECTS`) takes and gives
/// back: d0, d1 and d4, whose low bytes or words some of them set (the
/// way asked for, the request, the walker's index), the rest riding
/// along.
#[derive(Clone, Copy)]
pub struct Effect {
    pub d0: u32,
    pub d1: u32,
    pub d4: u32,
}

impl Game {
    /// `func_00211C`: `WALKER`'s request and speeds for the frame.
    /// The request from its `PADS` bytes (or `ALL_REQUEST` in that
    /// mode; or none read, `func_0087F6` driving it, when its
    /// `OBJ_FLAGS` has bit 4).  The speeds by its `OBJ_SPEED`, or in
    /// the `MODE` with bit 0, 0x100 (0x400 on stage 0x39) changed by
    /// its `EFFECT`'s routine; an effect with counts left, or kept
    /// (`EFFECT_LEFT`), goes to the object `func_00190A` finds (C set)
    /// if that has none (sound 0x2B).  `FAST` makes them 0x600.  d4 and
    /// a4 are `CURRENT`'s after.  `d2` goes to `func_0087F6`.  Changes
    /// `left` ([`Request`]); gives back a4.
    pub fn r_00211c(&mut self, d2: u32, left: &mut Request) -> u32 {
        let Request { d0, d1, d4, d5, d7, a0, a5 } = *left;
        let (mut d0, mut d1, mut d5, mut d7, mut a0, mut a5) = (d0, d1, d5, d7, a0, a5);
        let index = self.read8(WALKER);
        let (mut d4, a4) = self.r_001cfa(low_byte(d4, index));
        let arg = self.read8(a4 + OBJ_2E);
        self.write8(ARG_A934, arg);
        self.write8(ARG_A935, 0x98);
        if self.read8(a4 + OBJ_FLAGS) & (1 << 4) != 0 {
            let n = self.read8(DRIVEN);
            self.write8(DRIVEN, n.wrapping_add(1));
            (d4, d7) = self.r_0087f6(d0, d1, d2, d4, d7);
        } else if self.read8(MODE) & (1 << 6) != 0 {
            let request = self.read8(ALL_REQUEST);
            d0 = low_byte(d0, request);
            self.write8(REQUEST, request);
            self.write8(REQUEST_2, request);
        } else {
            d4 = ext(d4);
            let by8 = (d4 as u16) << 3;
            d0 = low_word(d0, by8);
            a0 = PADS;
            let request = self.read8(at(PADS + 2, d0));
            self.write8(REQUEST, request);
            let request = self.read8(at(PADS + 3, d0));
            self.write8(REQUEST_2, request);
        }
        if self.read8(MODE) & 1 == 0 {
            let speeds = self.read8(a4 + OBJ_SPEED) & 3;
            d0 = low_word(d0, u16::from(speeds) * 2);
            let pos = self.read16(at(SPEEDS_POS, d0));
            self.write16(SPEED_POS, pos);
            let neg = self.read16(at(SPEEDS_NEG, d0));
            self.write16(SPEED_NEG, neg);
            d5 = low_byte(d5, self.read8(SLOT_INDEX));
            a5 = self.read32(SLOT_ADDR);
        } else {
            let (neg, pos) = if self.read8(STAGE) == 0x39 { (0xFC00, 0x400) } else { (0xFF00, 0x100) };
            self.write16(SPEED_NEG, neg);
            self.write16(SPEED_POS, pos);
            d4 = ext(d4);
            a0 = EFFECT;
            let effect = self.read8(at(EFFECT, d4));
            d0 = low_byte(d0, effect);
            if effect != 0 {
                (d0, d1, d4, a0) = self.effect(d0, d1, d4);
            }
        }
        if self.read8(FAST) != 0 {
            self.write16(SPEED_NEG, 0xFA00);
            self.write16(SPEED_POS, 0x600);
        }
        let d4 = low_byte(d4, self.read8(CURRENT));
        let a4 = self.read32(CURRENT_ADDR);
        *left = Request { d0, d1, d4, d5, d7, a0, a5 };
        a4
    }

    /// `func_00211C`'s effect `d0` (its low byte, 1 on) run (a routine
    /// of `EFFECTS`); then, with counts left, handed on.  Gives back
    /// d0, d1, d4 and a0.
    fn effect(&mut self, d0: u32, d1: u32, d4: u32) -> (u32, u32, u32, u32) {
        let d0 = ext(d0);
        let d0 = low_word(d0, (d0 as u16).wrapping_mul(4));
        let routine = self.read32(at(EFFECTS - 4, d0));
        let Effect { d0, d1, d4 } = self.call_effect(routine, Effect { d0, d1, d4 });
        let mut d0 = d0;
        let index = self.read8(WALKER);
        let (d4, _) = self.r_001cfa(low_byte(d4, index));
        let mut d4 = ext(d4);
        let mut a0 = if self.read8(at(EFFECT_LEFT, d4)) != 0 {
            EFFECT_LEFT
        } else if self.read8(at(EFFECT_COUNT, d4)) >= 2 {
            EFFECT_COUNT
        } else {
            return (d0, d1, d4, EFFECT_COUNT);
        };
        d4 = low_byte(d4, self.read8(CURRENT));
        let current = self.read32(CURRENT_ADDR);
        self.write8(current + OBJ_00, 0);
        let object = self.r_00190a(current);
        d0 = object.unwrap_or_else(|left| left);
        let n = self.read8(current + OBJ_00);
        self.write8(current + OBJ_00, n.wrapping_add(1));
        if object.is_err() {
            return (d0, d1, d4, a0);
        }
        if (d0 as u8) >= 5 {
            d0 = ext(d0);
            d0 = low_byte(d0, self.read8(at(OWNERS - 5, d0)));
        }
        d0 = ext(d0);
        a0 = EFFECT;
        if self.read8(at(EFFECT, d0)) == 0 {
            self.r_0034b6(low_byte(d0, 0x2B));
            let index = self.read8(WALKER);
            (d4, _) = self.r_001cfa(low_byte(d4, index));
            for table in [EFFECT, EFFECT_COUNT, EFFECT_LEFT] {
                let b = self.read8(at(table, d4));
                self.write8(at(table, d0), b);
                a0 = table;
            }
        }
        (d0, d1, d4, a0)
    }

    /// `func_0022DC`: speeds 0x80.
    pub fn r_0022dc(&mut self) {
        self.write16(SPEED_NEG, 0xFF80);
        self.write16(SPEED_POS, 0x80);
    }

    /// `func_0022EA`: speeds 0x400.
    pub fn r_0022ea(&mut self) {
        self.write16(SPEED_NEG, 0xFC00);
        self.write16(SPEED_POS, 0x400);
    }

    /// `func_0022F8`: bit 5 off in both requests.
    pub fn r_0022f8(&mut self) {
        let r = self.read8(REQUEST);
        self.write8(REQUEST, r & !(1 << 5));
        let r = self.read8(REQUEST_2);
        self.write8(REQUEST_2, r & !(1 << 5));
    }

    /// `func_002306`: bit 5 on in `REQUEST`.
    pub fn r_002306(&mut self) {
        let r = self.read8(REQUEST);
        self.write8(REQUEST, r | (1 << 5));
    }

    /// `func_00230E`: `ARG_A934` 1.
    pub fn r_00230e(&mut self) {
        self.write8(ARG_A934, 1);
    }

    /// `func_002316`: the ways asked for swapped (0 with 1, 2 with 3),
    /// unless `FAST` or `WALKER` is driven (`OBJ_FLAGS` bit 4).  Gives
    /// back the registers as it leaves them.
    pub fn r_002316(&mut self, effect: Effect) -> Effect {
        let Effect { d0, d1, d4 } = effect;
        if self.read8(FAST) != 0 {
            return effect;
        }
        let index = self.read8(WALKER);
        let (d4, walker) = self.r_001cfa(low_byte(d4, index));
        if self.read8(walker + OBJ_FLAGS) & (1 << 4) != 0 {
            return Effect { d0, d1, d4 };
        }
        let request = self.read8(REQUEST);
        let d1 = low_byte(d1, request & 5);
        let d1 = low_word(d1, (d1 as u16).wrapping_add(d1 as u16));
        let swapped = (((request & 0xA) >> 1) | d1 as u8) & 0xF;
        let d0 = low_byte(d0, swapped);
        let r = self.read8(REQUEST) & 0xF0;
        self.write8(REQUEST, r | swapped);
        Effect { d0, d1, d4 }
    }

    /// `func_002354`: no way asked for, the object asks for the way it
    /// faces (`FACING_REQUEST`), unless it is one of index 5 on whose
    /// `KINDS` byte is 1 and the request has bit 4.  Gives back d0, d1,
    /// d4 (`Effect`).
    pub fn r_002354(&mut self, effect: Effect) -> Effect {
        let Effect { d0, d1, d4 } = effect;
        let ways = self.read8(REQUEST) & 0xF;
        let d0 = low_byte(d0, ways);
        if ways != 0 {
            return Effect { d0, d1, d4 };
        }
        let index = self.read8(CURRENT);
        let mut d4 = low_byte(d4, index);
        let obj = self.read32(CURRENT_ADDR);
        if index >= 5 {
            d4 = ext(d4);
            if self.read8(at(KINDS - 5, d4)) == 1 && self.read8(REQUEST) & (1 << 4) != 0 {
                return Effect { d0, d1, d4 };
            }
        }
        let facing = self.read8(obj + OBJ_FACING) & 3;
        let d0 = low_word(d0, u16::from(facing));
        let high = self.read8(REQUEST) & 0xF0;
        let request = high | self.read8(FACING_REQUEST + u32::from(facing));
        let d1 = low_byte(d1, request);
        self.write8(REQUEST, request);
        Effect { d0, d1, d4 }
    }

    /// `func_0023AC`: `ARG_A935` 0.
    pub fn r_0023ac(&mut self) {
        self.write8(ARG_A935, 0);
    }

    /// `func_0023B2`: `ARG_A935` 0x40.
    pub fn r_0023b2(&mut self) {
        self.write8(ARG_A935, 0x40);
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x00211C => {
            let mut left = Request::of(regs);
            regs.a4 = game.r_00211c(regs.d2, &mut left);
            left.put(regs);
        }
        0x0022DC => game.r_0022dc(),
        0x0022EA => game.r_0022ea(),
        0x0022F8 => game.r_0022f8(),
        0x002306 => game.r_002306(),
        0x00230E => game.r_00230e(),
        0x002316 => {
            let effect = game.r_002316(Effect { d0: regs.d0, d1: regs.d1, d4: regs.d4 });
            (regs.d0, regs.d1, regs.d4) = (effect.d0, effect.d1, effect.d4);
        }
        0x002354 => {
            let effect = game.r_002354(Effect { d0: regs.d0, d1: regs.d1, d4: regs.d4 });
            (regs.d0, regs.d1, regs.d4) = (effect.d0, effect.d1, effect.d4);
        }
        0x0023AC => game.r_0023ac(),
        0x0023B2 => game.r_0023b2(),
        _ => return false,
    }
    true
}
