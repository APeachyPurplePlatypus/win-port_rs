# AGENTS.md

Instructions for any coding agent working in this repository. `CLAUDE.md` points here.

## The goal

Port *Colonization for Windows* (1995) to Rust.

**v1.0 is a Rust program that plays exactly like the patched 1995 game: same rules, same
computer players, same saved games, same bugs.** "Bug-free" for v1.0 means the port adds no
bugs of its own. It does not mean the original's bugs are gone.

The original's bugs are fixed after v1.0, not before. They are recorded in
[docs/original-bugs.md](docs/original-bugs.md) and tracked in issue #2.

## What is in this repository

- `src/game`, `src/gfx`, `src/platform`, `include/`: the C reconstruction of the original
  program, about 3,200 routines, one per file. It compiles to the bytes of the 1995 executable,
  so it says exactly what the game does. Each file's header comment explains the routine and
  marks anything the original got wrong (`SHIPPED BUG`, `SHIPPED SLIP`, `SHIPPED QUIRK`).
  **This is the specification. Read it; do not edit it.**
- `src/host`, `src/asm`: the C port's own platform layer (Win16 calls mapped to Win32). Useful
  for what the game expects from the system. Not a specification of game rules.
- `PORT:` comments in the C files mark where the C port changed an imported routine. For game
  rules, port the routine as it was before the `PORT:` edit unless the comment says the edit
  only repairs something a modern compiler broke.
- `docs/DEVELOPING.md`: how the C port is built and measured. `tools/`, `tests/`, `status/`
  belong to the C port.
- `rust/`: the Rust port. It does not exist yet; the first Rust change creates it as a Cargo
  workspace.

## Rules

1. **Port, do not improve.** One Rust function per original routine, with the original's name
   in snake case. Keep its order of operations, its integer widths and its side effects. Do not
   merge routines, reorder tests or simplify arithmetic until v1.0 is out.
2. **Integer widths are part of the behaviour.** The game's `int` is 16 bits, its `long` 32.
   Use the width the record or the routine uses (`u8`, `i8`, `i16`, `u16`, `i32`), and write
   every wrap and truncation out: `wrapping_add`, `wrapping_sub`, `as u8`. A debug-build
   overflow panic is a porting error, not a finding.
3. **Signed or unsigned is decided by the generated header**, `include/gen/colonization.h`,
   and by the casts in the routine. The top-level `include/colonization.h` disagrees with it in
   places and loses. When unsure, test: one suspected bug in this project turned out to be a
   signed byte read as unsigned.
4. **Original bugs are carried over on purpose.** Where a ported routine reproduces an entry
   of `docs/original-bugs.md`, put `// BUG(1995) <ID>: <one line>` above the code that
   reproduces it. A newly found bug gets an entry first, then the comment. Never fix one
   silently, and never fix one before v1.0.
5. **Out-of-range reads and writes need a recorded decision.** Rust will panic where the
   original read a neighbouring table. For each one, either reproduce the original result (the
   game's globals have a known layout: `import/layout.json`, `import/addresses.json`) or
   substitute a fixed value, and say which in the bug's entry. Never let it panic, and never
   wrap it in `unsafe` to make it compile.
6. **The unit table keeps its bytes.** Several original behaviours depend on a deleted unit's
   record staying in memory past the live count (entries A1, A2, B1). Model the table as a
   fixed array of records plus a count, not as a `Vec` that drops what it removes.
7. **Random numbers are part of the behaviour.** Port the generator and every reseed where the
   original has it. The same seed and the same inputs must give the same game.
8. **Game state is one value.** The original's globals become fields of a state struct that is
   passed in. No `static mut`. No game rule may call the operating system, read the clock or
   touch a window; those go through the host layer.
9. **Every ported routine is checked against the original routine.** Compile the C file
   natively (32-bit) with stubs for what it calls, run both with the same inputs, compare the
   whole state afterwards. The test on branch `fix/original-game-bugs` shows the C side of
   this. A routine without such a check is "written", not "ported".
10. **Claims need command output.** "Compiles", "passes its check", "runs" and "matches the
    original over a recorded game" are four different claims. State which one, and show the
    command and its result.
11. **Never commit game files**: no executables, data files, disc images, saved games,
    recordings or extracted art. Tests that need them read them from a path given at run time.
12. **Ask a person** about licensing, anything that needs visual or aesthetic judgement, and
    any item under "Open decisions" below. Do not ask about what a test can answer.

## Order of work

1. Records and globals: the structs of `include/gen/colonization.h` as Rust types with the same
   field order and widths, and the state struct.
2. Leaf routines of the rules (those that call nothing, or only other ported routines), each
   with its check against the C routine.
3. Upwards through the call graph until a full turn runs without a window.
4. Saved games: load an original save, save it again, compare byte for byte (apart from B26).
5. The host: window, drawing, sound, input.
6. A whole recorded game compared with the original at every turn boundary. That comparison,
   passing, is v1.0.

Take the cheapest open item of the current step. Small commits, one routine or one closely
tied group each.

## Open decisions

These are for a person. Do not settle them in passing:

- which crates provide the window, drawing and sound;
- whether the Rust program reads the original data files directly or through a converter;
- the supported platforms for v1.0;
- whether the C port's additions that change no game state (water colour cycling, paced unit
  slides) are carried into v1.0.

## Publishing

Commits, issues, pull requests and comments from this repository contain no personal
information, no names of people, no paths from anyone's machine, and nothing about the tools
or process used to produce the work. Refer to code by routine name or repository path.
Describe what changed and how it was checked, nothing else.
