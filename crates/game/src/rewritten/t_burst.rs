//! The beaten boss (`t_boss.rs`'s `loc_015432`), 0x159A0-0x15C26: its
//! routines while it bursts (`func_0159A0`, `func_0159F4`,
//! `func_015A20`), the bursts at random around it every 8 frames
//! (`func_015AB8`), the pieces thrown out that bounce and fade
//! (`func_015B56`), and the task that ends the stage after it
//! (`func_015A8C`).

use super::t_common::*;
use crate::{Game, Regs};

/// The routines (code addresses).
const BURSTING: u32 = 0x0159F4;
const FALLING_APART: u32 = 0x015A20;
const AFTER: u32 = 0x015A8C;
const BURST: u32 = 0x015B42;
const PIECE: u32 = 0x015BC6;
const PIECE_FADING: u32 = 0x015C1C;
/// What `AFTER` starts when its time is up (`func_019262`).
const NEXT_STAGE: u32 = 0x019262;

/// Animations in the ROM.
const ANIM_BURSTING: u32 = 0x0EAB98;
const ANIM_FALLING_APART: u32 = 0x0EABAA;
const ANIM_BURST: u32 = 0x0EAB8A;

/// The sprite frames of the four pieces thrown as it starts to burst.
const FIRST_PIECES: [u8; 4] = [0x4A, 0x4B, 0x8E, 0x64];

/// The frame count (`sprite.rs`): a burst on frames whose low 3 bits
/// are 0.
const FRAME: u32 = 0xFFFF_80D8;

/// A piece's velocity (words, kept in the task: x, y).
const TASK_VELOCITY_X: u32 = 0x16;
const TASK_VELOCITY_Y: u32 = 0x18;

/// What a burst or a piece leaves: d0-d3, the running object's index
/// (d4's low byte) and address, the sprite index (d5) and record, d6
/// and a6 (the task made, or what `func_001222` left).
pub struct Burst {
    pub d0: u32,
    pub d1: u32,
    pub d2: u32,
    pub d3: u32,
    pub running: u8,
    pub sprite_index: u32,
    pub d6: u32,
    pub object: u32,
    pub sprite: u32,
    pub task: u32,
}

impl Burst {
    fn of(r: &Regs) -> Self {
        Burst {
            d0: r.d0,
            d1: r.d1,
            d2: r.d2,
            d3: r.d3,
            running: r.d4 as u8,
            sprite_index: r.d5,
            d6: r.d6,
            object: r.a4,
            sprite: r.a5,
            task: r.a6,
        }
    }

    /// Into the registers the original leaves them in.
    pub fn put(&self, r: &mut Regs) {
        (r.d0, r.d1, r.d2, r.d3) = (self.d0, self.d1, self.d2, self.d3);
        r.d4 = low_byte(r.d4, self.running);
        (r.d5, r.d6, r.a4, r.a5, r.a6) = (self.sprite_index, self.d6, self.object, self.sprite, self.task);
    }
}

impl Game {
    /// `func_0159A0` (the beaten boss's routine): bursts
    /// (`func_015AAA`) and its animation; when that ends,
    /// `ANIM_BURSTING`, four pieces (`func_015B56` with
    /// `FIRST_PIECES`), and 0x80 frames of `BURSTING` from the next
    /// frame.
    pub fn r_0159a0(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        self.t_bursts(r);
        self.t_animate(r);
        if !r.c {
            return;
        }
        self.r_001542(r.a4);
        self.write32(r.a4 + OBJ_ANIM, ANIM_BURSTING);
        for frame in FIRST_PIECES {
            r.d3 = low_byte(r.d3, frame);
            self.t_throw_piece(r);
        }
        self.write32(r.a4 + OBJ_ROUTINE, BURSTING);
        self.write8(r.a4 + OBJ_26, 0x80);
    }

    /// `func_0159F4`, `BURSTING`: bursts and its animation for
    /// `OBJ_26`'s frames; then `ANIM_FALLING_APART` from its start and
    /// `FALLING_APART` (at once).
    pub fn r_0159f4(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        self.t_bursts(r);
        self.t_animate(r);
        if !self.t_count_down(r, r.a4 + OBJ_26) {
            return;
        }
        self.write32(r.a4 + OBJ_ANIM, ANIM_FALLING_APART);
        self.write8(r.a4 + OBJ_TIMER, 0);
        self.write8(r.a4 + OBJ_STEP, 0);
        self.write32(r.a4 + OBJ_ROUTINE, FALLING_APART);
        r.c = false;
        self.r_015a20(r);
    }

    /// `func_015A20`, `FALLING_APART`: bursts and its animation; when
    /// that ends, sound 0x5F, the task `AFTER` (priority 0x42, 0x80
    /// frames), the object gone (its sprite record freed, `OBJ_ID` 0),
    /// a last burst (`func_015AB8`) and 16 pieces (`func_015B16`) at
    /// speed 0x200.  Gives back every register as left (d0 0xFFFF).
    /// Differs in the check as its translation does: the random
    /// numbers change under an interrupt during the call.
    pub fn r_015a20(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        self.t_bursts(r);
        self.t_animate(r);
        if !r.c {
            return;
        }
        self.t_sound(r, 0x5F);
        self.t_make_bare_task(r, 0x42, AFTER);
        self.write8(r.a6 + TASK_COUNT, 0x80);
        self.t_reload_object(r);
        self.r_000890();
        self.write8(r.a4 + OBJ_ID, 0);
        self.r_015ab8(r.d1, r.d2, r.d3, r.d5, r.d6, r.a4).put(r);
        self.t_reload_object(r);
        self.r_001542(r.a4);
        self.write16(SPEED, 0x200);
        // d0 is kept around each call (movem), the dbra's count
        for _ in 0..16 {
            self.t_burst_piece(r);
        }
        r.d0 = 0xFFFF;
    }

    /// `func_015A8C`, `AFTER`: when its count is up, the task ends and
    /// a task running `NEXT_STAGE` (priority 0x32) starts.
    pub fn r_015a8c(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        if !self.t_count_down(r, r.a6 + TASK_COUNT) {
            return;
        }
        self.t_task_end_bare(r);
        self.t_make_bare_task(r, 0x32, NEXT_STAGE);
    }

    /// `func_015AAA`: on frames whose low 3 bits are 0, a burst
    /// (`func_015AB8`, from d1, d2, d3, `sprite_index`, d6 and `object`);
    /// on the others Err with those bits (d0's low byte).
    pub fn r_015aaa(&mut self, d1: u32, d2: u32, d3: u32, sprite_index: u32, d6: u32, object: u32) -> Result<Burst, u8> {
        let phase = self.read8(FRAME) & 7;
        if phase != 0 {
            return Err(phase);
        }
        Ok(self.r_015ab8(d1, d2, d3, sprite_index, d6, object))
    }

    /// `func_015AAA` on the object's registers.
    fn t_bursts(&mut self, r: &mut Regs) {
        match self.r_015aaa(r.d1, r.d2, r.d3, r.d5, r.d6, r.a4) {
            Ok(burst) => burst.put(r),
            Err(phase) => r.d0 = low_byte(r.d0, phase),
        }
    }

    /// `func_015AB8`: a task running `BURST` (priority 0xC2, sprite
    /// depth 1, `ANIM_BURST`) at `object` (a4), moved at random 0x20
    /// pixels or less either way along x, 0x10 along y; then, at speed
    /// a random byte, a piece (`func_015B16`).  If no task can be had,
    /// d4, a4, d5 and a5 back to the running object.  d1, d2, d3,
    /// `sprite_index` (d5) and d6 are the registers it starts from.
    pub fn r_015ab8(&mut self, d1: u32, d2: u32, d3: u32, sprite_index: u32, d6: u32, object: u32) -> Burst {
        let mut regs = Regs { d1, d2, d3, d5: sprite_index, d6, a4: object, ..Regs::default() };
        let r = &mut regs;
        self.r_001542(r.a4);
        let x = self.read8(POSITION_X_LOW).wrapping_sub(0x20);
        self.write8(POSITION_X_LOW, x);
        let n = self.t_random(r) & 0x3F;
        r.d0 = low_byte(r.d0, n);
        let x = self.read8(POSITION_X_LOW).wrapping_add(n);
        self.write8(POSITION_X_LOW, x);
        let y = self.read8(POSITION_Y_LOW).wrapping_sub(0x20);
        self.write8(POSITION_Y_LOW, y);
        let n = self.t_random(r) & 0x1F;
        r.d0 = low_byte(r.d0, n);
        let y = self.read8(POSITION_Y_LOW).wrapping_add(n);
        self.write8(POSITION_Y_LOW, y);
        self.t_make_task(r, 1, 0xC2, BURST);
        if r.c {
            (r.d4, r.d5, r.a4, r.a5) = self.r_015b30(r.d4, r.d5);
            return Burst::of(r);
        }
        self.r_00152a(r.a6);
        self.write32(r.a6 + TASK_ANIM, ANIM_BURST);
        self.write8(r.a5 + SPRITE_FLAGS, 0x81);
        self.write16(SPEED, 0);
        let speed = self.t_random(r);
        self.write8(SPEED_LOW, speed);
        self.r_015b16(r.d1, r.d2, r.d3, r.d5, r.d6)
    }

    /// `func_015B16`: a piece (`func_015B56`, from d1, d2,
    /// `sprite_index` and d6) of frame 0x1F-0x21 at random
    /// (`func_001BC0`; d3's low byte), sound 0x5E; d4, a4, d5 and a5
    /// back to the running object.  Differs in the check as its
    /// translation does, in `func_015A20`'s calls (an interrupt during
    /// them).
    pub fn r_015b16(&mut self, d1: u32, d2: u32, d3: u32, sprite_index: u32, d6: u32) -> Burst {
        let d0 = self.r_001bc0(2, d1);
        let frame = (d0 as u8).wrapping_add(0x1F);
        let mut left = self.r_015b56(low_byte(d0, frame), d1, d2, low_byte(d3, frame), sprite_index, d6);
        left.d0 = low_byte(left.d0, 0x5E);
        self.r_0034b6(left.d0);
        let (d4, d5, a4, a5) = self.r_015b30(u32::from(left.running), left.sprite_index);
        (left.running, left.sprite_index, left.object, left.sprite) = (d4 as u8, d5, a4, a5);
        left
    }

    /// `func_015B16` on the object's registers.
    fn t_burst_piece(&mut self, r: &mut Regs) {
        self.r_015b16(r.d1, r.d2, r.d3, r.d5, r.d6).put(r);
    }

    /// `loc_015B30`: d4, a4, d5 and a5 back to the running object.
    /// Gives back those.
    pub fn r_015b30(&mut self, d4: u32, d5: u32) -> (u32, u32, u32, u32) {
        let mut r = Regs { d4, d5, ..Regs::default() };
        self.t_reload_object(&mut r);
        self.t_reload_sprite(&mut r);
        (r.d4, r.d5, r.a4, r.a5)
    }

    /// `func_015B42`, `BURST`: the task rises a pixel a frame with its
    /// animation, and ends with it.
    pub fn r_015b42(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let y = self.read8(r.a6 + TASK_Y_LOW).wrapping_sub(1);
        self.write8(r.a6 + TASK_Y_LOW, y);
        self.t_task_animate(r);
        if r.c {
            self.t_task_end(r);
            return;
        }
        self.t_task_place(r);
    }

    /// `func_015B56`: a task running `PIECE` (priority 0xC2, sprite
    /// depth 1) at `POSITION_X`, `POSITION_Y`, of frame d3 (its low
    /// byte), thrown at a random angle at `SPEED` (`func_00410C`, with
    /// d1 and d2; the velocity kept), offset 0 going up (rate 0xFB and
    /// a random low byte), to bounce once or twice (`TASK_12`); then
    /// d4, a4, d5 and a5 back to the running object.  d0, `sprite_index`
    /// (d5) and d6 are what is left when no task can be had.  Differs
    /// in the check as its translation does, in `func_015A20`'s calls
    /// (an interrupt during them).
    pub fn r_015b56(&mut self, d0: u32, d1: u32, d2: u32, d3: u32, sprite_index: u32, d6: u32) -> Burst {
        let mut regs = Regs { d0, d1, d2, d3, d5: sprite_index, d6, ..Regs::default() };
        let r = &mut regs;
        self.t_make_task(r, 1, 0xC2, PIECE);
        if !r.c {
            self.r_00152a(r.a6);
            self.write8(r.a5 + SPRITE_FLAGS, 0x81);
            self.write8(r.a5 + SPRITE_FRAME, r.d3 as u8);
            self.t_random(r);
            (r.d0, r.d1, r.d2) = self.r_00410c(r.d0, r.d1, r.d2);
            let vx = self.read16(VELOCITY_X);
            self.write16(r.a6 + TASK_VELOCITY_X, vx);
            let vy = self.read16(VELOCITY_Y);
            self.write16(r.a6 + TASK_VELOCITY_Y, vy);
            self.write8(r.a6 + TASK_OFFSET, 0);
            let low = self.t_random(r);
            self.write8(r.a6 + TASK_RATE_LOW, low);
            self.write8(r.a6 + TASK_RATE, 0xFB);
            let bounces = (self.t_random(r) & 1) + 1;
            r.d0 = low_byte(r.d0, bounces);
            self.write8(r.a6 + TASK_12, bounces);
            self.t_task_place_offset(r);
        }
        self.t_reload_object(r);
        self.t_reload_sprite(r);
        Burst::of(r)
    }

    /// `func_015B56` on the object's registers.
    fn t_throw_piece(&mut self, r: &mut Regs) {
        self.r_015b56(r.d0, r.d1, r.d2, r.d3, r.d5, r.d6).put(r);
    }

    /// `func_015BC6`, `PIECE`: the task moves by its velocity, falls
    /// (rate up 0x30, `func_00C742`; offset by it); each time it is
    /// down (offset not negative) it bounces (offset 0, rate -0x100);
    /// at the last, 0x40 frames of `PIECE_FADING` (at once), its sprite
    /// flags 0xC1.  The sprite placed and its depth.
    pub fn r_015bc6(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let vx = self.read16(r.a6 + TASK_VELOCITY_X);
        self.write16(VELOCITY_X, vx);
        let vy = self.read16(r.a6 + TASK_VELOCITY_Y);
        self.write16(VELOCITY_Y, vy);
        self.t_move_x(r);
        self.t_move_y(r);
        r.d0 = 0x30;
        self.r_00c742(r.d0, r.a6);
        r.d0 = self.r_001aca(r.d0, r.a6);
        let up = (r.d0 as u8 as i8) < 0;
        if !up {
            self.write8(r.a6 + TASK_OFFSET, 0);
            self.write16(r.a6 + TASK_RATE, 0xFF00);
            let left = self.read8(r.a6 + TASK_12).wrapping_sub(1);
            self.write8(r.a6 + TASK_12, left);
            if left == 0 {
                self.write8(r.a6 + TASK_COUNT, 0x40);
                self.write8(r.a5 + SPRITE_FLAGS, 0xC1);
                self.t_next_task(r, PIECE_FADING);
                self.r_015c1c(r);
                return;
            }
        }
        self.t_piece_place(r);
    }

    /// `loc_015BFC` on the registers.
    fn t_piece_place(&mut self, r: &mut Regs) {
        r.d0 = self.r_015bfc(r.a5, r.a6);
    }

    /// `loc_015BFC`: the sprite placed for the task with its offset
    /// (`func_001B94`) and its depth (`func_001B74`).  Gives back d0.
    pub fn r_015bfc(&mut self, a5: u32, a6: u32) -> u32 {
        let d0 = self.r_001b94(a5, a6);
        self.r_001b74(d0, a5, a6)
    }

    /// `func_015C1C`, `PIECE_FADING`: placed (`loc_015BFC`) for its
    /// count's frames, then the task ends.
    pub fn r_015c1c(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        if self.t_count_down(r, r.a6 + TASK_COUNT) {
            self.t_task_end(r);
            return;
        }
        self.t_piece_place(r);
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x0159A0 => game.r_0159a0(regs),
        0x0159F4 => game.r_0159f4(regs),
        0x015A20 => game.r_015a20(regs),
        0x015A8C => game.r_015a8c(regs),
        0x015AAA => game.t_bursts(regs),
        0x015AB8 => game.r_015ab8(regs.d1, regs.d2, regs.d3, regs.d5, regs.d6, regs.a4).put(regs),
        0x015B16 => game.t_burst_piece(regs),
        0x015B30 => (regs.d4, regs.d5, regs.a4, regs.a5) = game.r_015b30(regs.d4, regs.d5),
        0x015B42 => game.r_015b42(regs),
        0x015B56 => game.t_throw_piece(regs),
        0x015BC6 => game.r_015bc6(regs),
        0x015BFC => regs.d0 = game.r_015bfc(regs.a5, regs.a6),
        0x015C1C => game.r_015c1c(regs),
        _ => return false,
    }
    true
}
