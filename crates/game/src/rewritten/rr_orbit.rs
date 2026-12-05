//! Tasks that circle around a point and are let go, 0x1305E-0x1338A.
//! `func_012F4C` (before this range) makes the task `func_013068`,
//! which turns the circle (`ORBIT_ANGLE`, `func_012AB4`/`func_012AEE`)
//! and widens it (`ORBIT_RADIUS`), and four tasks of `func_012FCC` on
//! it.  When `ORBIT_STATE` goes negative they are let go: each becomes
//! one of the put tasks (`func_0130AE`, `PLACED`) and is thrown
//! (`func_01305E`, `func_01319E`); on landing it rolls
//! (`func_01323E`) from cell to cell, leaving tasks of `func_01337A`
//! behind (`func_0132E8`), until a cell stops it.  The object's
//! routines `loc_0130DA`, `func_013116`, `func_013124` and
//! `func_013134` are the thrower's side: the count `ORBIT_STATE`
//! goes up when its animation comes to its 8th step.
//!
//! The routines keep every register the original leaves, which their
//! callers (the families' generated code) may read.

use super::g_objects::Slot;
use crate::{Game, Regs};

/// An object's fields: its routine (a long), byte 0x12, its
/// animation's timer and step, its rate (a word, `a_motion.rs`).
const OBJ_ROUTINE: u32 = 0x02;
const OBJ_12: u32 = 0x12;
const OBJ_TIMER: u32 = 0x24;
const OBJ_STEP: u32 = 0x25;
const OBJ_RATE: u32 = 0x28;
/// A sprite record's index (byte 3), frame and flags (`sprite.rs`).
const SPRITE_3: u32 = 0x03;
const SPRITE_FRAME: u32 = 0x04;
const SPRITE_FLAGS: u32 = 0x05;
/// A task's fields: its sprite record's index, a count, its direction
/// (bits 0-1, `func_001620`), byte 0x18 (0x30, 0x10; `func_012FCC`
/// ors the quarter of its angle into it), 0x19, its rate (a word) and
/// offset (the high byte, `a_motion.rs`).
const TASK_SPRITE: u32 = 0x03;
const TASK_COUNT: u32 = 0x16;
const TASK_DIRECTION: u32 = 0x17;
const TASK_18: u32 = 0x18;
const TASK_19: u32 = 0x19;
const TASK_RATE: u32 = 0x1A;
const TASK_OFFSET: u32 = 0x20;

/// The circle's state: 0 while it widens, then counted up by the
/// thrower (`loc_0130DA`), 0xFF when they are let go (bit 7: the
/// tasks of `func_012FCC` see it), then compared with each piece's
/// number (`rr_ring.rs`).
const ORBIT_STATE: u32 = 0xFFAD56;
/// The circle's angle (a word, its high byte the angle; turned by
/// `func_012AEE`) and its radius (up to `ORBIT_RADIUS_MAX`).
const ORBIT_ANGLE: u32 = 0xFF965C;
const ORBIT_RADIUS: u32 = 0xFF9664;
const ORBIT_RADIUS_MAX: u8 = 0x40;
/// The turn's speed asked of `func_012AB4` (a signed byte).
const TURN_ASKED: u32 = 0xFFAC8B;
/// Bit 7 set when the thrower lets them go.
const FLAGS_A5C2: u32 = 0xFFA5C2;
/// The running object (index, address) and the sprite record of the
/// routine being run (index, address; `a_objects.rs`).
const RUNNING: u32 = 0xFFA42C;
const RUNNING_ADDR: u32 = 0xFFA42E;
const SLOT_INDEX: u32 = 0xFF8A57;
const SLOT_ADDR: u32 = 0xFF8A5A;
/// The running task's index and the task made last (`task.rs`).
const CURRENT_TASK: u32 = 0xFF80EE;
const NEW_TASK: u32 = 0xFF80EF;
/// The frame count (`func_0132E8` acts on every 4th frame).
const FRAME: u32 = 0xFF80D8;
/// The speed `func_001620` makes a velocity of (a word).
const SPEED: u32 = 0xFF9F00;
/// The cell's address in the cell map (`func_00167A`).
const CELL_AT: u32 = 0xFF9ED6;
/// The direction handed to `func_01313C`'s task.
const DIRECTION: u32 = 0xFFAABD;
/// Set to 8 when a rolling task stops (`func_0060CC` reads it).
const BYTE_AABE: u32 = 0xFFAABE;
/// A word set to 0x400 when a rolling task hits an object.
const WORD_ACEE: u32 = 0xFFACEE;
/// A task's offset kept across `func_001222` (`func_0132E8`).
const KEPT_OFFSET: u32 = 0xFFAC8D;
/// The entry's kind in `PLACED` (`func_0059F6`).
const PLACED_KIND: u32 = 2;

/// The routines of the tasks.
const ROUTINE_013116: u32 = 0x013116;
const ROUTINE_013124: u32 = 0x013124;
const ROUTINE_01319E: u32 = 0x01319E;
const ROUTINE_01323E: u32 = 0x01323E;
const ROUTINE_01337A: u32 = 0x01337A;
const ROUTINE_PUT: u32 = 0x005D46;

/// The cell bytes a rolling task stops on (5 and 6 have an object
/// looked for first).
const CELL_STOPS: u8 = 7;
const CELL_HITS: u8 = 5;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

/// What `func_0132E8` leaves: d0, the running task and its sprite
/// record (d5, d6, a5, a6), and, when a task was left, the routine's
/// sprite record (d4's low byte and a4).
pub struct Trail {
    pub d0: u32,
    pub sprite_index: u32,
    pub task_index: u32,
    pub sprite: u32,
    pub task: u32,
    pub left: Option<(u8, u32)>,
}

impl Game {
    /// `func_01305E`, a thrown task's routine: `func_0132E8`, then it
    /// goes on as a thrown task (`loc_005C32`).
    pub fn r_01305e(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        self.rr_0132e8(r);
        self.r_005c32(r);
    }

    /// `func_013068`, a task's routine: while `ORBIT_STATE` is 0 the
    /// circle turns at the speed `TURN_ASKED` (0x7F, `func_012AB4`) and
    /// widens a pixel a frame to `ORBIT_RADIUS_MAX`; after, it turns
    /// (`func_012AEE`) until the angle comes back under 4, when
    /// `ORBIT_STATE` becomes 0xFF (they are let go), the angle 0, and
    /// the task ends.
    pub fn r_013068(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let state = self.read8(ORBIT_STATE);
        r.d0 = low_byte(r.d0, state);
        if state != 0 {
            r.d0 = self.r_012aee(r.d0);
            let angle = self.read8(ORBIT_ANGLE);
            r.d0 = low_byte(r.d0, angle);
            r.c = angle < 4;
            if !r.c {
                return;
            }
            self.write8(ORBIT_ANGLE, 0);
            self.write8(ORBIT_STATE, 0xFF);
            r.d6 = self.r_000560(r.d6);
            return;
        }
        self.write8(TURN_ASKED, 0x7F);
        r.d0 = self.r_012ab4(r.d0);
        let radius = self.read8(ORBIT_RADIUS);
        r.d0 = low_byte(r.d0, radius);
        if radius != ORBIT_RADIUS_MAX {
            let wider = radius.wrapping_add(1);
            self.write8(ORBIT_RADIUS, wider);
        }
    }

    /// `func_0130AE`: the running task (a6, index d6) put in `PLACED`
    /// as an entry of kind 2 (`func_0059F6`), its byte 0x19 2, count
    /// 0x40 and direction 8.  Gives back d0 (the entry's offset) and a0
    /// (`PLACED`).
    pub fn r_0130ae(&mut self, d6: u32, a6: u32) -> (u32, u32) {
        let (d0, a0) = self.r_0059f6(PLACED_KIND, d6 & 0xFFFF_0000);
        let entry = a0.wrapping_add(d0 as u16 as i16 as u32);
        self.write8(entry, d6 as u8);
        self.write32(entry.wrapping_add(2), a6);
        self.write8(a6 + TASK_19, 2);
        self.write8(a6 + TASK_COUNT, 0x40);
        self.write8(a6 + TASK_DIRECTION, 8);
        (d0, a0)
    }

    /// `loc_0130DA`, an object's routine: its animation run
    /// (`func_001336`); when it comes to the 8th step `ORBIT_STATE`
    /// goes up, its routine becomes `func_013116` (byte 0x12 cleared,
    /// rate 0xFC00), bit 7 of `FLAGS_A5C2` is set and `func_004FD0`
    /// runs; otherwise `.L012DA0`.
    pub fn r_0130da(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        (r.d0, r.d1, r.d2, r.d5, r.a0, r.a5, _, _) = self.r_001336(r.d0, r.d1, r.d2, r.d5, r.a4);
        let timer = self.read8(r.a4 + OBJ_TIMER);
        r.d0 = low_byte(r.d0, timer);
        let at_8 = timer == 0 && {
            let step = self.read8(r.a4 + OBJ_STEP);
            r.d0 = low_byte(r.d0, step);
            step == 8
        };
        if !at_8 {
            self.q_012da0(r);
            return;
        }
        let state = self.read8(ORBIT_STATE).wrapping_add(1);
        self.write8(ORBIT_STATE, state);
        self.write32(r.a4 + OBJ_ROUTINE, ROUTINE_013116);
        self.write8(r.a4 + OBJ_12, 0);
        let flags = self.read8(FLAGS_A5C2);
        self.write8(FLAGS_A5C2, flags | 0x80);
        self.write16(r.a4 + OBJ_RATE, 0xFC00);
        r.d0 = self.r_004fd0(r.d0, r.d4, r.d5, r.d6, r.a5);
    }

    /// `func_013116`, an object's routine: its animation run
    /// (`func_001336`) over and over until it ends, then it goes on as
    /// `func_013124`.
    pub fn r_013116(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        loop {
            (r.d0, r.d1, r.d2, r.d5, r.a0, r.a5, _, r.c) = self.r_001336(r.d0, r.d1, r.d2, r.d5, r.a4);
            if r.c {
                break;
            }
        }
        self.write32(r.a4 + OBJ_ROUTINE, ROUTINE_013124);
        r.c = false;
        self.r_013124(r);
    }

    /// `func_013124`, an object's routine: it falls (`func_001AF6`,
    /// `func_001ABC`); while up its sprite is placed (`func_013134`),
    /// once down it goes back to `func_012CBC` (`.L012F34`).
    pub fn r_013124(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        r.d0 = self.r_001af6(r.a4);
        r.d0 = self.r_001abc(r.d0, r.a4);
        r.n = (r.d0 as u8 as i8) < 0;
        if r.n {
            self.r_013134(r);
        } else {
            self.r_012f34(r.a4);
        }
    }

    /// `func_013134`: the object's sprite placed (`func_001B32`) and its
    /// depth (`func_001B50`); N is clear after (`func_0007D2`).
    pub fn r_013134(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        (r.d0, r.d1) = self.r_001b32(r.d1, r.a4, r.a5);
        r.d0 = self.r_001b50(r.d0, r.a4, r.a5);
        r.n = false;
    }

    /// `func_01313C`: a task of `func_01319E` (depth 0x80, priority
    /// 0x41) at the object's position, flags 0x84, byte 0x18 0x30,
    /// rising (rate 0xFD80, offset 0) in direction `DIRECTION`, and
    /// `func_004FF4`.  The object and the routine's sprite record are
    /// taken back (d4, a4, d5, a5).  Gives back d0, d4, d5, d6, a4, a5
    /// and a6.
    pub fn r_01313c(&mut self, d0: u32, d4: u32, d5: u32, d6: u32, a4: u32, a5: u32) -> (u32, u32, u32, u32, u32, u32, u32) {
        self.r_001542(a4);
        let made = self.r_001222(d5, d6, a5, 0x80, 0x41, ROUTINE_01319E);
        let (d5, d6, a5, a6) = made.unwrap_or_else(|left| left);
        if made.is_ok() {
            self.r_00152a(a6);
            self.write8(a5 + SPRITE_FLAGS, 0x84);
            self.write8(a6 + TASK_18, 0x30);
            self.write16(a6 + TASK_RATE, 0xFD80);
            self.write8(a6 + TASK_OFFSET, 0);
            let direction = self.read8(DIRECTION);
            self.write8(a6 + TASK_DIRECTION, direction);
        }
        let d4 = low_byte(d4, self.read8(RUNNING));
        let a4 = self.read32(RUNNING_ADDR);
        let d5 = low_byte(d5, self.read8(SLOT_INDEX));
        let a5 = self.read32(SLOT_ADDR);
        if made.is_err() {
            return (d0, d4, d5, d6, a4, a5, a6);
        }
        let d0 = self.r_004ff4(d0, d5, d6, a5);
        (d0, d4, d5, d6, a4, a5, a6)
    }

    /// `func_01319E`, a thrown task's routine: frame 0xEA, it falls
    /// (`func_00C742`, 0x20); while up it moves in its direction (speed
    /// 0x60) and its sprite is placed; once down it becomes a put task
    /// (`func_0131B4`) unless `ORBIT_STATE` is set, when it rolls
    /// (`func_01323E`: flags 0x81, byte 0x18 0x10, frame 0xA1 + its
    /// direction, rate 0x200, the Z80 getting 0x85).
    pub fn r_01319e(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        self.write8(r.a5 + SPRITE_FRAME, 0xEA);
        r.d0 = 0x20;
        self.r_00c742(r.d0, r.a6);
        r.d0 = self.r_001aca(r.d0, r.a6);
        let up = (r.d0 as u8 as i8) < 0;
        if !up {
            (r.d0, r.a0) = self.r_0131b4(r.d6, r.a5, r.a6);
            return;
        }
        self.write16(SPEED, 0x60);
        r.d0 = low_byte(r.d0, self.read8(r.a6 + TASK_DIRECTION));
        self.r_001620(r.d0);
        (r.d0, r.d1) = self.r_001a88(r.d0, r.d1, r.a6);
        (r.d0, r.d1) = self.r_001aa2(r.d0, r.d1, r.a6);
        r.d0 = self.r_001b94(r.a5, r.a6);
        r.d0 = self.r_001b74(r.d0, r.a5, r.a6);
        let state = self.read8(ORBIT_STATE);
        r.d0 = low_byte(r.d0, state);
        r.c = false;
        if state == 0 {
            return;
        }
        self.r_00053e(ROUTINE_01323E);
        self.write8(r.a5 + SPRITE_FLAGS, 0x81);
        self.write8(r.a6 + TASK_18, 0x10);
        let (frame, carry) = self.read8(r.a6 + TASK_DIRECTION).overflowing_add(0xA1);
        r.d0 = low_byte(r.d0, frame);
        r.x = carry;
        self.write8(r.a5 + SPRITE_FRAME, frame);
        self.write8(r.a6 + TASK_OFFSET, 0);
        self.write16(r.a6 + TASK_RATE, 0x200);
        r.d0 = low_byte(r.d0, 0x85);
        r.c = false;
        self.r_0034b6(r.d0);
        self.r_01323e(r);
    }

    /// `.L0131B4`: the task becomes a put task (`func_005D46`; flags
    /// 0x84, frame 0xEA, offset 0, byte 0x18 0x10) in `PLACED`
    /// (`func_0130AE`).  Gives back d0 and a0.
    pub fn r_0131b4(&mut self, d6: u32, a5: u32, a6: u32) -> (u32, u32) {
        self.write8(a5 + SPRITE_FLAGS, 0x84);
        self.write8(a5 + SPRITE_FRAME, 0xEA);
        self.write8(a6 + TASK_OFFSET, 0);
        self.write8(a6 + TASK_18, 0x10);
        self.r_00053e(ROUTINE_PUT);
        self.write8(a6 + TASK_18, 0x10);
        self.r_0130ae(d6, a6)
    }

    /// `func_01323E`, a rolling task's routine: the cell ahead in its
    /// direction (`func_0016F6`).  On a cell whose byte is under 5 or 7
    /// and more it stops: `BYTE_AABE` 8, the task ends (`func_00121A`)
    /// and `func_0060CC` runs on its cell.  On 5 or 6 an object there
    /// (`func_0018C4`) is hit: it is made the running object, gets
    /// `func_00E6F8` with the direction + 1, `WORD_ACEE` 0x400, and the
    /// task becomes a put task (`func_0131B4`).  Otherwise it rolls on
    /// (speed its rate, `func_001B14`) and leaves a trail
    /// (`func_0132E8`).
    pub fn r_01323e(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        r.d0 = self.r_0015f8(r.a6);
        r.d0 = low_byte(r.d0, self.read8(r.a6 + TASK_DIRECTION));
        (r.d0, r.d1, r.a0) = self.r_0016f6(r.d0, r.d1);
        r.a0 = self.read32(CELL_AT);
        let cell = self.read8(r.a0);
        r.d0 = low_byte(r.d0, cell);
        if !(CELL_HITS..CELL_STOPS).contains(&cell) {
            r.d0 = self.r_0015f8(r.a6);
            r.a0 = self.r_00167a();
            self.write8(BYTE_AABE, 8);
            r.d6 = self.r_00121a(r.d6);
            let (sprite, task) = (Slot { index: r.d5, addr: r.a5 }, Slot { index: r.d6, addr: r.a6 });
            let spread = self.r_0060cc(r.d0, r.d1, r.d2, sprite, task);
            (r.d0, r.d1, r.d2, r.d6) = (spread.d0, spread.d1, spread.d2, spread.task_index);
            return;
        }
        r.d0 = low_byte(r.d0, self.read8(r.a6 + TASK_DIRECTION));
        let object = self.r_0018c4(r.d0, r.a6);
        r.d0 = object.unwrap_or_else(|left| left);
        if object.is_ok() {
            let (object, address) = self.r_001cfa(low_byte(r.d4, r.d0 as u8));
            self.write8(RUNNING, object as u8);
            self.write32(RUNNING_ADDR, address);
            let (direction, carry) = self.read8(r.a6 + TASK_DIRECTION).overflowing_add(1);
            r.d0 = low_byte(r.d0, direction);
            (r.x, r.c) = (carry, carry);
            self.r_00e6f8(r);
            r.unwound = false;
            self.write16(WORD_ACEE, 0x400);
            let current = self.read8(CURRENT_TASK);
            (r.d6, r.a6) = self.r_0005f8(low_byte(r.d6, current));
            r.d5 = low_byte(r.d5, self.read8(SLOT_INDEX));
            r.a5 = self.read32(SLOT_ADDR);
            (r.d0, r.a0) = self.r_0131b4(r.d6, r.a5, r.a6);
            return;
        }
        r.d0 = self.r_001b14(r.a6);
        let rate = self.read16(r.a6 + TASK_RATE);
        self.write16(SPEED, rate);
        r.d0 = low_byte(r.d0, self.read8(r.a6 + TASK_DIRECTION));
        self.r_001620(r.d0);
        (r.d0, r.d1) = self.r_001a88(r.d0, r.d1, r.a6);
        (r.d0, r.d1) = self.r_001aa2(r.d0, r.d1, r.a6);
        self.rr_0132e8(r);
        r.d0 = self.r_001b7e(r.a5, r.a6);
        r.d0 = self.r_001b5c(r.d0, r.a5);
    }

    /// `func_0132E8` on the task's registers.
    fn rr_0132e8(&mut self, r: &mut Regs) {
        let trail = self.r_0132e8(r.d0, r.d5, r.d6, r.a5, r.a6);
        (r.d0, r.d5, r.d6, r.a5, r.a6) = (trail.d0, trail.sprite_index, trail.task_index, trail.sprite, trail.task);
        if let Some((index, record)) = trail.left {
            (r.d4, r.a4) = (low_byte(r.d4, index), record);
        }
    }

    /// `func_0132E8`: every 4th frame a task of `func_01337A` (depth
    /// 0x80, priority 0xC2, count 8) is left where the running task is,
    /// with its offset and the sprite of the routine's record (its
    /// index, frame, and flags with bit 6 set), its sprite placed.
    /// The running task and its sprite record are taken back and made
    /// the routine's.  `sprite_index`, `task_index`, `sprite` and
    /// `task` are d5, d6, a5 and a6.
    pub fn r_0132e8(&mut self, d0: u32, sprite_index: u32, task_index: u32, sprite: u32, task: u32) -> Trail {
        let turn = self.read8(FRAME) & 3;
        let mut d0 = low_byte(d0, turn);
        if turn != 0 {
            return Trail { d0, sprite_index, task_index, sprite, task, left: None };
        }
        let offset = self.read8(task + TASK_OFFSET);
        self.write8(KEPT_OFFSET, offset);
        self.r_00153a(task);
        let made = self.r_001222(sprite_index, task_index, sprite, 0x80, 0xC2, ROUTINE_01337A);
        let (d5, d6, a5, a6) = made.unwrap_or_else(|left| left);
        let mut left = None;
        if made.is_ok() {
            self.r_00152a(a6);
            self.write8(a6 + TASK_COUNT, 8);
            let offset = self.read8(KEPT_OFFSET);
            self.write8(a6 + TASK_OFFSET, offset);
            let index = self.read8(SLOT_INDEX);
            let record = self.read32(SLOT_ADDR);
            let number = self.read8(record + SPRITE_3);
            self.write8(a5 + SPRITE_3, number);
            let frame = self.read8(record + SPRITE_FRAME);
            self.write8(a5 + SPRITE_FRAME, frame);
            let flags = self.read8(record + SPRITE_FLAGS) | 0x40;
            self.write8(a5 + SPRITE_FLAGS, flags);
            let new = self.read8(NEW_TASK);
            let (_, new_task) = self.r_0005f8(low_byte(d6, new));
            d0 = self.r_001b94(a5, new_task);
            self.write8(SLOT_INDEX, d5 as u8);
            self.write32(SLOT_ADDR, a5);
            d0 = self.r_001b74(d0, a5, new_task);
            left = Some((index, record));
        }
        let current = self.read8(CURRENT_TASK);
        let (task_index, task) = self.r_0005f8(low_byte(d6, current));
        let index = self.read8(task + TASK_SPRITE);
        let (sprite_index, sprite) = self.r_000b5a(low_byte(d5, index));
        self.write8(SLOT_INDEX, sprite_index as u8);
        self.write32(SLOT_ADDR, sprite);
        Trail { d0, sprite_index, task_index, sprite, task, left }
    }

    /// `func_01337A`, a trail task's routine: its sprite's depth
    /// (`func_001B74`) for 8 frames, then it ends (`func_00121A`).
    pub fn r_01337a(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let count = self.read8(r.a6 + TASK_COUNT).wrapping_sub(1);
        self.write8(r.a6 + TASK_COUNT, count);
        if count != 0 {
            r.d0 = self.r_001b74(r.d0, r.a5, r.a6);
        } else {
            r.d6 = self.r_00121a(r.d6);
        }
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x01305E => game.r_01305e(regs),
        0x013068 => game.r_013068(regs),
        0x0130AE => (regs.d0, regs.a0) = game.r_0130ae(regs.d6, regs.a6),
        0x0130DA => game.r_0130da(regs),
        0x013116 => game.r_013116(regs),
        0x013124 => game.r_013124(regs),
        0x013134 => game.r_013134(regs),
        0x01313C => {
            (regs.d0, regs.d4, regs.d5, regs.d6, regs.a4, regs.a5, regs.a6) = game.r_01313c(regs.d0, regs.d4, regs.d5, regs.d6, regs.a4, regs.a5)
        }
        0x01319E => game.r_01319e(regs),
        0x0131B4 => (regs.d0, regs.a0) = game.r_0131b4(regs.d6, regs.a5, regs.a6),
        0x01323E => game.r_01323e(regs),
        0x0132E8 => game.rr_0132e8(regs),
        0x01337A => game.r_01337a(regs),
        _ => return false,
    }
    true
}
