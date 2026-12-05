//! The vertical interrupt's handler (`func_007C5A`): once the main loop
//! has a frame ready, three DMAs from work RAM to the VDP and the pads
//! read; then the palette, the queue of copies, the main loop's wait
//! ended, a VRAM copy and the counts.

use crate::Game;

/// The VDP's control and data ports.
const CONTROL: u32 = 0xC00004;
const DATA: u32 = 0xC00000;
/// The status bit that stays up while a DMA runs.
const DMA_BUSY: u16 = 1 << 1;
/// The VDP's register 1 as the game keeps it (a control port word);
/// its bit 4 lets DMA run.
const REG1: u32 = 0xFFFF_F006;
const DMA_ON: u16 = 1 << 4;

/// The Z80's bus request (bit 8 written: the 68000 wants the bus; bit
/// 0 read: set until the Z80 has let it go).
const BUSREQ: u32 = 0xA11100;
const BUS_WANTED: u16 = 0x100;
const BUS_HELD: u8 = 1 << 0;

/// Set while the handler runs: an interrupt that comes meanwhile does
/// nothing.
const BUSY: u32 = 0xFFFF_80D5;
/// Set (counted up) by the main loop when it has made a frame; the
/// handler copies it to the VDP (the DMAs, the queue) only then, and
/// clears it.
const READY: u32 = 0xFFFF_8A56;
/// Set by the main loop before it waits (`func_007DFA`); cleared here.
const WAITING: u32 = 0xFFFF_805A;
/// Counted up at each handler's run (bytes).
const COUNT_1: u32 = 0xFFFF_80D4;
const COUNT_2: u32 = 0xFFFF_A400;
/// Set to 1 by the main loop before its step; cleared here.
const STEPPING: u32 = 0xFFFF_9432;
/// The original's time in the handler, spent only with
/// `Game::original_time` ([`Game::spend`]), but for its DMAs' (which
/// the port's take too): when a frame is `READY` (some 6,400 cycles in
/// all, the step starts that much into the frame) and when none is (a
/// loader runs for frames: the step isn't done).
const READY_TIME: u32 = 4762;
const NOT_READY: u32 = 658;

/// The DMAs of a frame: work RAM to VRAM 0xFE00 (0x100 words: the
/// sprite table where `func_00841E` puts it, register 5), to VRAM
/// 0xFC00 (2 words: the horizontal scroll table, register 13) and to
/// VSRAM 0 (0x28 words); each as its registers 19-23 (the length and
/// the source halved: two longs and a word to the control port), the
/// command's two words, and the command that writes the first word
/// again.
const SPRITES: Dma = Dma {
    length_source: [0x9401_9300, 0x96EC_9500],
    source_high: 0x977F,
    command: [0x7E00, 0x83],
    again: 0x7E00_0003,
    from: 0xFFFF_D800,
};
const SCROLL: Dma = Dma {
    length_source: [0x9400_9302, 0x96E8_9500],
    source_high: 0x977F,
    command: [0x7C00, 0x83],
    again: 0x7C00_0003,
    from: 0xFFFF_D000,
};
const VSCROLL: Dma = Dma {
    length_source: [0x9400_9328, 0x96EA_9500],
    source_high: 0x977F,
    command: [0x4000, 0x90],
    again: 0x4000_0010,
    from: 0xFFFF_D400,
};

/// A DMA to the VDP as `wa_dma` makes it: the control port's longs
/// and words, and where its first word is (`from`, read again after
/// it).
pub(super) struct Dma {
    pub length_source: [u32; 2],
    pub source_high: u16,
    pub command: [u16; 2],
    pub again: u32,
    pub from: u32,
}

impl Game {
    /// `func_007C5A`, the vertical interrupt's handler (registers
    /// saved).  Unless `BUSY`: if `READY`, the three DMAs (`wa_dma`)
    /// and the pads read (`func_007E1E`); the palette (`func_0094C8`,
    /// given the pads' d0, else 0: the translation's d0 at an
    /// interrupt), if `READY` the queue's copies (`func_0097CE`);
    /// `WAITING` cleared, a VRAM copy (`func_00B954`); `READY` and
    /// `STEPPING` cleared, the counts up.
    pub fn r_007c5a(&mut self) {
        if self.read8(BUSY) != 0 {
            return;
        }
        let busy = self.read8(BUSY);
        self.write8(BUSY, busy.wrapping_add(1));
        let mut d0 = 0;
        if self.read8(READY) == 0 {
            self.spend(NOT_READY);
        } else {
            self.spend(READY_TIME);
            for dma in [SPRITES, SCROLL, VSCROLL] {
                let _ = self.wa_dma(&dma);
            }
            d0 = self.r_007e1e(0, 0);
        }
        self.r_0094c8(d0);
        if self.read8(READY) != 0 {
            self.r_0097ce();
        }
        if self.read8(WAITING) != 0 {
            self.write8(WAITING, 0);
        }
        self.r_00b954();
        self.write8(READY, 0);
        for count in [COUNT_1, COUNT_2] {
            let n = self.read8(count);
            self.write8(count, n.wrapping_add(1));
        }
        self.write8(STEPPING, 0);
        self.write8(BUSY, 0);
    }

    /// A DMA to the VDP (as `func_0082FA` makes one too): DMA let
    /// run (`REG1` with `DMA_ON`); interrupts masked and the Z80's bus
    /// taken; the registers, the command's first word; once the bus is
    /// had, its second word (the DMA runs); after it the bus back as
    /// it was, `REG1` again, and the first word written again by hand
    /// (`dma.again`, the word at `dma.from`); the interrupt mask back.
    /// Gives back the word first written to the control port (`REG1`
    /// with `DMA_ON`: `func_0082FA` leaves it in d4's low word).
    pub(super) fn wa_dma(&mut self, dma: &Dma) -> u16 {
        let on = self.read16(REG1) | DMA_ON;
        self.write16(CONTROL, on);
        let ipl = self.ipl();
        self.set_ipl(7);
        let bus = self.read16(BUSREQ) ^ BUS_WANTED;
        self.write16(BUSREQ, BUS_WANTED);
        for long in dma.length_source {
            self.write32(CONTROL, long);
        }
        self.write16(CONTROL, dma.source_high);
        self.write16(CONTROL, dma.command[0]);
        while self.read8(BUSREQ) & BUS_HELD != 0 {
            self.pass(30);
        }
        self.write16(CONTROL, dma.command[1]);
        while self.read16(CONTROL) & DMA_BUSY != 0 {
            self.pass(26);
        }
        self.write16(BUSREQ, bus);
        let reg1 = self.read16(REG1);
        self.write16(CONTROL, reg1);
        self.write32(CONTROL, dma.again);
        let first = self.read16(dma.from);
        self.write16(DATA, first);
        self.set_ipl(ipl);
        on
    }
}
