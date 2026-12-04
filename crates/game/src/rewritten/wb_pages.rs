//! The menu's page changes (`o_menu_tasks.rs`): to the next page, the
//! plane sliding right (`func_010A9A`, after a sound `func_010A92`, as
//! a task's routine `func_010A7E`, `func_010C54`), to the one before,
//! sliding left (`func_010C04`), and down to the choices (`loc_01109A`)
//! whose task (`func_01111E`, `func_011150`) steps the choice, goes back
//! up or on to the screens of choices.  Each starts a slide and draws
//! the new page (`func_011A9C`), which waits for the frame.

use crate::{Game, Regs};

/// The page shown (a byte).
const PAGE: u32 = 0xFFAD3A;
/// A byte counted with each page change (its bit 0 picks the plane's
/// half the patterns are loaded for: `i_load.rs`).
const BANK: u32 = 0xFF9306;
/// The steps a slide moves the plane's position by (words, across and
/// down: `p_slide.rs`).
const STEP_X: u32 = 0xFF9EEE;
const STEP_Y: u32 = 0xFF9EF0;
/// The slides' directions (`func_011AA4`).
const UP: u8 = 0;
const RIGHT: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 3;
/// A page across and the choices' rows (the steps).
const PAGE_WIDTH: u16 = 0x100;
const CHOICES_HEIGHT: u16 = 0xE0;
/// The slides' frames (two pixels a frame).
const ACROSS_FRAMES: u8 = 0x80;
const DOWN_FRAMES: u8 = 0x70;

/// How many page changes are going on (`func_010BB6` waits).
const CHANGING: u32 = 0xFFAD44;
/// Counted by `func_010A7E`, set by `func_01111E` (`p_marks.rs`: while
/// 0 the objects are put in their row).
const BYTE_AD40: u32 = 0xFFAD40;
/// The slides counted (`p_slide.rs`), cleared by `func_01111E`.
const SLIDES: u32 = 0xFFAD3C;
/// While not 0, a slide goes fast (set by `func_01111E`).
const FAST_ALWAYS: u32 = 0xFFAD43;
/// The menus' input (`o_input.rs`): bits 5-7 go on, bit 4 goes back.
const INPUT: u32 = 0xFFAD02;
const ON: u8 = 0xE0;
const BACK: u8 = 1 << 4;
/// The pads' bits (`func_0102E8`'s high byte) that step the choice:
/// with bit 2 down, else up.
const STEPS: u8 = 0x0C;
const STEP_DOWN: u32 = 1 << 2;
/// Settings: bit 1, the choices go back to page 3, else to page 2.
const SETTINGS: u32 = 0xFF9540;
const BY_SIDE: u8 = 1 << 1;

/// A task's frames to go (a byte) and the routine it goes on with
/// after a wait (`loc_000558`).
const TASK_COUNT: u32 = 0x16;
const TASK_NEXT: u32 = 0x1C;
/// The pages' tasks' routines (`o_menu_tasks.rs`) and the choices'.
const PAGE_1_TASK: u32 = 0x010BCE;
const PAGE_2_TASK: u32 = 0x010CC6;
const PAGE_3_TASK: u32 = 0x010FEE;
const CHOICES_TASK: u32 = 0x01111E;
const CHOICES_WAIT: u32 = 0x011150;
/// Where the choices' task goes on: the routine waiting for the fade
/// (`func_001212`), then the screens of choices (`func_011312`).
const AFTER_FADE: u32 = 0x001212;
const CHOICES_NEXT: u32 = 0x011312;
/// The fade out's speed (`func_00A51A`).
const FADE_SPEED: u32 = 4;
/// Where the choices' task resumes after its yield (`func_000522`),
/// stepped down or up.
const RESUME_DOWN: u32 = 0x011246;
const RESUME_UP: u32 = 0x01127A;

/// The sound commands: on, back, a step; and one for a choice
/// `func_0112BC` refuses (it never does: its C is clear).
const ON_SOUND: u8 = 0x21;
const BACK_SOUND: u8 = 0x22;
const STEP_SOUND: u8 = 0x24;
const REFUSED_SOUND: u8 = 0x31;

type Out = (u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, bool, bool);

fn set_out(r: &mut Regs, o: Out) {
    (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c) = o;
}

#[allow(clippy::type_complexity)]
fn set_regs(r: &mut Regs, o: (u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)) {
    (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6) = o;
}

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

impl Game {
    /// A byte counted up or down by `by`.
    fn wb_count(&mut self, at: u32, by: u8) {
        let value = self.read8(at).wrapping_add(by);
        self.write8(at, value);
    }

    /// A sound command `command` sent (d0's low byte).
    fn wb_sound(&mut self, r: &mut Regs, command: u8) {
        r.d0 = low_byte(r.d0, command);
        self.r_0034b6(r.d0);
    }

    /// The task a6's slide in `direction` for `frames` frames, the
    /// page drawn (`func_011A9C`).
    fn wb_slide(&mut self, r: &mut Regs, direction: u8, frames: u8) {
        self.write8(r.a6 + TASK_COUNT, frames);
        r.d0 = low_byte(r.d0, direction);
        let o = self.r_011a9c(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6);
        set_out(r, o);
    }

    /// `func_010A7E`, a task's routine (page 0's after its wait): a
    /// change over, `BYTE_AD40` counted, the task to go on with page
    /// 1's routine, and the next page (`func_010A9A`).
    pub fn r_010a7e(&mut self, regs: &mut Regs) {
        self.wb_count(CHANGING, 0xFF);
        self.write32(regs.a6 + TASK_NEXT, PAGE_1_TASK);
        self.wb_count(BYTE_AD40, 1);
        let r = &mut *regs;
        let o = self.r_010a9a(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6);
        set_out(r, o);
        r.unwound = false;
    }

    /// `func_010A92`: the on sound, then the next page (`func_010A9A`).
    /// Gives back every register and X.
    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    pub fn r_010a92(&mut self, d0: u32, d1: u32, d2: u32, d3: u32, d4: u32, d5: u32, d6: u32, d7: u32, a0: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) -> (u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, bool) {
        let mut r = Regs { d0, d1, d2, d3, d4, d5, d6, d7, a0, a1, a2, a3, a4, a5, a6, ..Regs::default() };
        self.wb_sound(&mut r, ON_SOUND);
        let (d0, d1, d2, d3, d4, d5, d6, d7, a0, a1, a2, a3, a4, a5, a6, x, _) = self.r_010a9a(r.d0, d1, d2, d3, d4, d5, d6, d7, a0, a1, a2, a3, a4, a5, a6);
        (d0, d1, d2, d3, d4, d5, d6, d7, a0, a1, a2, a3, a4, a5, a6, x)
    }

    /// `func_010A9A`: the next page: `BANK` and `PAGE` counted, the
    /// task a6 sliding the plane right a page, the page drawn.  Gives
    /// back every register, X and C.
    #[allow(clippy::too_many_arguments)]
    pub fn r_010a9a(&mut self, d0: u32, d1: u32, d2: u32, d3: u32, d4: u32, d5: u32, d6: u32, d7: u32, a0: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) -> Out {
        let mut r = Regs { d0, d1, d2, d3, d4, d5, d6, d7, a0, a1, a2, a3, a4, a5, a6, ..Regs::default() };
        self.wb_count(BANK, 1);
        self.wb_count(PAGE, 1);
        self.write16(STEP_X, PAGE_WIDTH);
        self.wb_slide(&mut r, RIGHT, ACROSS_FRAMES);
        (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c)
    }

    /// `func_010C04`: the page before: the back sound, `BANK` and
    /// `PAGE` counted down, the task a6 sliding the plane left a page,
    /// the page drawn.  Gives back every register, X and C.
    #[allow(clippy::too_many_arguments)]
    pub fn r_010c04(&mut self, d0: u32, d1: u32, d2: u32, d3: u32, d4: u32, d5: u32, d6: u32, d7: u32, a0: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) -> Out {
        let mut r = Regs { d0, d1, d2, d3, d4, d5, d6, d7, a0, a1, a2, a3, a4, a5, a6, ..Regs::default() };
        self.wb_sound(&mut r, BACK_SOUND);
        self.wb_count(BANK, 0xFF);
        self.wb_count(PAGE, 0xFF);
        self.write16(STEP_X, PAGE_WIDTH.wrapping_neg());
        self.wb_slide(&mut r, LEFT, ACROSS_FRAMES);
        (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c)
    }

    /// `func_010C54`, a task's routine (page 1's after its wait): a
    /// change over, the task to go on with page 2's routine, the next
    /// page (`func_010A9A`), and the bytes by the number of objects
    /// (`func_011A6E`).
    pub fn r_010c54(&mut self, regs: &mut Regs) {
        self.wb_count(CHANGING, 0xFF);
        self.write32(regs.a6 + TASK_NEXT, PAGE_2_TASK);
        let r = &mut *regs;
        r.unwound = false;
        let o = self.r_010a9a(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6);
        set_out(r, o);
        if self.restarted.is_some() {
            return;
        }
        (r.d0, r.c) = self.r_011a6e(r.d0);
    }

    /// `loc_01109A` (in `func_010CC6`): down to the choices: the on
    /// sound, the task a6 to go on with `func_01111E`, `BANK` and
    /// `PAGE` counted, the plane sliding up its rows (the choices are
    /// below), the page drawn.  Gives back every register, X and C.
    #[allow(clippy::too_many_arguments)]
    pub fn r_01109a(&mut self, d0: u32, d1: u32, d2: u32, d3: u32, d4: u32, d5: u32, d6: u32, d7: u32, a0: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) -> Out {
        let mut r = Regs { d0, d1, d2, d3, d4, d5, d6, d7, a0, a1, a2, a3, a4, a5, a6, ..Regs::default() };
        self.wb_sound(&mut r, ON_SOUND);
        self.write32(a6 + TASK_NEXT, CHOICES_TASK);
        self.wb_count(BANK, 1);
        self.wb_count(PAGE, 1);
        self.write16(STEP_Y, CHOICES_HEIGHT.wrapping_neg());
        self.wb_slide(&mut r, UP, DOWN_FRAMES);
        (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c)
    }

    /// `func_01111E`, a task's routine (after the slide to the
    /// choices), unless the objects are stopped (`func_001BB4`): the
    /// choices' lists drawn (`func_010846`, `PLACE` from the position
    /// first), the colours (`func_0094B2`), the slides counted afresh,
    /// `BYTE_AD40` and `FAST_ALWAYS` set; then `func_011150` its routine
    /// and run.
    pub fn r_01111e(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let stopped;
        (r.c, stopped) = self.r_001bb4();
        if stopped {
            return;
        }
        (r.d0, r.x) = self.r_0105b0(r.d0);
        let o = self.r_010846(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6);
        set_regs(r, o);
        if self.restarted.is_some() {
            return;
        }
        self.r_0094b2();
        self.write8(SLIDES, 0);
        self.write8(BYTE_AD40, 1);
        self.write8(FAST_ALWAYS, 1);
        (r.x, r.c) = self.r_00053e(r.d6, CHOICES_WAIT);
        self.r_011150(regs);
    }

    /// `func_011150`, the choices' task's routine: on `ON` the choice
    /// taken (`func_0112BC`), the on sound, and the task leaves for the
    /// screens of choices (`func_001212` its routine, `CHOICES_NEXT`
    /// kept) after a fade out; on `BACK` the menu's other lists drawn
    /// (`func_0108AE`, `func_0094B2`), the back sound and the plane
    /// sliding down to page 2 (or 3 with `BY_SIDE`), whose task goes
    /// on; on a step (`STEPS`) the step sound and the choice counted
    /// up or down (`func_011294`, `func_0112AA`) and drawn, and the
    /// task yields (`func_000522`) twice before the lists are drawn
    /// again (`RESUME_UP`, `RESUME_DOWN`).
    pub fn r_011150(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let input = self.read8(INPUT);
        r.d0 = low_byte(r.d0, input & ON);
        if input & ON != 0 {
            (r.x, r.c) = self.r_0112bc();
            if r.c {
                r.c = false;
                self.wb_sound(r, REFUSED_SOUND);
                return;
            }
            self.wb_sound(r, ON_SOUND);
            self.write32(r.a6 + TASK_NEXT, CHOICES_NEXT);
            self.r_00053e(r.d6, AFTER_FADE);
            (r.d0, r.a1, r.x, r.c) = self.r_00a51a(FADE_SPEED, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a2, r.a3, r.a4, r.a5);
            return;
        }
        if input & BACK != 0 {
            (r.d0, r.x) = self.r_0105b0(r.d0);
            let o = self.r_0108ae(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x);
            set_regs(r, o);
            if self.restarted.is_some() {
                return;
            }
            r.c = self.r_0094b2();
            if self.read8(SETTINGS) & BY_SIDE != 0 {
                self.write32(r.a6 + TASK_NEXT, PAGE_3_TASK);
            } else {
                self.wb_count(PAGE, 0xFF);
                (r.d0, r.c) = self.r_011a6e(r.d0);
                self.write32(r.a6 + TASK_NEXT, PAGE_2_TASK);
            }
            self.wb_sound(r, BACK_SOUND);
            self.write8(FAST_ALWAYS, 0);
            self.wb_count(BANK, 1);
            self.wb_count(PAGE, 0xFF);
            self.write16(STEP_Y, CHOICES_HEIGHT);
            self.wb_slide(r, DOWN, DOWN_FRAMES);
            return;
        }
        // The pads' high byte, shifted down (X the last bit out).
        let word = self.r_0102e8(r.d0) as u16;
        r.d0 = (r.d0 & 0xFFFF_0000) | u32::from(word >> 8);
        r.x = word & 0x80 != 0;
        let steps = (r.d0 as u8) & STEPS;
        r.d1 = low_byte(r.d1, steps);
        r.c = false;
        if steps == 0 {
            return;
        }
        let pads = r.d0;
        self.wb_sound(r, STEP_SOUND);
        r.d0 = pads;
        self.write32(r.a6 + TASK_NEXT, CHOICES_TASK);
        (r.d0, r.x) = self.r_0105b0(r.d0);
        let down = pads & STEP_DOWN != 0;
        (r.d0, r.x) = if down { self.r_0112aa(r.d0) } else { self.r_011294(r.d0) };
        let o = self.r_0108ae(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x);
        set_regs(r, o);
        if self.restarted.is_some() {
            return;
        }
        let resume = if down { RESUME_DOWN } else { RESUME_UP };
        let unwound;
        (r.x, r.c, unwound) = self.r_000522(r.d6, resume);
        if unwound {
            return;
        }
        // A copy, so the caller's N, Z and V are kept.
        let mut rest = *r;
        if down {
            self.r_011246(&mut rest);
        } else {
            self.r_01127a(&mut rest);
        }
        (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6, r.x, r.c) =
            (rest.d0, rest.d1, rest.d2, rest.d3, rest.d4, rest.d5, rest.d6, rest.d7, rest.a0, rest.a1, rest.a2, rest.a3, rest.a4, rest.a5, rest.a6, rest.x, rest.c);
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x010A7E => game.r_010a7e(regs),
        0x010A92 => {
            (
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a0,
                regs.a1, regs.a2, regs.a3, regs.a4, regs.a5, regs.a6, regs.x,
            ) = game.r_010a92(
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a0,
                regs.a1, regs.a2, regs.a3, regs.a4, regs.a5, regs.a6,
            )
        }
        0x010A9A => {
            (
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a0,
                regs.a1, regs.a2, regs.a3, regs.a4, regs.a5, regs.a6, regs.x, regs.c,
            ) = game.r_010a9a(
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a0,
                regs.a1, regs.a2, regs.a3, regs.a4, regs.a5, regs.a6,
            )
        }
        0x010C04 => {
            (
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a0,
                regs.a1, regs.a2, regs.a3, regs.a4, regs.a5, regs.a6, regs.x, regs.c,
            ) = game.r_010c04(
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a0,
                regs.a1, regs.a2, regs.a3, regs.a4, regs.a5, regs.a6,
            )
        }
        0x010C54 => game.r_010c54(regs),
        0x01109A => {
            (
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a0,
                regs.a1, regs.a2, regs.a3, regs.a4, regs.a5, regs.a6, regs.x, regs.c,
            ) = game.r_01109a(
                regs.d0, regs.d1, regs.d2, regs.d3, regs.d4, regs.d5, regs.d6, regs.d7, regs.a0,
                regs.a1, regs.a2, regs.a3, regs.a4, regs.a5, regs.a6,
            )
        }
        0x01111E => game.r_01111e(regs),
        0x011150 => game.r_011150(regs),
        _ => return false,
    }
    true
}
