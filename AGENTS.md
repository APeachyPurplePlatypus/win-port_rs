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
- `rust/`: the Rust port, a Cargo workspace.
  - `rust/rules`: the game rules. No dependencies, no operating-system calls.
  - `rust/host`: the original's drawing library and pixel routines (`src/gfx`, `src/asm`),
    ported. It depends on `rust/rules` alone and makes no operating-system calls.
  - `rust/original-check`: runs ported routines beside the original C routines and compares
    the results (rule 9).
  - `rust/port-plan`: `port_plan.py` and the call graph it writes: which original routine
    depends on which, what is ported, and what is ready to port next.

## Rules

1. **Port the behaviour exactly; write it legibly.** Every original routine has one public
   Rust function with the original's name in snake case, so the two can be found from each
   other. Its results, side effects, calls to the host and use of random numbers match the
   original for every input. Inside that, follow "Code standard" below: the Rust does not
   have to look like the C.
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
5. **Out-of-range reads and writes need a recorded decision.** Many original routines index
   past the field or the record they name. Inside a table that is reproduced exactly: records
   are held as their bytes, and `record::table_byte` reads by byte position within the whole
   table, as the original's pointer arithmetic does. A read that would leave the table stops
   with a message naming the routine, until someone shows the original really does it; then
   either reproduce the result (the globals' layout is in `import/layout.json` and
   `import/addresses.json`) or substitute a fixed value, and say which in the bug's entry.
   Never wrap such a read in `unsafe` to make it compile.
6. **The unit table keeps its bytes.** Several original behaviours depend on a deleted unit's
   record staying in memory past the live count (entries A1, A2, B1). The table is a fixed
   array of records, and the count is in the game header, as in the original. Never a `Vec`
   that drops what it removes.
7. **Random numbers are part of the behaviour.** Port the generator and every reseed where the
   original has it. The same seed and the same inputs must give the same game.
8. **Game state is one value.** The original's globals become fields of a state struct that is
   passed in. No `static mut`. No game rule may call the operating system, read the clock or
   touch a window; those go through the host layer.
9. **Every ported routine is checked against the original routine.** `rust/original-check`
   builds the original C files into a 32-bit program (the oracle), feeds it and the Rust
   function the same cases, and compares every byte of the result. The oracle is made of
   groups: `oracle/groups/NAME.c` holds the runners for some routines and
   `oracle/groups/NAME.routines` lists the original routines to link for it. Add a group, or
   add to one, and write cases that cover every value the routine tells apart, exhaustively
   where the input is small. `oracle/oracle_support.h` says what a group may rely on. Break the port on purpose
   once to see the check fail. A routine without such a check is "written", not "ported".
   The oracle needs a C compiler that can build 32-bit programs (`cc -m32`, or `CC`), and for
   the routines listed in a group's `NAME.cxx_routines` a C++ compiler that can (`c++ -m32`, or
   `CXX`), so the checks run on Linux and Windows; the Rust code itself builds everywhere.
   **The oracle's `int` is 32 bits; the 1995 program's was 16.** The two agree only while
   every intermediate value fits 16 bits, so write cases that stay inside that range, say in
   the test which values were left out and why, and port the arithmetic at 16 bits (rule 2).
   Where they would disagree, the 16-bit behaviour is the specification, not the oracle.
10. **Claims need command output.** "Compiles", "passes its check", "runs" and "matches the
    original over a recorded game" are four different claims. State which one, and show the
    command and its result.
11. **Never commit game files**: no executables, data files, disc images, saved games,
    recordings or extracted art. Tests that need them read them from a path given at run time.
12. **Ask a person** about licensing, anything that needs visual or aesthetic judgement, and
    anything that would change an entry of "Decisions made" below. Do not ask about what a
    test can answer.

## Order of work

1. Records and globals: each record of `include/gen/colonization.h` as a Rust type that holds
   the record's bytes and gives its fields names through accessors, and the `Game` value that
   holds them all. A field gets an accessor when a ported routine first needs it, at the
   offset and width the generated header gives; measure the offset, do not count it by hand.
2. Leaf routines of the rules (those that call nothing, or only other ported routines), each
   with its check against the C routine.
3. Upwards through the call graph until a full turn runs without a window.
4. Saved games: load an original save, save it again, compare byte for byte (apart from B26).
5. The host: window, drawing, sound, input.
6. A whole recorded game compared with the original at every turn boundary. That comparison,
   passing, is v1.0.

Within steps 2 and 3, `python3 rust/port-plan/port_plan.py ready` lists the routines whose
dependencies are all ported, the ones most other routines wait on first, each with what it
needs from the host layer. Port from the top of that list. A routine counts as ported when
`rust/rules` has a public function of its name in snake case (`ColonistIcon` is
`colonist_icon`), so the list updates itself.

Small commits, one routine or one closely tied group each.

### Working in parallel

Several batches can be ported at once, each on its own branch, when they are given routines
that do not depend on each other (the call graph shows which). To keep batches from touching
the same lines:

- A batch has a name. Its oracle runners go in `oracle/groups/NAME.c` with `NAME.routines`,
  and its tests in `rust/original-check/tests/NAME_routines.rs`. Those files are its own.
- Its Rust code goes in new modules of `rust/rules` where it can. Adding a `pub mod` line to
  `lib.rs`, an accessor to an existing record, or a field to `Game` is expected; keep such
  edits to single added lines, in alphabetical or offset order, so they merge cleanly.
- A stand-in for a host call, or a global the oracle lacks, goes in the batch's own group
  file marked `__attribute__((weak))`, not in the shared oracle files.
- A batch does not rename, move or reformat anything it was not given.

## Decisions made

- **Platforms.** v1.0 runs on Windows, macOS and Linux. Use only libraries that support all
  three, and nothing platform-specific outside the host layer.
- **Data files.** The program reads the original game's own data files, as the original does.
  No converter and no repackaged assets for now.
- **Features.** v1.0 has exactly the features of the decompiled 1995 game. The C port's
  additions (water colour cycling, paced unit slides, its bug fixes) are not part of v1.0.
- **Engine.** No engine. The host layer uses small libraries that work on all three
  platforms: `minifb` for the window, the drawing and the input, and `rodio` for sound once
  the game first needs it. Bevy was set aside because it runs the main loop itself, where
  the game draws its own palette image and waits inside its own message boxes.
  `rust/rules` never depends on them.

## Licence

Everything under `rust/` is licensed under the GNU General Public License, version 3
(`rust/LICENSE`). The C reconstruction under `src/` and `include/` is not covered by it: it
describes a commercial game and is here as the specification. Do not copy C source text into
`rust/` beyond what a comparison needs to compile, and do not add a licence to the C tree.

## Code standard

The code must be understandable with every comment deleted. Work in this order.

1. **Structure.** A function does one thing; a module has one job that fits in a sentence.
   Decisions (calculating, deciding) are kept apart from actions (files, window, sound).
   Dependencies are passed in. Shallow nesting, early returns. No logic written twice. Nothing
   built for a need that is not there yet.
2. **Names.** Functions are verbs that state the outcome, variables are nouns that say what
   they hold, booleans read as questions. No abbreviations to decode. Every number or string
   with a meaning is a named constant. The same word for the same thing everywhere. The
   original's routine name is kept on the public function (rule 1); helpers under it are named
   for what they do.
3. **The no-comment test.** Reread with comments stripped. If a reader would have to stop and
   work something out, rename, extract or restructure. Do not fix it with a comment.
4. **Comments, only then.** Why, not what: a rule of the game, a constraint from outside the
   code, a warning. `BUG(1995)` comments (rule 4) belong here. A short doc comment on each
   public item. No commented-out code, no banners, no change notes.

Errors fail loudly and say which value was wrong. Configuration lives in one named place.
`cargo fmt` and `cargo clippy --all-targets` are clean before a commit. The `rust` workflow
runs both, the tests and the comparison with the original on every pull request, and builds
the rules on Windows and macOS.

## Publishing

Commits, issues, pull requests and comments from this repository contain no personal
information, no names of people, no paths from anyone's machine, and nothing about the tools
or process used to produce the work. Refer to code by routine name or repository path.
Describe what changed and how it was checked, nothing else.
