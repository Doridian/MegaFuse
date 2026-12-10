//! The commands of the script the ending's scenes run by (`func_015FAE`
//! reads a command byte from the script, D_016FFA on, and calls the
//! routine its table has for it, commands 1-0x10: `func_016048`-
//! `func_016130`).  Each reads its operand with `func_015F54` (a byte),
//! `func_015F62` (a word) or `func_015F80` (a long); before a word or a
//! long a byte is passed over.  Most set a value the scripted task (`func_015EB4`,
//! `func_015ED0`) or the scene's other task (`func_0161C0`) moves by
//! each frame.  Also the reads of a made task's place and speed
//! (`func_016EFE`, `func_016F08`).

use super::g_objects::Slot;
use crate::Game;

/// What the script's commands (`call_script_command`) and the routines
/// command 0x0F calls (`call_script_routine`) take and give back: d0,
/// whose low byte the script's reads leave the last byte in (its other
/// bytes ride along), and the running task's sprite record (d5, a5) and
/// task (d6, a6), which a routine that makes a task leaves at the one it
/// made (`func_015EB4` takes them back after the script).
#[derive(Clone, Copy)]
pub struct Script {
    pub d0: u32,
    pub sprite: Slot,
    pub task: Slot,
}

/// What `func_015ED0` moves the scripted task by: its speed (a word,
/// to `SPEED`; set to 0 when it goes below 0) and the byte added to it
/// each frame; its angle (a word: the high byte to `func_00410C`), the
/// word added to that each frame and the byte added to that word; its
/// frame (a byte: the high nibble + 0x33 is the sprite's frame), the
/// byte added to that each frame and the byte added to that one.
const SPEED_A: u32 = 0xFFAD6E;
const SPEED_A_STEP: u32 = 0xFFAD74;
const ANGLE_A: u32 = 0xFFAD70;
const ANGLE_A_LOW: u32 = 0xFFAD71;
const TURN_A: u32 = 0xFFAD72;
const TURN_A_STEP: u32 = 0xFFAD75;
const FRAME_A: u32 = 0xFFAD76;
const FRAME_A_STEP: u32 = 0xFFAD77;
const FRAME_A_STEP_STEP: u32 = 0xFFAD78;
/// What `func_0161C0` moves by: a speed (a word, to `SPEED`) and the
/// byte added to it each frame, an angle (a word: the high byte to
/// `func_00410C`), the word added to it each frame and the byte added
/// to that word.
const SPEED_B: u32 = 0xFFAD66;
const SPEED_B_STEP: u32 = 0xFFAD6C;
const ANGLE_B: u32 = 0xFFAD68;
const ANGLE_B_LOW: u32 = 0xFFAD69;
const TURN_B: u32 = 0xFFAD6A;
const TURN_B_STEP: u32 = 0xFFAD6D;
/// How many more calls of `func_015FAE` return before it reads the
/// script again.
const WAIT: u32 = 0xFFAD7F;

/// The task running (its index).
const CURRENT_TASK: u32 = 0xFF80EE;
/// A task's routine (a long).
const TASK_ROUTINE: u32 = 0x04;

/// The place a task is made at (words, x then y; `func_00152A`), the
/// speed `func_00410C`'s velocity is made for, and a byte
/// `func_016E7E` picks the made task's animation by (0-3).
const POSITION_X: u32 = 0xFF9F04;
const POSITION_Y: u32 = 0xFF9F06;
const SPEED: u32 = 0xFF9F00;
const CHOICE: u32 = 0xFF9EF6;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

impl Game {
    /// A byte passed over and a word read (`func_015F54`,
    /// `func_015F62`); gives it back.
    fn u_word(&mut self, script: &mut Script) -> u16 {
        (script.d0, _) = self.r_015f54(script.d0);
        (script.d0, _) = self.r_015f62(script.d0);
        script.d0 as u16
    }

    /// The next byte read (`func_015F54`); gives it back.
    fn u_byte(&mut self, script: &mut Script) -> u8 {
        (script.d0, _) = self.r_015f54(script.d0);
        script.d0 as u8
    }

    /// `func_016048`, command 1: the scripted task's speed.
    pub fn r_016048(&mut self, mut script: Script) -> Script {
        let w = self.u_word(&mut script);
        self.write16(SPEED_A, w);
        script
    }

    /// `func_01605A`, command 2: what its speed changes by.
    pub fn r_01605a(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(SPEED_A_STEP, b);
        script
    }

    /// `func_016066`, command 3: its angle (the high byte; the low one
    /// cleared).
    pub fn r_016066(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(ANGLE_A, b);
        self.write8(ANGLE_A_LOW, 0);
        script
    }

    /// `func_016076`, command 4: what its angle changes by.
    pub fn r_016076(&mut self, mut script: Script) -> Script {
        let w = self.u_word(&mut script);
        self.write16(TURN_A, w);
        script
    }

    /// `func_016088`, command 5: what that changes by.
    pub fn r_016088(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(TURN_A_STEP, b);
        script
    }

    /// `func_016094`, command 6: its frame.
    pub fn r_016094(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(FRAME_A, b);
        script
    }

    /// `func_0160A0`, command 7: what its frame changes by.
    pub fn r_0160a0(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(FRAME_A_STEP, b);
        script
    }

    /// `func_0160AC`, command 8: what that changes by.
    /// No script calls it: reviewed by reading.
    pub fn r_0160ac(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(FRAME_A_STEP_STEP, b);
        script
    }

    /// `func_0160B8`, command 9: `func_0161C0`'s speed.
    pub fn r_0160b8(&mut self, mut script: Script) -> Script {
        let w = self.u_word(&mut script);
        self.write16(SPEED_B, w);
        script
    }

    /// `func_0160CA`, command 0x0A: what that speed changes by.
    pub fn r_0160ca(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(SPEED_B_STEP, b);
        script
    }

    /// `func_0160D6`, command 0x0B: `func_0161C0`'s angle (the high
    /// byte; the low one cleared).
    pub fn r_0160d6(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(ANGLE_B, b);
        self.write8(ANGLE_B_LOW, 0);
        script
    }

    /// `func_0160E6`, command 0x0C: what that angle changes by.
    pub fn r_0160e6(&mut self, mut script: Script) -> Script {
        let w = self.u_word(&mut script);
        self.write16(TURN_B, w);
        script
    }

    /// `func_0160F8`, command 0x0D: what that changes by.
    pub fn r_0160f8(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(TURN_B_STEP, b);
        script
    }

    /// `func_016104`, command 0x0E: the running task's routine becomes
    /// the long read.  Leaves the task the running one.
    pub fn r_016104(&mut self, mut script: Script) -> Script {
        (script.d0, _) = self.r_015f54(script.d0);
        let current = self.read8(CURRENT_TASK);
        let (index, addr) = self.r_0005f8(low_byte(script.task.index, current));
        script.task = Slot { index, addr };
        (script.d0, _) = self.r_015f80(script.d0);
        self.write32(addr + TASK_ROUTINE, script.d0);
        script
    }

    /// `func_01611E`, command 0x0F: the routine at the long read is
    /// called (the makers of the ending's tasks: `func_016240` and the
    /// others of its family).
    pub fn r_01611e(&mut self, mut script: Script) -> Script {
        (script.d0, _) = self.r_015f54(script.d0);
        (script.d0, _) = self.r_015f80(script.d0);
        self.call_script_routine(script.d0, script)
    }

    /// `func_016130`, command 0x10: how many calls of `func_015FAE` to
    /// wait.
    pub fn r_016130(&mut self, mut script: Script) -> Script {
        let b = self.u_byte(&mut script);
        self.write8(WAIT, b);
        script
    }

    /// `func_016EFE`: the place's x read (a word: `POSITION_X`), then
    /// `func_016F08`.
    /// No script calls it (`func_016F74` does): reviewed by reading.
    pub fn r_016efe(&mut self, d0: u32) {
        let (d0, _) = self.r_015f62(d0);
        self.write16(POSITION_X, d0 as u16);
        self.r_016f08(d0)
    }

    /// `func_016F08`: the place's y and the speed read (words:
    /// `POSITION_Y`, `SPEED`), then `CHOICE` (a byte) and a byte passed
    /// over.
    pub fn r_016f08(&mut self, d0: u32) {
        let (d0, _) = self.r_015f62(d0);
        self.write16(POSITION_Y, d0 as u16);
        let (d0, _) = self.r_015f62(d0);
        self.write16(SPEED, d0 as u16);
        let (d0, _) = self.r_015f54(d0);
        self.write8(CHOICE, d0 as u8);
        self.r_015f54(d0);
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x016048 => script(regs, game, crate::Game::r_016048),
        0x01605A => script(regs, game, crate::Game::r_01605a),
        0x016066 => script(regs, game, crate::Game::r_016066),
        0x016076 => script(regs, game, crate::Game::r_016076),
        0x016088 => script(regs, game, crate::Game::r_016088),
        0x016094 => script(regs, game, crate::Game::r_016094),
        0x0160A0 => script(regs, game, crate::Game::r_0160a0),
        0x0160AC => script(regs, game, crate::Game::r_0160ac),
        0x0160B8 => script(regs, game, crate::Game::r_0160b8),
        0x0160CA => script(regs, game, crate::Game::r_0160ca),
        0x0160D6 => script(regs, game, crate::Game::r_0160d6),
        0x0160E6 => script(regs, game, crate::Game::r_0160e6),
        0x0160F8 => script(regs, game, crate::Game::r_0160f8),
        0x016104 => script(regs, game, crate::Game::r_016104),
        0x01611E => script(regs, game, crate::Game::r_01611e),
        0x016130 => script(regs, game, crate::Game::r_016130),
        0x016EFE => game.r_016efe(regs.d0),
        0x016F08 => game.r_016f08(regs.d0),
        _ => return false,
    }
    true
}

/// A script command's (or command 0x0F's routine's) adapter: the script
/// from the original's registers, what it gives back put back there.
pub(super) fn script(regs: &mut crate::Regs, game: &mut Game, routine: fn(&mut Game, Script) -> Script) {
    routine(game, Script::of(regs)).put(regs);
}

impl Script {
    /// From the original's registers.
    pub(super) fn of(regs: &crate::Regs) -> Script {
        Script {
            d0: regs.d0,
            sprite: Slot { index: regs.d5, addr: regs.a5 },
            task: Slot { index: regs.d6, addr: regs.a6 },
        }
    }

    /// Into the original's registers.
    pub(super) fn put(self, regs: &mut crate::Regs) {
        (regs.d0, regs.d5, regs.a5, regs.d6, regs.a6) =
            (self.d0, self.sprite.index, self.sprite.addr, self.task.index, self.task.addr);
    }

    /// As registers, the rest 0 (a target no trace saw, `call_family_other`).
    pub(super) fn regs(self) -> crate::Regs {
        let mut regs = crate::Regs::default();
        self.put(&mut regs);
        regs
    }
}
