//! Random picks from `func_001BE2`'s numbers, and a task that sets two
//! bytes at random each frame for a while.

use crate::{Game, Regs};

/// What `func_004050` and `func_004070` make of a random number's low
/// three bits (D_004068, D_004080): a number from 0 to 3, the middle
/// ones likelier or the ends.
const PICKS_4068: u32 = 0x004068;
const PICKS_4080: u32 = 0x004080;
/// One of `func_001BE2`'s bytes of state; `loc_004088` adds 1 to it.
const RANDOM_STATE: u32 = 0xFFA400;

/// The task `func_0043A8` starts and the frames it is to run (task
/// byte 0x16).
const TASK_PRIORITY: u8 = 0x31;
const TASK_ROUTINE: u32 = 0x0043DA;
const TASK_FRAMES: u32 = 0x16;
/// The sound `func_0043A8` starts with (`func_0034B6`).
const SOUND: u32 = 0x64;
/// Bytes the task clears but for bit 5, each frame (the 3rd and 4th of
/// the 8-byte record at `RECORDS`).
const RECORDS: u32 = 0xFFFF_AD0A;
/// The two bytes the task sets: 6-9 and 0-3 at random, 8 and 0 in the
/// end.
const BYTE_9EBD: u32 = 0xFF9EBD;
const BYTE_9EBF: u32 = 0xFF9EBF;

impl Game {
    /// A random number's low three bits through the table `picks`, to
    /// d0's low byte (d0's low word: the bits, sign-extended).
    /// A random number (`func_001BC0`'s, from d1) picks from the 8
    /// bytes at `picks` into the low word of d0 (its high word the
    /// random number's).  Gives back d0 and d1.
    fn d_pick(&mut self, d1: u32, picks: u32) -> (u32, u32) {
        let (d0, d1) = self.r_001be2(d1);
        let bits = d0 & 7;
        let pick = self.read8(picks + bits);
        ((d0 & 0xFFFF_0000) | u32::from(pick), d1)
    }

    /// `func_004050` (one of `call_kind_way`'s routines): a random
    /// number from 0 to 3 to d0's low byte by `PICKS_4068` (1 and 3
    /// likelier); d1 is kept.  Gives back d0 and d1.
    pub fn r_004050(&mut self, _d0: u32, d1: u32, _obj: u32) -> (u32, u32) {
        (self.d_pick(d1, PICKS_4068).0, d1)
    }

    /// `func_004070` (one of `call_kind_way`'s routines): a random
    /// number from 0 to 3 to d0's low byte by `PICKS_4080` (0 and 2
    /// likelier).  Gives back d0 and d1.
    /// No script calls it: reviewed by reading.
    pub fn r_004070(&mut self, _d0: u32, d1: u32, _obj: u32) -> (u32, u32) {
        self.d_pick(d1, PICKS_4080)
    }

    /// `loc_004088` (one of `call_kind_way`'s routines): a random
    /// number's low two bits to d0's low byte, and `RANDOM_STATE` 1 on.
    /// Gives back d0 and d1.
    pub fn r_004088(&mut self, _d0: u32, d1: u32, _obj: u32) -> (u32, u32) {
        let (d0, d1) = self.r_001be2(d1);
        let state = self.read8(RANDOM_STATE).wrapping_add(1);
        self.write8(RANDOM_STATE, state);
        let bits = d0 as u8 & 3;
        ((d0 & 0xFFFF_FF00) | u32::from(bits), d1)
    }

    /// `func_0043A8`: the task `TASK_ROUTINE` (`func_0003E8`) to run
    /// `d0` frames (its low byte), and the sound `SOUND`, unless no task
    /// could be had.  Gives back d0 (its low byte `SOUND` then).
    pub fn r_0043a8(&mut self, d0: u32, d6: u32) -> u32 {
        let Ok((_, task)) = self.r_0003e8(d6, TASK_PRIORITY, TASK_ROUTINE) else {
            return d0;
        };
        self.write8(task + TASK_FRAMES, d0 as u8);
        let d0 = (d0 & 0xFFFF_FF00) | SOUND;
        self.r_0034b6(d0);
        d0
    }

    /// `func_0043DA`, `func_0043A8`'s task (one of a family): each frame
    /// the two bytes after `RECORDS`' first two cleared but for bit 5,
    /// and, while its frames last (none set: for ever), `BYTE_9EBD` 6-9
    /// and `BYTE_9EBF` 0-3 at random; on the last one 8 and 0 and the
    /// task ends (`func_000560`).
    pub fn r_0043da(&mut self, regs: &mut Regs) {
        regs.a0 = RECORDS;
        for at in [2, 3] {
            let b = self.read8(RECORDS + at);
            self.write8(RECORDS + at, b & 0x20);
        }
        let task = regs.a6;
        let frames = self.read8(task + TASK_FRAMES);
        regs.d0 = (regs.d0 & 0xFFFF_FF00) | u32::from(frames);
        if frames != 0 {
            let left = frames - 1;
            self.write8(task + TASK_FRAMES, left);
            regs.x = false;
            if left == 0 {
                self.write8(BYTE_9EBD, 8);
                self.write8(BYTE_9EBF, 0);
                regs.d6 = self.r_000560(regs.d6);
                return;
            }
        }
        let (d0, d1) = self.r_001be2(regs.d1);
        let (b, _) = (d0 as u8 & 3).overflowing_add(6);
        self.write8(BYTE_9EBD, b);
        let (d0, d1) = self.r_001be2(d1);
        let b = d0 as u8 & 3;
        self.write8(BYTE_9EBF, b);
        regs.d0 = (d0 & 0xFFFF_FF00) | u32::from(b);
        regs.d1 = d1;
        regs.c = false;
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x004050 => (regs.d0, regs.d1) = game.r_004050(regs.d0, regs.d1, regs.a4),
        0x004070 => (regs.d0, regs.d1) = game.r_004070(regs.d0, regs.d1, regs.a4),
        0x004088 => (regs.d0, regs.d1) = game.r_004088(regs.d0, regs.d1, regs.a4),
        0x0043A8 => regs.d0 = game.r_0043a8(regs.d0, regs.d6),
        0x0043DA => game.r_0043da(regs),
        _ => return false,
    }
    true
}
