# Roadmap

The end state follows Bomberman 64 (`../Fuse64`) and Blast Corps
(`../DozerEncore`): every ROM rebuilds byte for byte from one source tree,
the ROM's assets are editable files that rebuild to the same bytes, and a
port plays the game on Linux, Windows, macOS and in the browser, with
**online multiplayer** over WebRTC, natively and in the browser alike
(docs/NETPLAY.md).

The difference from the N64 projects: Mega Bomberman is handwritten 68000
assembly, not compiled C. There is no compiler output to match, so the
"decompilation" is two things:

1. a **matching disassembly** that is complete and symbolic (every
   pointer a label, so the code can move), with names and documentation;
2. a **translation into Rust**, function by function, checked against the
   original running in an emulator, which becomes the port's game code.

The port is Rust, as in the VacationDestination and GadgetGenerator ports (winit,
wgpu, cpal, matchbox), not C: no part of the port has to compile to
anything in particular, and the netplay stack (matchbox and GGRS-style
rollback) is native Rust. The matching build stays Python tools plus GNU
as.

Versions: **us** is the working version; **eu** builds from the same
source with `.if`s, using us's names (docs/LAYOUT.md, "US and EU").

## Phase 0: scaffolding (done)

- Repo, `make setup` (GNU binutils 2.47 for `m68k-elf`, sha256-pinned,
  `tools/get_binutils.sh`), `mbm.<v>.sha1`.
- `tools/m68k.py`, a 68000 decoder that knows what gas can spell, and
  `tools/test_m68k.py`, its ROM-free test against gas (CI).

## Phase 1: matching disassembly (done)

`make extract && make VERSION=us` rebuilds each ROM from
`asm/`, sha1-checked, for us and eu. Code is found statically
(docs/LAYOUT.md, "Finding code"); what isn't found stays data.

## Phase 2: complete and symbolic

- **A runtime trace (done).** `tools/mdtrace` over Genesis Plus GX
  marks what runs and what is read; scripted inputs cover the intro,
  menus, battle mode with two and four pads, and every normal-game stage
  through the passwords (docs/LAYOUT.md, "Runtime traces"). The evidence
  is `code.<v>.txt`/`data.<v>.txt`, and the trace wins over speculation.
  The ending is covered with RAM writes in the script (`ending`); the
  continue and game-over screens come up in random play, and with RAM
  writes too every stage's exit, bonus stage and next card, every boss's
  defeat and the next area's intro (`exit-*`, the plans found by
  `tools/find_exits.py`), every item kind and Louie ability (`items`),
  every battle arena (`arena-*`), the clock running out, the final
  boss's forms left to themselves and EA's 4-Way Play. What still never
  runs is in docs/UNRUN.md (`tools/unrun.py`), the list to hunt down. A human
  playthrough recorded as a pad script would do, at the end (BizHawk's
  Mega Drive core is Genesis Plus GX too, so its `.bk2` input logs should
  play back in mdtrace).
- **Data words become symbols (started).** Long immediates used as
  addresses, pointer longs the traces read and the rest of their tables,
  table addresses used as displacements (docs/LAYOUT.md, "Pointers").
  Bytecode scripts are walked op by op (`func_015FAE`'s, so far), and
  tables of records by what the code does with each field (`D_00A04A`).
  Word pointers: none. No `movea.w` loads a ROM address and there are
  no offset tables (`move.w (tbl,pc,dn.w)` then `jmp`); the words
  `tools/find_abs.py` lists are numbers (`0x200`, `0x7000`, colours) or
  operands in dead code that is still bytes (after `D_00A83A`,
  `D_013838`, `D_01974E`: nothing marks where it starts). Still to do:
  the lists those records point at (0xA0AA's entries hold a long at odd
  offsets) and the data's own pointers (0x40000 on).
  RAM has a symbol file (done: `asm/ram.inc`, docs/LAYOUT.md
  "Pointers"), still at fixed addresses.
- **Objects.** Files cut at module boundaries rather than at long data,
  with `.s` per function where that helps.
- **SHIFT=1 (in place for the code).** Pads after each object and before
  most functions, recomputes the checksum, and `make shift-check` runs the
  shifted and the original ROM headless over every script in
  tools/inputs/, comparing screens and work RAM (docs/LAYOUT.md,
  "SHIFT"): us and eu pass. The data (0x40000 on) stays at its address
  for now; moving it too needs its formats (phase 3) and the Z80's bank
  pointers. `tools/find_abs.py` lists what may still be an address left
  as a number.
- **eu from us (done).** `tools/vermap.py` maps us to eu, eu takes us's
  names, and `asm/` is one source for both (`.if VERSION_EU` in three
  places). Comparing the versions through the map also tells numbers
  from pointers both ways (docs/LAYOUT.md, "US and EU").

## Phase 4: the game in Rust

- `tools/recomp/`: a mechanical 68000 → Rust translator, one Rust
  function per routine over a CPU state (`d`/`a` registers, flags, the
  68000's memory map), the way Blast Corps' `tools/recomp` handled Rare's
  handwritten code. It is checked by running each function both ways from
  the same states (the emulator's), comparing registers and memory.
- Then the translated code is rewritten as readable Rust, function by
  function, with typed game state in place of the raw RAM. The game's
  bugs (reads past a table into code, docs/LAYOUT.md "SHIFT") are fixed
  there, not reproduced, each one noted and allowed for in the
  differential tests. The
  differential tests stay as the arbiter, and the TAS (if one syncs) is
  the end-to-end test.
- No asm in the port: the 68000 code is all translated, and so is the
  Z80 sound driver (done: tools/zrecomp.py).

### Next: interfaces (under way: steps 1 to 3 done, step 4 begun)

The rewrite is done (docs/PORT.md, "Rewriting"): every routine is
readable Rust and nothing stays translated.  But each still has the
signature the translation gave it, registers in and a tuple of
registers and flags out (what tools/recomp made of it), so that it could
be checked call by call against the original while its callers were
translated.  1001 of the 1964 take the family's whole `Regs`; 322 carry
`#[allow(clippy::too_many_arguments, clippy::type_complexity)]`.  This
step gives each routine the interface of what it does, and the game's
state types over the RAM.

**Keeping the checks.**  rewrite_check calls a routine through
`call_by_address` with the original's registers and compares RAM and
the registers the callers read.  It was generated from the register
signatures; now (step 1) it is the routines' adapters, hand-kept in
`rewritten/`, each module's `adapter` at its end: the original's
registers to the new arguments, the new results back to the
registers the original leaves.  A routine whose interface changes
changes its adapter in the same commit, and stays checked call by call.
A routine folded into its callers loses its entry, and the check moves
up to them.  The scheduler check (`0005C0`) and port_check cover the
rest.

**The waits build** called the translation's routines from
`rewritten/waits/` under their register signatures, so it couldn't
follow the new interfaces.  It is retired (step 1): its checks passed
on every script to its end with no wait differing.  What it checked
is now checked less: port_check runs the exact build (the
translation), the scheduler check doesn't reach the interrupt, the
reset or the main loop's pass, and rewrite_check leaves out what can't
run on its own (`NOT_ALONE`, 23 routines).  Those run only in the
port's own run, which parts from the original's once timing matters.
The switch that makes the port spend the original's time (below) lets
port_check run the port too, to where its time parts.

**The port's time** (decided, done): in play the port spends none of
the original's waiting (the reset's checksum, some 80 frames; the LZ
decoding of the title's graphics, some 125; it is some 210 frames
ahead by the title), so the pad scripts, timed for the original, land
on other screens in it.  `megafuse --original-time`, for the checks
and scripted runs only, never in play, makes it spend that time
(docs/PORT.md, "Time"): every script now has the original's RAM to
frame 462 and from 870 to 1749 (between, the loads' frames differ),
and the same screens to 1747 (before: the RAM from frame 0, the
screens some 75 frames in).  At frame 1804 the intro's second scene's
pass catches a vertical blank the original misses by 0.07 frames, and
the frame count differs from there.  Past that would take the time of
the game's other code (the main loop's pass before and after a load,
the sprites), routine by routine.

**The steps,** each a commit that keeps every check passing (as in the
rewrite: an area at a time, up to three agents, the main thread
merging):

1. (Done.) The waits build goes (`make waits`, the `waits` feature,
   `check_wait` and the rehearsals, port_check's count of differing
   waits; the `w_` wrappers become plain calls, `rewritten/waits/`
   folded into `rewritten/`, `spend` gone).  The adapters:
   `call_by_address` is hand-kept per module (the exact build keeps a
   generated one over the translation); `rewritten.txt` is gone.
2. Flags: X, C, N and Z given back only where they mean something,
   and as what they mean.  For example `func_001222`'s C is "no task
   free", so it returns `Option` of the task.  A survey (the analysis
   followed to each flag's readers) found most of it removal: of 791
   flag results and 109 flag arguments, some 750 nothing reads (412 of
   415 X results, every X argument: the families take and give every
   flag, and the scheduler hands one task's X to the next unread).
   The X that reaches the angles is a result, not an argument:
   `func_0012B6`'s count wrapping past 0xFF, given back by
   `func_0012A0` and read only by `roxr.b #4` at 0x1E3F0.
   `routine_outputs` is per routine (done): what the callers that
   reach it read, rather than its family's whole set, so a member can
   drop a flag its callers don't read and stay checked (X is compared
   for none but the 21 members no traced site reaches; C for the pads,
   steps, slides and the cell routines).
   (Done, in four batches by address: below 0x1E00, to 0xBFFF, to
   0x15FFF, the rest.)  637 flag results and 101 flag arguments
   dropped; d2 went from 19 routines that only passed it to
   0x5A76's dead X.  What is left means something and says so: an
   `Option` (`func_000796`, `func_001456`, `func_007438`,
   `func_00D390`), a `Result` (`func_000404`, `func_0003E8`,
   `func_001222`, the `func_00192A` family, `func_00D57C`), an
   `Ordering` (`func_00182E`, `func_001840`), the value its readers
   test in place of an N or a Z (`func_004424`, `func_00BE40`,
   `func_016312`, `func_015F54`), or a named bool (blocked, falls,
   ended, near, timed_out, ...).  The two flags that crossed routines
   are values now: 0x12B6's wrap (above) and 0xBFE4's `left_out`,
   kept by 0x355E in `LEAVE_OUT`.  The adapters put back the C, Z and
   N the original leaves.  Still written into `Regs`: the count-down
   helpers' X and C (q_, t_ and m_count_down, read by some callers),
   members that pass `Regs` on to a routine that may read them
   (0x12CBC, s_throw), and 0x197DC (no traced call); they go with
   the families (step 4).  Left: 208 `too_many_arguments` and 59
   `type_complexity` allows, and 1001 routines on `Regs`.
3. Leaves to roots over the call graph: a routine's arguments and
   results named for what they are (a cell, an object, a task, a
   direction), registers it only passes through dropped, its callers
   changed with it.  Done when no `too_many_arguments` or
   `type_complexity` allow is left.
   (Done, in three batches by address: below 0x7000, to 0xFFFF, the
   rest, and a last pass over what waited on another batch's
   signatures.)  No such allow is left.  A routine takes what it
   reads and gives back what its callers read (routine_outputs): up
   to three values as they are, more as a named struct (`Slot`, an
   index and its record's address, for an object, a sprite record or
   a task; `Made`, what `func_001222` leaves; `Shown`, `Started`,
   `Counted`, `Walked` and the like), with a `put` where a caller on
   `Regs` takes them back into its registers.  Arguments no callee
   reads went, round by round up to the roots.  Routines on `Regs`
   went from 1011 to 1076: each new one hands the whole register
   file to a routine that dispatches through a table (`func_0094D8`'s
   COMMANDS, `func_010578`, the decoder's NEXT_BYTE, the families'
   calls through `func_0053A6`, `func_001C96`, `func_0005C0`, ...),
   or only on to one that does; they go with the families (step 4).
4. The families: each family's routines (an object's, a task's, a
   scene's) take a context of what that family uses (the object and
   its task, say) in place of `Regs`.  The pointers stay in RAM as the
   ROM addresses they are, since they are game state (netplay
   snapshots, the checks), and the dispatch maps an address to its
   routine.
5. Typed state: the RAM's named constants become views, an `Object` at
   its address with its fields, the task list, the map, the pads, with
   the bytes kept in RAM as storage, so the checks, the RAM hashes and
   netplay's snapshots stay as they are.

Then the game's bugs (docs/ODDITIES.md, "The game's bugs"): fixed in
the port, each one noted and allowed for in the checks (above).  They
are kept until the interfaces are done, so every step until then is
checked against the original exactly.

Done when `Regs` appears in `rewritten/` only in the adapters and the
families' dispatch, no clippy allow is left for a signature, and every
check passes as now (rewrite_check, the scheduler, port_check,
netplay).

## Phase 5: the port

A Cargo workspace like VacationDestination's: `crates/game` (the translated
game, no platform dependencies), `crates/md` (the Mega Drive hardware
the game drives: the VDP (planes A/B, window, sprites, per-line scroll and
HBlank effects, DMA), the YM2612 and SN76489, the pads and the Team Player
multitap), `crates/platform` (winit, wgpu, cpal), `crates/net`, and the
binary, `megafuse`. Linux, Windows, macOS and `wasm32-unknown-unknown`, built and
packaged by CI as in the other ports. The port is deterministic from
the start (docs/NETPLAY.md, "Requirements").

Enhancements stay switchable and off in compared runs: widescreen (more
of the arena), no sprite limits, and the like. No sprite limit is done
(docs/PORT.md, "The picture"): it only changes the VDP's drawing.
Widescreen can't be done that way: play is in H32 (256 pixels) on 64x64
planes, of which the game draws the columns it shows and leaves the rest
as earlier screens left them (menus, other arenas), so a wider picture
needs the game to draw more and keep the sprites it now leaves out: it
waits for the rewrite of the stage drawing and the objects' sprites.

The sound: the Z80 driver is translated (tools/zrecomp.py, docs/PORT.md
"Sound"), held to the original's Z80 timeline; the interpreter stays
for where a slice of the Z80's time ends inside a block. The YM2612 and
SN76489 models are close enough to the original's (tools/sound_check.py)
that it sounds right; checking them by ear and by the numbers waits
until the rest of the port is done.

## Phase 6: online multiplayer

docs/NETPLAY.md: rollback over WebRTC, native and in the browser, with players coming in
under way, works (its "Where it is").

## Last: assets

The data from `0x40000` on: compressed tiles (Hudson's compression,
to be identified), tilemaps and stage layouts, palettes, sprite mappings,
text, the Z80 sound driver and the music and sound effect data. Each gets
an extractor to editable files (PNG, YAML, ...) that must rebuild to the
same bytes, as `tools/assets.py` does in B64 and Blast Corps.

Moved to the end (it was phase 3): the port reads the data from the ROM
as it is, so nothing else waits on the formats. Phases 4-6 keep their
numbers.
