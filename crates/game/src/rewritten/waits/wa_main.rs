//! The reset (`func_007AAE`, the vector at 4) and a pass of the main
//! loop (`loc_009368`), which waits for the frame first.

use crate::{Game, Regs};

/// The reset's table (ROM): three words (the first VDP register word,
/// the count less 1 of RAM's longs cleared, the step from one register
/// word to the next and the value written to the Z80's bus request and
/// reset), five longs (the Z80's RAM, its bus request, its reset, the
/// VDP's data and control ports), then the bytes it sends: 24 VDP
/// registers' values, a long to the control port (a VRAM fill), the
/// Z80's program (38 bytes), three longs to the control port (CRAM's,
/// VSRAM's write commands among them), 4 bytes to the PSG.
const SETUP: u32 = 0x00_7B3C;
const VDP_REGISTERS: u32 = 24;
const Z80_PROGRAM: u32 = 38;
const CRAM_LONGS: u32 = 32;
const VSRAM_LONGS: u32 = 20;
const PSG_BYTES: u32 = 4;
/// The PSG, from the VDP's data port.
const TO_PSG: u32 = 0x11;
/// The Z80's bus request read: bit 0 set until the bus is had.
const BUS_HELD: u8 = 1 << 0;

/// The pads' control ports (port 1 and 2: a long; the extension
/// port: a word): all 0, the console was just switched on.
const CONTROLS: u32 = 0xA10008;
const CONTROL_3: u32 = 0xA1000C;
/// The version register, from the Z80's bus request; its low nibble
/// not 0, the TMSS wants `SEGA` written to it (`TMSS`, from the bus
/// request).
const TO_VERSION: u32 = 0x10FF;
const TO_TMSS: u32 = 0x2F00;
const SEGA: u32 = 0x5345_4741;
/// The extension port's data, read (bit 6) for nothing.
const DATA_3: u32 = 0xA1000D;

/// The VDP's control and data ports, and the status bit up while a
/// DMA runs.
const CONTROL: u32 = 0xC00004;
const DATA: u32 = 0xC00000;
const DMA_BUSY: u16 = 1 << 1;
/// What the checksum's failure shows forever: CRAM's colour 0 red.
const CRAM_0: u32 = 0xC000_0000;
const RED: u16 = 0xE;

/// The header's ROM end and checksum; the sum is of the words from
/// `SUMMED` to the end.
const ROM_END: u32 = 0x1A4;
const CHECKSUM: u32 = 0x18E;
const SUMMED: u32 = 0x200;

/// Work RAM cleared again after `func_003486` (longs).
const WORK: u32 = 0xFFFF_8000;
const WORK_LONGS: u32 = 0x1800;
/// Set while `func_009086` looks for the adaptor.
const PROBE: u32 = 0xFFFF_80C3;

/// Cleared by each pass of the main loop.
const CLEARED_6A: u32 = 0xFFFF_806A;
/// Set to 1 before the step; the vertical interrupt clears it.
const STEPPING: u32 = 0xFFFF_9432;
/// The step's d0 (`func_0093BA`): not 0, the tasks don't run.
const STEP_RESULT: u32 = 0xFFFF_80E4;
/// Counted up after a pass: a frame is ready for the vertical
/// interrupt (which clears it).
const READY: u32 = 0xFFFF_8A56;
/// The frame count, up after each pass.
const FRAME: u32 = 0xFFFF_80D8;
/// The backdrop colour given to `func_000296` at a pass's start.
const BACKDROP: u16 = 0xEEE;

fn low_byte(reg: u32, b: u8) -> u32 {
    (reg & 0xFFFF_FF00) | u32::from(b)
}

fn low_word(reg: u32, w: u16) -> u32 {
    (reg & 0xFFFF_0000) | u32::from(w)
}

impl Game {
    /// `func_007AAE`, the reset.  Switched on (`CONTROLS` and
    /// `CONTROL_3` 0): the TMSS answered; the VDP's registers set from
    /// `SETUP`, a VRAM fill started; the Z80 stopped, its program
    /// copied, started again; all of RAM cleared (the stack down from
    /// 0); CRAM and VSRAM cleared; the PSG quiet; the registers loaded
    /// from the cleared RAM; interrupts masked.  Then, every time: the
    /// DMA waited for, the VDP set (`func_00841E`) and cleared
    /// (`func_00846C`), the ROM's checksum (a bad one stops here with a
    /// red screen), `func_003486`, work RAM cleared, the pads' ports
    /// (`func_007E08`), the main loop's start (`func_009310`), the
    /// adaptor looked for (`func_009086`), the Z80's queue
    /// (`func_00B84C`); interrupts let in.  Gives back the registers.
    pub fn r_007aae(&mut self, regs: &mut Regs) {
        let r = regs;
        // the time the checks only, an instruction's at a time: each
        // gone before the next's effects (`spend`, as `insn` counts it)
        self.spend(0);
        let switched_on = if self.read32(CONTROLS) != 0 {
            // `tst.l` 20, `bne` 10 to the second `bne`, 10
            self.spends(&[20, 10, 10]);
            false
        } else {
            // `tst.l` 20, `bne` 8, `tst.w` 16, `bne` 8 or 10
            self.spends(&[20, 8]);
            let on = self.read16(CONTROL_3) == 0;
            self.spends(&[16, if on { 8 } else { 10 }]);
            on
        };
        if switched_on {
            self.wa_power_on(r);
        }
        // the `bra`
        self.spend(10);
        let _ = self.read16(CONTROL);
        self.spend(16);
        loop {
            let status = self.read16(CONTROL);
            r.d3 = low_word(r.d3, status);
            if status & DMA_BUSY == 0 {
                break;
            }
            // `move.w` 16, `btst` 10, `bne` 10
            self.tick(16);
            self.tick(10);
            self.tick(10);
            self.spend(0);
        }
        // `move.w` 16, `btst` 10, `bne` 8, the `jsr` 20
        self.spends(&[16, 10, 8, 20]);
        r.a2 = self.r_00841e();
        self.spends(&[0, 20]);
        (r.d1, r.d2, r.d3, r.a6) = self.r_00846c();
        self.wa_checksum(r);
        let version = self.read8(DATA_3);
        // `btst` 20, then `bne` 10, or 8 and the `nop` 4; the `jsr` 20
        self.spend(20);
        if version & 0x40 != 0 {
            self.spend(10);
        } else {
            self.spends(&[8, 4]);
        }
        self.spend(20);
        (r.d2, r.d3, r.d4, r.d5, r.a1, r.a2, r.a3, r.a4, r.a5) =
            self.r_003486(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a2, r.a3, r.a4, r.a5, r.a6);
        // a long a turn, 22 cycles: some 135000, more than a frame.  At a
        // soft reset the interrupts are let in, and the vertical
        // interrupt comes during the clearing, as in the original, its
        // counts kept where the clearing has passed (`lea` 8, `move.w` 8,
        // `moveq` 4; `move.l` 12, `dbra` 10, the last 14; the `jsr` 20)
        self.spends(&[0, 8, 8, 4]);
        for k in 0..WORK_LONGS {
            if k > 0 {
                self.spends(&[12, 10]);
            }
            self.write32(WORK + 4 * k, 0);
        }
        self.spends(&[12, 14, 20]);
        r.d0 = low_word(r.d0, 0xFFFF);
        r.d1 = 0;
        r.a0 = WORK + 4 * WORK_LONGS;
        r.d7 = self.r_007e08();
        self.spends(&[0, 20]);
        self.r_009310(r.d2, r.d3, r.d4, r.d5, r.d7, r.a1, r.a2, r.a3, r.a4, r.a5);
        // (`move.b` 16, the `jsr` 20, `clr.b` 16, the `jsr` 20; the stack
        // pointer's `movem.l` 24, `andi` 20 that lets the interrupts in,
        // the `jmp` 12 when the pass starts)
        self.spend(0);
        self.write8(PROBE, 1);
        self.spends(&[16, 20]);
        self.r_009086();
        self.spend(0);
        self.write8(PROBE, 0);
        r.c = false;
        self.spends(&[16, 20]);
        self.r_00b84c();
        self.spends(&[0, 24]);
        self.set_ipl(0);
        self.spend(20);
        self.spend_last(12);
        r.unwound = false;
    }

    /// The reset's part when switched on (0x7AC0-0x7B39), from
    /// `SETUP`; the registers as it leaves them (all from RAM, the
    /// mask 7).
    fn wa_power_on(&mut self, r: &mut Regs) {
        let mut word = self.read16(SETUP) as i16 as i32 as u32;
        let ram_longs = self.read16(SETUP + 2);
        let step = self.read16(SETUP + 4);
        let z80_ram = self.read32(SETUP + 6);
        let busreq = self.read32(SETUP + 10);
        let z80_reset = self.read32(SETUP + 14);
        let data = self.read32(SETUP + 18);
        let control = self.read32(SETUP + 22);
        let mut at = SETUP + 26;
        let version = self.read8(busreq.wrapping_sub(TO_VERSION));
        if version & 0xF != 0 {
            self.write32(busreq + TO_TMSS, SEGA);
        }
        let _ = self.read16(control);
        for _ in 0..VDP_REGISTERS {
            word = low_byte(word, self.read8(at));
            at += 1;
            self.write16(control, word as u16);
            word = low_word(word, (word as u16).wrapping_add(step));
        }
        let fill = self.read32(at);
        at += 4;
        self.write32(control, fill);
        self.write16(data, 0);
        self.write16(busreq, step);
        self.write16(z80_reset, step);
        while self.read8(busreq) & BUS_HELD != 0 {
            self.pass(30);
        }
        for k in 0..Z80_PROGRAM {
            let b = self.read8(at);
            at += 1;
            self.write8(z80_ram + k, b);
        }
        self.write16(z80_reset, 0);
        self.write16(busreq, 0);
        self.write16(z80_reset, step);
        // the stack's way down from 0: all of RAM
        let mut sp = 0_u32;
        for _ in 0..=u32::from(ram_longs) {
            sp = sp.wrapping_sub(4);
            self.write32(sp, 0);
        }
        // two register words (the address step among them), then
        // CRAM's write command and its longs cleared
        for _ in 0..2 {
            let command = self.read32(at);
            at += 4;
            self.write32(control, command);
        }
        for _ in 0..CRAM_LONGS {
            self.write32(data, 0);
        }
        // VSRAM's write command and its longs cleared
        let command = self.read32(at);
        at += 4;
        self.write32(control, command);
        for _ in 0..VSRAM_LONGS {
            self.write32(data, 0);
        }
        for _ in 0..PSG_BYTES {
            let b = self.read8(at);
            at += 1;
            self.write8(data + TO_PSG, b);
        }
        self.write16(z80_reset, 0);
        let mut loaded = [0_u32; 15];
        for (k, reg) in loaded.iter_mut().enumerate() {
            *reg = self.read32(sp.wrapping_add(4 * k as u32));
        }
        [r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a0, r.a1, r.a2, r.a3, r.a4, r.a5, r.a6] = loaded;
        self.set_ipl(7);
    }

    /// The reset's checksum (0x7BCC-0x7C05): the words from `SUMMED`
    /// to `ROM_END` added (the loop's two counts as the original's),
    /// against `CHECKSUM`; a bad one writes `RED` to CRAM's colour 0
    /// forever.  Leaves d0 (the sum), d1, d2, a0 and X as the loop does.
    fn wa_checksum(&mut self, r: &mut Regs) {
        let end = self.read32(ROM_END);
        let words = (end.wrapping_add(1).wrapping_sub(SUMMED) as i32 >> 1) as u32;
        let mut inner = (words as u16).wrapping_sub(1);
        let mut outer = (words >> 16) as u16;
        let mut at = SUMMED;
        let mut sum = 0_u16;
        // the time the checks only, an instruction's at a time: from
        // `movea.l` to `moveq`, `add.w` 8, `dbra` 10 (14 at the end of
        // the count)
        self.spends(&[0, 12, 12, 8, 12, 8, 10, 4, 4, 4]);
        let mut before = 4;
        loop {
            self.spend(before);
            let w = self.read16(at);
            self.spend(8);
            before = 10;
            at = at.wrapping_add(2);
            let (s, carry) = sum.overflowing_add(w);
            sum = s;
            r.x = carry;
            r.c = carry;
            inner = inner.wrapping_sub(1);
            if inner != 0xFFFF {
                continue;
            }
            self.spend(14);
            outer = outer.wrapping_sub(1);
            if outer == 0xFFFF {
                break;
            }
        }
        // the last `dbra` 14, `cmp.w` 12 and `beq` 10
        self.spend(14);
        self.spend(12);
        self.spend(10);
        r.d0 = u32::from(sum);
        r.d1 = words << 16 | 0xFFFF;
        r.d2 = low_word(r.d2, 0xFFFF);
        r.a0 = at;
        if sum != self.read16(CHECKSUM) {
            loop {
                self.write32(CONTROL, CRAM_0);
                self.write16(DATA, RED);
                self.pass(40);
            }
        }
    }

    /// `loc_009368`, a pass of the main loop: the frame waited for
    /// (`func_007DFA`); the backdrop (`func_000296`), the pads' copies
    /// and the input (`func_01041A`, `func_010268`); the step
    /// (`func_0093BA`) and, unless it leaves `STEP_RESULT`, the tasks
    /// (`func_0005C0`) (either may start the game over: then it ends
    /// there); the sprites (`func_0008B2`) and their patterns queued
    /// (`func_0096CE`); `READY` and `FRAME` counted up.  Gives back the
    /// registers, X and C (`FRAME`'s carry).
    ///
    /// The `spend`s are the original's own time between the calls (the
    /// checks only): a pass that sets up an arena or a stage takes its
    /// random numbers from the time.  The frame wait goes through its
    /// wrapper, so the waits build waits as the original's loop does.
    pub fn r_009368(&mut self, regs: &mut Regs) {
        let r = regs;
        r.unwound = false;
        self.spend(20);
        self.w_007dfa();
        self.spend(30);
        r.c = self.r_000296(BACKDROP);
        self.spend(28);
        (r.d1, r.a1, r.a2) = self.r_01041a(r.d1);
        self.spend(20);
        self.r_010268(r.d0);
        self.write8(CLEARED_6A, 0);
        self.write8(STEPPING, 1);
        self.spend(52);
        (r.d0, r.d1, r.d2, r.d3, r.d4, r.d6, r.d7, r.a1, r.a2, r.a3, r.a4, r.a6) =
            self.r_0093ba(r.d0, r.d1, r.d2, r.d3, r.d4, r.d5, r.d6, r.d7, r.a1, r.a2, r.a3, r.a4, r.a6);
        if self.restarted.is_some() {
            return;
        }
        if self.read8(STEP_RESULT) == 0 {
            self.spend(42);
            (r.d0, r.d1, r.d2, r.d3, r.d4, r.d6, r.d7, r.a3, r.a4, r.a6) =
                self.r_0005c0(r.d1, r.d2, r.d3, r.d4, r.d7, r.a1, r.a2, r.a3, r.a4);
            if self.restarted.is_some() {
                return;
            }
            self.spend(18);
        } else {
            self.spend(40);
        }
        (r.d0, r.d1, r.d3, r.d6, r.d7, r.a3, r.a4, r.a6) =
            self.r_0008b2(r.d0, r.d1, r.d3, r.d6, r.d7, r.a3, r.a4, r.a6);
        self.spend(20);
        (r.d0, r.d1, r.d2, r.d5) = self.r_0096ce(r.d0, r.d1, r.d2);
        // each count after the time before it (the vertical interrupt
        // clears `READY` when it comes between them)
        self.spend(0);
        let ready = self.read8(READY);
        self.write8(READY, ready.wrapping_add(1));
        self.spend(16);
        let (frame, carry) = self.read8(FRAME).overflowing_add(1);
        self.write8(FRAME, frame);
        self.spend(26);
        r.x = carry;
        r.c = carry;
    }
}
