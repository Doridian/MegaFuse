//! Objects and their animations.
//!
//! An animation is a list of byte pairs, (how many frames, the sprite
//! frame), ended by 0 (it stops) or 0xFF (it starts again).  Two kinds
//! of record run one:
//!
//! - an object (a4): its sprite record's index and address at
//!   `OBJ_SPRITE`, `OBJ_SPRITE_ADDR`, a table of animations at
//!   `OBJ_ANIMS` (by direction and kind), the one running at `OBJ_ANIM`
//!   (`func_001336`);
//! - a task (a6): its sprite record's index in the task's byte 3, the
//!   animation at `TASK_ANIM` (`func_0013D6`).

use crate::Game;

/// An object's fields.
/// Counts the times it was set up.
const OBJ_COUNT: u32 = 0x00;
/// Set up from `OBJ_INIT_2` (a long).
const OBJ_2: u32 = 0x02;
/// Its sprite record's address (a long) and index.
const OBJ_SPRITE_ADDR: u32 = 0x0A;
const OBJ_SPRITE: u32 = 0x0E;
/// Its direction (bits 0-1) and what its animation is by (added).
const OBJ_DIRECTION: u32 = 0x14;
const OBJ_KIND: u32 = 0x15;
/// Its position (words).
const OBJ_X: u32 = 0x18;
const OBJ_Y: u32 = 0x1A;
/// Its animations (a table of longs) and the one running.
const OBJ_ANIMS: u32 = 0x1C;
const OBJ_ANIM: u32 = 0x20;
/// The animation's frames to go and position (the next pair).
const OBJ_TIMER: u32 = 0x24;
const OBJ_STEP: u32 = 0x25;

/// A task's fields (beyond `task.rs`'s).
const TASK_SPRITE: u32 = 0x03;
/// A long: a position (words, x then y; `TASK_Y` set apart) and two
/// bytes before it.
const TASK_C: u32 = 0x0C;
const TASK_D: u32 = 0x0D;
const TASK_POS: u32 = 0x0E;
const TASK_Y: u32 = 0x10;
const TASK_TIMER: u32 = 0x12;
const TASK_STEP: u32 = 0x13;
const TASK_ANIM: u32 = 0x20;

/// A sprite record's frame and flags (`sprite.rs`).
const SPRITE_FRAME: u32 = 0x04;
const SPRITE_FLAGS: u32 = 0x05;
const BUDGETED: u8 = 1 << 4;
/// A sprite record's position's high bytes (`func_0013C0`).
const SPRITE_X_HIGH: u32 = 0x08;
const SPRITE_Y_HIGH: u32 = 0x0A;

/// What an object is set up with: a long for `OBJ_2`, its animations;
/// a position (words, x then y; one long).
const OBJ_INIT_2: u32 = 0xFF80D0;
const OBJ_INIT_ANIMS: u32 = 0xFF80C8;
const POSITION: u32 = 0xFF9F04;
const POSITION_Y: u32 = 0xFF9F06;
/// A map cell (column, row).
const CELL_X: u32 = 0xFF9F08;
const CELL_Y: u32 = 0xFF9F09;
/// While this isn't 0, `func_001486` finds nothing.
const STOPPED: u32 = 0xFFA3FC;
/// The map's width (in cells).
const WIDTH: u32 = 0xFF9EB2;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

impl Game {
    /// `func_0012A0`: the object at a4 gets a sprite record (at depth
    /// 0x80, `func_000796`; whether it got one isn't looked at), frame
    /// 0, and is set up (`func_0012B6`).  Gives back d0, d5 and a5 (the
    /// sprite record's index and address) and whether the object's
    /// count wrapped (the original's X).
    pub fn r_0012a0(&mut self, d0: u32, d5: u32, obj: u32, a5: u32) -> (u32, u32, u32, bool) {
        let d0 = low_byte(d0, 0x80);
        let (d5, sprite) = self.r_000796(d0).unwrap_or((d5, a5));
        self.write8(obj + OBJ_SPRITE, d5 as u8);
        self.write32(obj + OBJ_SPRITE_ADDR, sprite);
        self.write8(sprite + SPRITE_FRAME, 0);
        let count_wrapped = self.r_0012b6(obj);
        (d0, d5, sprite, count_wrapped)
    }

    /// `func_0012B6`: the object at `obj` set up: counted, its
    /// animations from `OBJ_INIT_ANIMS`, its state cleared, its position
    /// from `POSITION` (`func_001300`).  Gives back whether its count
    /// wrapped from 0xFF to 0 (the original's X, which only
    /// `func_01E3A0` reads, through `func_0012A0`).
    pub fn r_0012b6(&mut self, obj: u32) -> bool {
        let count = self.read8(obj + OBJ_COUNT);
        self.write8(obj + OBJ_COUNT, count.wrapping_add(1));
        let init = self.read32(OBJ_INIT_2);
        self.write32(obj + OBJ_2, init);
        let anims = self.read32(OBJ_INIT_ANIMS);
        self.write32(obj + OBJ_ANIMS, anims);
        for field in [0x14, 0x13, 0x15, 0x10, 0x0F, 0x16, 0x17, 0x24, 0x25] {
            self.write8(obj + field, 0);
        }
        for field in [0x26, 0x28, 0x2A] {
            self.write16(obj + field, 0);
        }
        self.write8(obj + 0x12, 0);
        self.write8(obj + 0x11, 1);
        self.r_001300(obj);
        count == 0xFF
    }

    /// `func_001300`: the object's position from `POSITION`.
    pub fn r_001300(&mut self, obj: u32) {
        let x = self.read16(POSITION);
        self.write16(obj + OBJ_X, x);
        let y = self.read16(POSITION_Y);
        self.write16(obj + OBJ_Y, y);
    }

    /// `func_00130E`: the object's animation by its direction and kind
    /// (`func_00132A`).  Gives back a0 (its table of animations).
    pub fn r_00130e(&mut self, _d0: u32, obj: u32) -> u32 {
        let direction = self.read8(obj + OBJ_DIRECTION) & 3;
        let which = direction.wrapping_add(self.read8(obj + OBJ_KIND));
        self.r_00132a(u32::from(which) * 4, obj)
    }

    /// `func_00132A`: the object's animation, the long `d0` (its low
    /// word) into its table.  Gives back a0, the table.
    pub fn r_00132a(&mut self, d0: u32, obj: u32) -> u32 {
        let anims = self.read32(obj + OBJ_ANIMS);
        let anim = self.read32(anims.wrapping_add(d0 as u16 as i16 as u32));
        self.write32(obj + OBJ_ANIM, anim);
        anims
    }

    /// `loc_001334`: an `rts`.
    pub fn r_001334(&mut self) {}

    /// `func_001336`: the object's animation, a frame on: while a
    /// pair's frames last its sprite frame is shown again; then the next
    /// pair's, its sprite record `BUDGETED`.  Gives back d0, d1, d2, d5
    /// (the sprite record's index), a0 (the animation), a5 (the sprite
    /// record), Z as the original leaves it (set when the frame shown
    /// again, or at the end the sprite's index, is 0) and whether the
    /// animation ended (C; its position back to the start).
    pub fn r_001336(&mut self, d0: u32, d1: u32, d2: u32, d5: u32, obj: u32) -> (u32, u32, u32, u32, u32, u32, bool, bool) {
        let anim = self.read32(obj + OBJ_ANIM);
        let timer = self.read8(obj + OBJ_TIMER);
        if timer != 0 {
            self.write8(obj + OBJ_TIMER, timer - 1);
            let step = self.read8(obj + OBJ_STEP).wrapping_sub(1);
            let d0 = low_word(d0, u16::from(step));
            let frame = self.read8(anim.wrapping_add(u32::from(step)));
            let d1 = low_byte(d1, frame);
            let d5 = low_byte(d5, self.read8(obj + OBJ_SPRITE));
            let sprite = self.read32(obj + OBJ_SPRITE_ADDR);
            self.write8(sprite + SPRITE_FRAME, frame);
            return (d0, d1, d2, d5, anim, sprite, frame == 0, false);
        }
        let mut d0 = low_word(d0, u16::from(self.read8(obj + OBJ_STEP)));
        let mut d1 = d1;
        loop {
            let frames = self.read8(anim.wrapping_add(d0 as u16 as i16 as u32));
            d1 = low_byte(d1, frames);
            match frames {
                0 => {
                    self.write8(obj + OBJ_STEP, 0);
                    self.write8(obj + OBJ_TIMER, 0);
                    let index = self.read8(obj + OBJ_SPRITE);
                    let sprite = self.read32(obj + OBJ_SPRITE_ADDR);
                    return (d0, d1, d2, low_byte(d5, index), anim, sprite, index == 0, true);
                }
                0xFF => d0 = low_word(d0, 0),
                _ => {
                    self.write8(obj + OBJ_TIMER, frames);
                    d0 = low_word(d0, (d0 as u16).wrapping_add(1));
                    let next = (d0 as u8).wrapping_add(1);
                    let d2 = low_byte(d0, next);
                    self.write8(obj + OBJ_STEP, next);
                    let frame = self.read8(anim.wrapping_add(d0 as u16 as i16 as u32));
                    let d1 = low_byte(d1, frame);
                    let d5 = low_byte(d5, self.read8(obj + OBJ_SPRITE));
                    let sprite = self.read32(obj + OBJ_SPRITE_ADDR);
                    self.write8(sprite + SPRITE_FRAME, frame);
                    let flags = self.read8(sprite + SPRITE_FLAGS);
                    self.write8(sprite + SPRITE_FLAGS, flags | BUDGETED);
                    return (low_byte(d0, BUDGETED), d1, d2, d5, anim, sprite, false, false);
                }
            }
        }
    }

    /// `func_0013C0`: sound `d0` (`func_0034B6`) if the sprite record at
    /// `sprite` is on the screen (the high bytes of its x and y 0).
    pub fn r_0013c0(&mut self, d0: u32, sprite: u32) {
        if self.read8(sprite + SPRITE_Y_HIGH) == 0 && self.read8(sprite + SPRITE_X_HIGH) == 0 {
            self.r_0034b6(d0);
        }
    }

    /// `func_0013D6`: the task's animation a frame on, as `func_001336`
    /// (the sprite record not made `BUDGETED`).  Gives back d0, d1, d2,
    /// d5 (the sprite record's index), a0 (the animation), a5 (the
    /// sprite record) and whether the animation ended (C).
    pub fn r_0013d6(&mut self, d0: u32, d1: u32, d2: u32, d5: u32, task: u32) -> (u32, u32, u32, u32, u32, u32, bool) {
        let anim = self.read32(task + TASK_ANIM);
        let timer = self.read8(task + TASK_TIMER);
        if timer != 0 {
            self.write8(task + TASK_TIMER, timer - 1);
            let step = self.read8(task + TASK_STEP);
            let d0 = low_word(d0, u16::from(step));
            let frame = self.read8(anim.wrapping_add(u32::from(step)).wrapping_sub(1));
            let d1 = low_byte(d1, frame);
            let (d5, sprite) = self.task_sprite(d5, task);
            self.write8(sprite + SPRITE_FRAME, frame);
            return (d0, d1, d2, d5, anim, sprite, false);
        }
        let mut d0 = low_word(d0, u16::from(self.read8(task + TASK_STEP)));
        let mut d1 = d1;
        loop {
            let frames = self.read8(anim.wrapping_add(d0 as u16 as i16 as u32));
            d1 = low_byte(d1, frames);
            match frames {
                0 => {
                    self.write8(task + TASK_STEP, 0);
                    self.write8(task + TASK_TIMER, 0);
                    let (d5, sprite) = self.task_sprite(d5, task);
                    return (d0, d1, d2, d5, anim, sprite, true);
                }
                0xFF => d0 = 0,
                _ => {
                    self.write8(task + TASK_TIMER, frames);
                    d0 = low_word(d0, (d0 as u16).wrapping_add(1));
                    let d2 = low_byte(d0, (d0 as u8).wrapping_add(1));
                    self.write8(task + TASK_STEP, d2 as u8);
                    let frame = self.read8(anim.wrapping_add(d0 as u16 as i16 as u32));
                    let d1 = low_byte(d1, frame);
                    let (d5, sprite) = self.task_sprite(d5, task);
                    self.write8(sprite + SPRITE_FRAME, frame);
                    return (d0, d1, d2, d5, anim, sprite, false);
                }
            }
        }
    }

    /// The task's sprite record: d5 with its index, its address
    /// (`func_000B5A`).
    fn task_sprite(&mut self, d5: u32, task: u32) -> (u32, u32) {
        let d5 = low_byte(d5, self.read8(task + TASK_SPRITE));
        self.r_000b5a(d5)
    }

    /// `func_001456`: the first free entry of `func_001CFA`'s table from
    /// 6 to 0x13 (its record's first byte 0): its index (the
    /// original's d0), or None (C set, d0 kept) if none is free.
    pub fn r_001456(&mut self) -> Option<u32> {
        for index in 6..0x14 {
            let (_, record) = self.r_001cfa(index);
            if self.read8(record) == 0 {
                return Some(index);
            }
        }
        None
    }

    /// `func_001486`: whether the map's cell above `CELL_X`, `CELL_Y`
    /// (`func_0016AC`) has a cell of kind 5 or 6 to its left or right
    /// or of kind 4 or 6 above or below it (bit 7 aside; the right one
    /// compared as a word, d1's bits 8-15 in it).  Nothing while
    /// `STOPPED`.  The original gives it back in C.
    pub fn r_001486(&mut self, _d0: u32, d1: u32, _a0: u32) -> bool {
        if self.read8(STOPPED) != 0 {
            return false;
        }
        let y = self.read8(CELL_Y);
        self.write8(CELL_Y, y.wrapping_sub(1));
        let cell = self.r_0016ac();
        let y = self.read8(CELL_Y);
        self.write8(CELL_Y, y.wrapping_add(1));
        let width = u32::from(self.read8(WIDTH));
        let kind = |b: u8| b & 0x7F;
        let left = self.read8(cell.wrapping_add(width).wrapping_sub(1));
        if left != 0 && matches!(kind(left), 5 | 6) {
            return true;
        }
        let right = self.read8(cell.wrapping_add(width).wrapping_add(1));
        if right != 0 {
            let word = (d1 as u16 & 0xFF00) | u16::from(kind(right));
            if matches!(word, 5 | 6) {
                return true;
            }
        }
        let up = self.read8(cell);
        if up != 0 && matches!(kind(up), 4 | 6) {
            return true;
        }
        let down = self.read8(cell.wrapping_add(2 * width));
        down != 0 && matches!(kind(down), 4 | 6)
    }

    /// `func_00152A`: the task's position from `POSITION`, bytes 0xC
    /// and 0xD cleared.
    pub fn r_00152a(&mut self, task: u32) {
        let pos = self.read32(POSITION);
        self.write32(task + TASK_POS, pos);
        self.write8(task + TASK_C, 0);
        self.write8(task + TASK_D, 0);
    }

    /// `func_00153A`: `POSITION` from the task's.
    pub fn r_00153a(&mut self, task: u32) {
        let pos = self.read32(task + TASK_POS);
        self.write32(POSITION, pos);
    }

    /// `func_001542`: `POSITION` from the object's.
    pub fn r_001542(&mut self, obj: u32) {
        let x = self.read16(obj + OBJ_X);
        self.write16(POSITION, x);
        let y = self.read16(obj + OBJ_Y);
        self.write16(POSITION_Y, y);
    }

    /// `func_001550`: the task's position the centre of the map cell
    /// `CELL_X`, `CELL_Y` (16 pixels a cell), bytes 0xC and 0xD
    /// cleared.  Gives back d0 (the y).
    pub fn r_001550(&mut self, d0: u32, task: u32) -> u32 {
        self.write8(task + TASK_C, 0);
        self.write8(task + TASK_D, 0);
        let centre = |cell: u8| ((cell as i8 as u16) << 4) | 8;
        let x = centre(self.read8(CELL_X));
        self.write16(task + TASK_POS, x);
        let row = self.read8(CELL_Y);
        let y = centre(row);
        self.write16(task + TASK_Y, y);
        low_word(d0, y)
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x0012A0 => {
            (regs.d0, regs.d5, regs.a5, regs.x) =
                game.r_0012a0(regs.d0, regs.d5, regs.a4, regs.a5)
        }
        0x0012B6 => regs.x = game.r_0012b6(regs.a4),
        0x001300 => game.r_001300(regs.a4),
        0x00130E => regs.a0 = game.r_00130e(regs.d0, regs.a4),
        0x00132A => regs.a0 = game.r_00132a(regs.d0, regs.a4),
        0x001334 => game.r_001334(),
        0x001336 => {
            (regs.d0, regs.d1, regs.d2, regs.d5, regs.a0, regs.a5, regs.z, regs.c) = game.r_001336(regs.d0, regs.d1, regs.d2, regs.d5, regs.a4)
        }
        0x0013C0 => game.r_0013c0(regs.d0, regs.a5),
        0x0013D6 => {
            (regs.d0, regs.d1, regs.d2, regs.d5, regs.a0, regs.a5, regs.c) = game.r_0013d6(regs.d0, regs.d1, regs.d2, regs.d5, regs.a6)
        }
        0x001456 => {
            let free = game.r_001456();
            regs.c = free.is_none();
            regs.d0 = free.unwrap_or(regs.d0);
        }
        0x001486 => regs.c = game.r_001486(regs.d0, regs.d1, regs.a0),
        0x00152A => game.r_00152a(regs.a6),
        0x00153A => game.r_00153a(regs.a6),
        0x001542 => game.r_001542(regs.a4),
        0x001550 => regs.d0 = game.r_001550(regs.d0, regs.a6),
        _ => return false,
    }
    true
}
