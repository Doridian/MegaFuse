//! The menu of pages (`o_menu.rs`) entered and shown: its settings
//! reset (`func_010450`), the screen set up for a page with its task
//! (`loc_0104AE`, also entered from the screens of choices by
//! `func_011A38`), and a page drawn, which waits for the frame
//! (`func_010578`; after a slide's start, `func_011A9C`).

use crate::{Game, Regs};

/// The page shown (a byte; an index into `PAGE_LISTS` and
/// `PAGE_SETUPS`).
const PAGE: u32 = 0xFFAD3A;
/// The list `func_0094D8` loads graphics and text by (a long).
const LOAD_LIST: u32 = 0xFF92FA;
/// The lists `loc_0104AE` loads (D_009C24, D_01054E).
const FIRST_LIST: u32 = 0x009C24;
const MENU_LIST: u32 = 0x01054E;
/// The pages' lists (longs from D_0105D2) and setup routines (longs
/// from D_0105E6, called through the family at 0x105A0).
const PAGE_LISTS: u32 = 0x0105D2;
const PAGE_SETUPS: u32 = 0x0105E6;
/// Set to 1 once a page is drawn and the frame is waited for
/// (`func_012B8E` waits for it to be 0).
const DRAWN: u32 = 0xFF9432;

/// Settings: bits (bit 1 kept by `func_011A38`), and two counts
/// (`COUNT` 2 and `COUNT_2` 3 when the menu is entered).
const SETTINGS: u32 = 0xFF9540;
const BY_SIDE: u8 = 1 << 1;
const COUNT: u32 = 0xFF9541;
const COUNT_2: u32 = 0xFF9542;
/// The choice (0-9; `p_choice.rs`), the line chosen, the slides
/// counted, a byte cleared with them, and while set a slide is fast.
const CHOICE: u32 = 0xFFAD3F;
const LINE: u32 = 0xFFAD3B;
const SLIDES: u32 = 0xFFAD3C;
const BYTE_AD40: u32 = 0xFFAD40;
const FAST_ALWAYS: u32 = 0xFFAD43;
/// How many page changes are going on (`o_menu_tasks.rs`).
const CHANGING: u32 = 0xFFAD44;
/// The menus' input (`o_input.rs`), cleared.
const INPUT: u32 = 0xFFAD02;
/// A slide's direction (2 when none goes on: `p_slide.rs`).
const DIRECTION: u32 = 0xFFAABD;
const NO_SLIDE: u8 = 2;
/// The plane's position (words, x and y) and the scroll's first words
/// (`func_008664` makes the scroll tables' first words of them).
const POSITION_X: u32 = 0xFF9F04;
const POSITION_Y: u32 = 0xFF9F06;
const H_VALUE: u32 = 0xFFD002;
const V_VALUE: u32 = 0xFFD402;
/// The menu's first rows (`POSITION_Y` and `V_VALUE` when entered).
const FIRST_Y: u16 = 0xE0;
/// A byte cleared when the menu is entered.
const CLEARED_80DF: u32 = 0xFF80DF;
/// What `func_010450` gives `func_0011D2` to clear: 4 bytes at 0x2C, in
/// the ROM's vectors (so nothing).
const CLEARED_AT: u32 = 0x00002C;
const CLEARED_LEN: u32 = 4;

/// The tasks: the page 0 task the menu starts with (`func_010A18`),
/// the choices' (`func_01111E`, from `func_011A38`), their priority;
/// and a task copying the scroll (`func_010566`), its priority.
const PAGE_0_TASK: u32 = 0x010A18;
const CHOICES_TASK: u32 = 0x01111E;
const PAGE_TASK_PRIORITY: u32 = 8;
const SCROLL_TASK: u32 = 0x010566;
const SCROLL_TASK_PRIORITY: u8 = 9;
/// The sound command sent when the menu is set up.
const MENU_SOUND: u8 = 0x16;
/// The speed of the fade in (`func_00A506`).
const FADE_SPEED: u8 = 1;
/// The page `func_011A38` shows.
const CHOICES_PAGE: u8 = 4;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

impl Game {
    /// `func_008664` (it leaves flags the caller's callers don't see);
    /// d0 as it leaves it.
    fn wb_scroll(&mut self, d0: u32) -> u32 {
        let mut scroll = Regs { d0, ..Regs::default() };
        self.r_008664(&mut scroll);
        scroll.d0
    }

    /// `func_010450`: the menu entered: the sprite sets
    /// (`func_009840`), its settings reset (`COUNT` 2, `COUNT_2` 3,
    /// page 0, the choice and line 0, the objects' flags:
    /// `func_010B38`, `func_010B8C`), the plane at `FIRST_Y`, the
    /// screen cleared (`func_01052E`), then set up with the page 0
    /// task (`loc_0104AE`).  On the registers, which the loader's
    /// commands and the page's setup take and leave.
    pub fn r_010450(&mut self, r: &mut Regs) {
        (r.d0, r.a0, r.a1) = self.r_009840();
        self.write8(CLEARED_80DF, 0);
        (r.d0, r.d1, r.a0) = self.r_0011d2(CLEARED_LEN, r.d1, CLEARED_AT);
        self.write8(SETTINGS, 0);
        self.r_010b38();
        self.r_010b8c();
        self.write8(CHOICE, 0);
        self.write8(LINE, 0);
        self.write8(COUNT, 2);
        self.write8(COUNT_2, 3);
        self.write8(PAGE, 0);
        self.write16(POSITION_Y, FIRST_Y);
        self.write16(V_VALUE, FIRST_Y);
        r.d0 = self.wb_scroll(r.d0);
        let c = self.r_01052e(r.d5);
        (r.d0, r.d1, r.d6, r.a0, r.a6) = (c.d0, c.d1, c.task_index, c.a0, c.task);
        self.r_0104ae(PAGE_0_TASK, r);
    }

    /// `loc_0104AE` (in `func_010450`): the screen set up for the
    /// page `PAGE` with a task running `routine` (a0; priority 8): no
    /// slide, the plane at x 0, the input cleared, the lists
    /// `FIRST_LIST` and `MENU_LIST` loaded, `MENU_SOUND`, the scroll's
    /// task, the page drawn (`func_010578`, which waits for the frame),
    /// the objects (`func_011B62`), the page's mark and bar
    /// (`func_01091C`), and a fade in (`func_00A506`).  On the
    /// registers.
    pub fn r_0104ae(&mut self, routine: u32, r: &mut Regs) {
        r.d0 = PAGE_TASK_PRIORITY;
        r.a0 = routine;
        (r.d6, r.a6) = self.r_000404(r.d0, r.d5, r.d6, r.a0).unwrap_or_else(|left| left);
        self.write8(BYTE_AD40, 0);
        self.write8(DIRECTION, NO_SLIDE);
        self.write16(POSITION_X, 0);
        self.write16(H_VALUE, 0);
        r.d0 = self.wb_scroll(r.d0);
        self.write8(INPUT, 0);
        for list in [FIRST_LIST, MENU_LIST] {
            self.write32(LOAD_LIST, list);
            self.r_0094d8(r);
            if self.restarted.is_some() {
                return;
            }
        }
        r.d0 = low_byte(r.d0, MENU_SOUND);
        self.r_0034b6(r.d0);
        (r.d6, r.a6) = self.r_0003e8(r.d4, r.d5, r.d6, SCROLL_TASK_PRIORITY, SCROLL_TASK).unwrap_or_else(|left| left);
        self.write8(FAST_ALWAYS, 0);
        self.write8(CHANGING, 0);
        self.r_011a82();
        self.r_010578(r);
        if self.restarted.is_some() {
            return;
        }
        self.p_row_up(r);
        (r.d5, r.d6, r.a5, r.a6) = self.r_01091c(r.d4, r.d5, r.d6, r.a5);
        (r.d0, r.a1) = self.r_00a506(FADE_SPEED, r.d6);
    }

    /// `func_011A38`, a task's routine (the screens of choices going
    /// back to the menu): `SETTINGS` but bit 1 cleared, the screen
    /// cleared (`func_01052E`) and the objects' flags (`func_010B74`),
    /// a slide counted, the plane at y 0, then the screen set up for
    /// page `CHOICES_PAGE` with the task `func_01111E` (`loc_0104AE`).
    pub fn r_011a38(&mut self, regs: &mut Regs) {
        let r = &mut *regs;
        r.unwound = false;
        let settings = self.read8(SETTINGS);
        self.write8(SETTINGS, settings & BY_SIDE);
        let c = self.r_01052e(r.d5);
        (r.d0, r.d1, r.d6, r.a0, r.a6) = (c.d0, c.d1, c.task_index, c.a0, c.task);
        self.r_010b74();
        self.write8(SLIDES, 1);
        self.write16(V_VALUE, 0);
        r.d0 = self.wb_scroll(r.d0);
        self.write16(POSITION_Y, 0);
        self.write8(PAGE, CHOICES_PAGE);
        self.r_0104ae(CHOICES_TASK, r);
    }

    /// The offset of the page's long in `PAGE_LISTS` and `PAGE_SETUPS`
    /// (`PAGE` x 4, added to itself twice as a byte), into d0's low
    /// word (extended).
    fn wb_page_offset(&mut self, r: &mut Regs) -> u32 {
        let page = self.read8(PAGE);
        let twice = page.wrapping_add(page);
        let offset = twice.wrapping_add(twice);
        r.d0 = (r.d0 & 0xFFFF_0000) | u32::from(offset as i8 as i16 as u16);
        i32::from(offset as i8) as u32
    }

    /// `func_010578`: the page `PAGE` drawn: `PLACE` from the plane's
    /// position (`func_0105B0`), its list loaded (`PAGE_LISTS`) and its
    /// setup run (`PAGE_SETUPS`, a family's member on the registers);
    /// then the frame waited for and `DRAWN` set.  On the registers.
    pub fn r_010578(&mut self, r: &mut Regs) {
        r.d0 = self.r_0105b0(r.d0);
        let offset = self.wb_page_offset(r);
        let list = self.read32(PAGE_LISTS.wrapping_add(offset));
        self.write32(LOAD_LIST, list);
        self.r_0094d8(r);
        if self.restarted.is_some() {
            return;
        }
        let offset = self.wb_page_offset(r);
        r.a0 = self.read32(PAGE_SETUPS.wrapping_add(offset));
        // A copy, so the caller's flags are kept.
        let mut setup = *r;
        setup.unwound = false;
        self.call_family_5(r.a0, &mut setup);
        (r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6) =
            (setup.d0, setup.d1, setup.d2, setup.d3, setup.d4, setup.d5, setup.d6, setup.d7, setup.a0, setup.a1, setup.a2, setup.a3, setup.a4, setup.a5, setup.a6);
        if setup.unwound || self.restarted.is_some() {
            return;
        }
        self.r_007dfa();
        self.write8(DRAWN, 1);
    }

    /// `func_011A9C`: a slide in `direction` (d0's low byte) started
    /// (`func_011AA4`), then the page drawn (`func_010578`).  On the
    /// registers.
    pub fn r_011a9c(&mut self, direction: u8, r: &mut Regs) {
        r.d0 = low_byte(r.d0, direction);
        self.r_011aa4(r.d0, r.d6, r.a6);
        self.r_010578(r);
    }
}

/// The adapters of this module's routines (docs/PORT.md, "Rewriting"):
/// the routine at `entry` called with its arguments from the original's
/// registers, its results put back in the registers the original leaves
/// them in, for the checks against the original
/// (`Game::call_by_address`).  False when no routine here is at `entry`.
pub(super) fn adapter(game: &mut crate::Game, entry: u32, regs: &mut crate::Regs) -> bool {
    match entry {
        0x010450 => game.r_010450(regs),
        0x0104AE => game.r_0104ae(regs.a0, regs),
        0x010578 => game.r_010578(regs),
        0x011A38 => game.r_011a38(regs),
        0x011A9C => game.r_011a9c(regs.d0 as u8, regs),
        _ => return false,
    }
    true
}
