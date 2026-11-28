# Oddities

What rewriting the port (docs/PORT.md, "Rewriting") found odd in the
disassembly and the game, routine by routine.  The first three sections
are leads for tools/disasm.py (code, data and pointers it has wrong);
none changes the match, as asm/ reassembles byte for byte either way.

## Code emitted as data

No trace runs these, so they stay `.byte`, but they read as code:

- 0x3F14 (after `D_003F0F`): `move.b #1,d1; bra.s 0x3EC8`, a second
  entry into `func_003EC4` (1 in d1 instead of 2) that nothing calls.
- 0x81C4-0x81DD: `move.l #0x81DE,(0xF000).w; bclr #4,(0xF005).w;
  move.w (0xF004).w,(0xC00004).l; rts`, so `D_0081DE` is a code
  pointer; 0x81DE is an `rts`, then what looks like a routine.
- 0x8D2C: 20 bytes of dead code after a `bra` (`move.b d0,(0x80B7).w`
  ...).
- After `D_013838`'s 8 bytes (data for `func_00B8C0`): some 0x9E bytes
  of code that make tasks of `func_01393C`, the only caller of 0x138F8,
  0x138DE and 0x13988.  0x13836 is an unreachable `rts` after
  `jmp func_000560`.
- `D_01974E`'s tail, 0x19774-0x197DB: `jsr`s to `func_00B49A`,
  `func_008632`, `func_008664`, and the code that puts `func_0197DC` in
  the H-interrupt list (0xFFA40A, 0xFFA40E).
- 0x1A42A-0x1A597 (after `D_01A41A`): starts `movem.l d0-d3/a0,-(sp)`,
  has `jsr 0x28E`, `move.l d0,(0xC00004).l` and `rts`, then tables.
- `D_01B7F6`, `D_01B806`: `move.w (0xF006).w,d0 ... rts`.
- Smaller: `.byte 0x4E,0x75` (an `rts`) after `D_0048F6`'s table; 4
  bytes after `func_00D906`'s `rts`.

## Numbers and pointers

- 0x890C: `move.l #R_FFFFFF,(R_FF808C).w`, the immediate 0xFFFFFFFF
  ("every way open") taken for a RAM symbol.
- `D_005EEC` (velocities by direction): the third is written
  `.long func_000200`, the number 0x200.
- The other way round: `D_006578` (longs) has one entry as
  `.byte 0x00,0x00,0x65,0xAC`, the pointer `D_0065A2+10` (an empty
  list, `FF 00`).
- RAM addresses written as numbers: `func_00157A` adds `#0x988B` or
  `#0x987B` (sign-extended: 0xFF989C less 0x11 or 0x21, the cell up and
  left in a map 16 or 32 wide); `func_00168C` reads at `-0x6904`
  (0xFF96FC); `func_0016B0` has `lea (0xFFFF01A0).l` and
  `lea (0xFFFF0000).l`.
- `D_01B7AE` holds RAM addresses (0xFFFFAEBE, AEC8, AEC2, AEC6, AEC4)
  as `.byte`.

## Tables read through a code label

A table indexed from n is read at its address less n; the disassembly
spells that base as a label plus an offset, often a code label, and the
table itself has no `D_` label (or a wrong one):

| read as | base | the table |
|---|---|---|
| `func_004B26+0x8F` | 0x4BB5 | 0x4BCA, after the `rts`; frames 0x15-0x22 |
| `func_0065B6+0x7A` | 0x6630 | 0x66B0, kinds with 0x80 set |
| `func_005E50+0x18` | 0x5E68 | 0x5E6C-0x5E74, ways 1-3 (4-7 would read code) |
| `func_00C2F2+0x21` | 0xC313 | after `jmp (func_001B94).w` at `.L00C310` |
| `func_00CA1E+0x11` | 0xCA2F | the bytes after `func_00CA1E`, into `D_00CA33` |
| `func_00DFC2+0x1E` | 0xDFE0 | after the `rts` at 0xDFF6, kinds from 0x16 |
| `D_00EFB8-0x86`, `-0x85` | | sprite frames from 0x86 |
| `func_0106B2+0x1C` | 0x106CE | `D_0106D0`, 2-4 |
| `func_010718+0x1D` | 0x10735 | `D_010736`, 1-5 |
| `D_01082C` + count × 4 | | the longs at 0x10834, count 2-4 |
| `func_010C7C+0x43` | 0x10CBF | `D_010CC0` |
| `func_01179C+0xB7` | 0x11853 | index 0 reads the `rts` before it |
| `func_011A82+0x8` | 0x11A8A | after `func_011A82`'s `rts` |
| `func_011D98+0xC4` | 0x11E5C | object counts 2-5 |
| `D_011E99+0x6A` | | `D_011F04` - 1 |
| `func_0142B2+0x91` | 0x14343 | 0x1435E, animation steps 0x1B-0x1E |
| `func_014E3A+0x4E` | | 0x14E98, links × 2 from 0x10 |
| `func_015FAE+0x56` | | `D_016004`, a jump table |
| `loc_0165A2` + count × 2 | | y speeds after its `rts`, counts 1-6 |
| `func_01E6AC+0x1B` | | 00 40 80 C0 after the `rts` at 0x1E6C8 |

## Labels that are routines, routines that are labels

The translator makes a routine of every place reached as one (a call,
a resume after a yield, a jump table's entry), so some of its routines
are local labels: `.L001B60`, `loc_001BA4`, `.L007ED4` (`func_007E92`'s
table entry, `bra.w .L008090`), `.L0104AE` (in `func_010450`),
`.L01109A` (in `func_010CC6`), `loc_00D074` (a tail of `func_00CFF8`
and `func_00D07C`), 0x18008, 0x18078, 0x1808A, 0x1910A, 0x19140,
0x19200, 0x19BB4, 0x19C8A, 0x19F2A, 0x19F90, and the bare `rts` labels
`func_01C014`, `01C180`, `01C23A`, `01C41E`, `01C7F8`.  The other way:
`.L0050EE` is reached by `bra.w` only, `loc_009916` has no routine (so
`func_00C8C8` carries its body), `.L0115E8` has none either, and two
yields resume where the translation had none (0x174AE in
`func_01748E`, 0xE30A).

## The translator

- `r_004050` and `r_004088` gave back `a0 = 0`, where the 68000
  leaves a0 alone.
- `func_00EEF2`: `func_00EF16`'s family carries no N/Z, so the N
  `func_00EF28` sets was lost (2 calls in exit-5-3); the rewrite, which
  passes the registers through, matches the original.
- `func_0106B2`, `func_010718`: X after `addi.l` always clear (the sum
  compared with itself); harmless, as the offsets are positive.
- `func_007834`'s d0 isn't given back, though the 68000 changes it (no
  caller reads it).

## Writes to ROM

They do nothing; the rewrites keep them: `func_010450` clears 4 bytes
at 0x2C (the vector table); `func_013A04` does `subq.b #1,(0x2C).l`,
`.L013DB0` `clr.b (0x0).l`.  And two reads that look like a missing
`#`: 0x2754 `move.b (0x3).w,(0x13,a4)` and 0x28AC
`move.b (0x0).w,(0x13,a4)` read the initial stack pointer's bytes,
where the code beside them writes `#1` and `#2`.

## The game's bugs

Kept by the rewrites, as the port does what the original does:

- Flags a `move` overwrites: 0x3FC0/0x3FE8 (`andi.b #3` clears C, so
  the direction always turns round); `func_012A62` (the count clears
  at 0xFF wrapping, never at 5); `func_016256` (the `neg.b` never
  runs); 0x1DCE6 and 0x1E278 (`bcs` after a `move`: a charge along y
  never happens).
- Loops: `func_018712` makes one task where it means 5 (its `bcs`
  goes back past the counter); `func_00685A` searches for a free
  record without bound; `func_01CE6A` searches `D_01CEC6` without an
  end, into code; `func_017870` with a count of 0 loops 65536 times.
- Reads past a table: `func_007602` (`D_00762A`, 2 bytes, by byte 0x25
  / 8: above 16 into `func_00762C`); `func_006540` fills the hole with
  the entry one past the last; `func_0067C8` reads and clears 0xFFAC78
  when no record is found; `func_00D390` (only if its bit 3 stayed).
- Into the next or previous object: 0x5A0C packs 10 entries of 8 bytes
  in an object of 0x40 when bit 0 of 0xFF9540 is clear; `func_00ED9A`
  writes 0x16 bytes before its object; others read the neighbours on
  purpose (`(0x50,a4)`, `(-0x16,a4)`, `func_00725A` runs the previous).
- Word for byte, byte for word: `func_002CC0`'s clamp clears only the
  low byte (0x100, 0x200 come out); `func_01BAF6`'s tens are a word add,
  into the units' byte (dead code); 0x1E0BC compares x as a word, y as
  a byte; `func_002F70` and `func_00C93C` index by a word whose high
  byte the caller left.
- Registers: 0x3F70 indexes the y step by the x step just read;
  `func_01613C` loads d6/a6 where its siblings load d5/a5; `func_01914A`
  never sets the a0 `func_00AA00` takes its list from; `func_0138F8`
  makes `FRAME & 1` in d0 and indexes by d1; 0x14B80 lets `func_014932`
  branch on its caller's Z (the chain turns only one way).
- Tasks not made: many callers of `func_001222` (`func_0065B6`,
  `func_007674`, `func_00C054`, `func_00C766`, `func_011CCA`,
  `func_01262C`, `func_013AD8`, `func_0166D0`, `func_016D90`,
  `func_016EC4`, `func_016F74`), `func_001456` (`func_013508`) and
  `func_000796` (`func_016726`) never test the C that says it failed;
  0x58F0 counts a failed task twice.
- Tests for nothing: `func_011F86`, `func_0184DA` and `func_00E076`
  branch to the same place either way; `func_0112BC` always clears C,
  so 0x11150's refusal (sound 0x31) never runs; `func_00812A` never
  tests `func_008176`'s C.
- `func_0084F6` and `func_0084FE` are the same routine (a VRAM fill
  from 0xE000, 0x1FFF long).
- RAM shared by unrelated uses: 0xFFA3FE is both the random state and
  the count of tasks made; 0xFF80C4-0xFF80D0 are arguments, counts,
  angles and pointers by turns; 0xFF955C is both a "picked" flag and
  the map's first byte.
