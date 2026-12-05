//! Two of an object's steps: a frame of it (its direction, animation,
//! and what follows), and a check through `func_003E90`.

use crate::{Game, Regs};

/// An object's fields (`anim.rs`): the direction it is to take (a
/// negative byte: none), its direction (bits 0-1; bit 7 kept here).
const OBJ_NEXT_DIRECTION: u32 = 0x13;
const OBJ_DIRECTION: u32 = 0x14;
const KEPT_BITS: u8 = 0x80;

/// A byte by the low byte `func_003F1A` leaves in d0 (D_009C70), to
/// `BYTE_AC8B`.
const TABLE_9C70: u32 = 0x009C70;
const BYTE_AC8B: u32 = 0xFFAC8B;

/// The registers `func_004096` changes, as they come in: d0, d1, d2 by
/// the animation and the hit, d4 by `func_00398C`, d5 and a5 the
/// sprite record.
#[derive(Clone, Copy)]
pub struct Hit {
    pub d0: u32,
    pub d1: u32,
    pub d2: u32,
    pub d4: u32,
    pub d5: u32,
    pub a5: u32,
}

impl Hit {
    /// Taken from `regs`.
    pub fn of(r: &Regs) -> Hit {
        Hit { d0: r.d0, d1: r.d1, d2: r.d2, d4: r.d4, d5: r.d5, a5: r.a5 }
    }

    /// Put in `regs` as the original leaves them.
    pub fn put(self, r: &mut Regs) {
        (r.d0, r.d1, r.d2, r.d4, r.d5, r.a5) = (self.d0, self.d1, self.d2, self.d4, self.d5, self.a5);
    }
}

impl Game {
    /// `func_004096`: a frame of the object at a4: `func_00398C`, its
    /// direction from `OBJ_NEXT_DIRECTION` unless that is negative, its
    /// animation by it (`func_00130E`) a frame on (`func_001336`), then
    /// `func_001B32`, `func_001B50` and `func_006E7C`.  Changes `left`
    /// ([`Hit`]); gives back a0 and whether the hit was its last
    /// (`func_006E7C`'s).
    pub fn r_004096(&mut self, a4: u32, left: &mut Hit) -> (u32, bool) {
        let Hit { d0, d1, d2, d4, d5, a5 } = *left;
        let (d0, d1, d4, obj) = self.r_00398c(d0, d1, d4, a4, a5);
        let next = self.read8(obj + OBJ_NEXT_DIRECTION);
        let d0 = (d0 & 0xFFFF_FF00) | u32::from(next);
        if next & 0x80 == 0 {
            let kept = self.read8(obj + OBJ_DIRECTION) & KEPT_BITS;
            self.write8(obj + OBJ_DIRECTION, kept | next);
        }
        self.r_00130e(d0, obj);
        let (_, d1, d2, d5, a0, a5, _, _) = self.r_001336(d0, d1, d2, d5, obj);
        let (d0, d1) = self.r_001b32(d1, obj, a5);
        self.r_001b50(d0, obj, a5);
        let (d0, d1, d2, a0, c) = self.r_006e7c(d1, d2, a0, obj, a5);
        *left = Hit { d0, d1, d2, d4, d5, a5 };
        (a0, c)
    }

    /// `func_0040C0`: `func_003E44`, `func_0015E6`, then `func_003E90`
    /// with `d0`; if that sets C, `func_003AEA`, `func_0015E6` and
    /// `func_003F1A` again, `BYTE_AC8B` from `TABLE_9C70` by the low
    /// byte it leaves in d0, and `func_003B28`.  Gives back d0 (then
    /// its low byte `func_003B28`'s way, `NO_WAY` for none), d1 (as
    /// `func_003E90` or `func_003F1A` leaves it) and whether `CELL` was
    /// near (`func_003E90`'s, the original's C; its N is then
    /// `func_003B28`'s, else `func_003E90`'s).
    pub fn r_0040c0(&mut self, d0: u32, d1: u32, a0: u32, a4: u32, a5: u32) -> (u32, u32, bool) {
        self.r_003e44();
        self.r_0015e6(a4);
        let (d1, near) = self.r_003e90(d0, d1);
        if !near {
            return (d0, d1, false);
        }
        self.r_003aea(a4);
        let d0 = self.r_0015e6(a4);
        let mut regs = Regs { d0, d1, a0, a4, a5, c: true, ..Regs::default() };
        self.r_003f1a(&mut regs);
        let index = regs.d0 as u8 as i8 as i16 as u32;
        let b = self.read8(TABLE_9C70.wrapping_add(index));
        self.write8(BYTE_AC8B, b);
        let d1 = regs.d1;
        let d0 = self.r_003b28(d1, a4, a5);
        (d0, d1, true)
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x004096 => {
            let mut left = Hit::of(regs);
            (regs.a0, regs.c) = game.r_004096(regs.a4, &mut left);
            left.put(regs);
        }
        0x0040C0 => {
            let d0 = regs.d0;
            (regs.d0, regs.d1, regs.c) = game.r_0040c0(regs.d0, regs.d1, regs.a0, regs.a4, regs.a5);
            regs.n = if regs.c {
                regs.d0 as u8 == super::c_chase::NO_WAY
            } else {
                (regs.d1 as u8).wrapping_sub(d0 as u8) & 0x80 != 0
            };
        }
        _ => return false,
    }
    true
}
