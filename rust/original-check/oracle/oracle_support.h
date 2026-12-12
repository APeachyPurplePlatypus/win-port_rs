/* oracle_support.h -- what every group of oracle runners shares.
 *
 * The oracle is a 32-bit program built from the original routines' own source files. A runner
 * reads fixed-size cases from standard input and answers each with a fixed number of bytes;
 * the Rust tests in this crate write the cases and compare the answers with the port's.
 *
 * A group is one file in groups/ with a list beside it (NAME.routines) of the original
 * routines it needs. It defines its runners and exports them as NAME_runners and
 * NAME_runner_count; the build script finds every group and links them all. An original
 * routine that only a C++ compiler builds, because it reaches into the base of a window
 * object, is listed in NAME.cxx_routines instead; a runner calls it as it calls any other.
 *
 * The groups in groups/ stand in for routines of the drawing library, so the drawing
 * library's own groups, in drawing_groups/, are built into a second oracle program.
 *
 * `int` is 32 bits here and was 16 in the 1995 program. Cases must keep every intermediate
 * value inside 16 bits, where the two agree.
 *
 * The game's globals come from the C port's generated src/gen/globals.c. A global that the
 * original defines inside a routine's own file, or a routine that a runner's routines call
 * and that the oracle does not link, is defined in the group that needs it, marked
 * __attribute__((weak)) so that two groups may each bring one.
 *
 * colonization.h declares the C runtime its own way, so oracle code uses the compiler's
 * built-ins and the helpers below instead of <stdio.h> and <string.h>.
 */
#ifndef ORACLE_SUPPORT_H
#define ORACLE_SUPPORT_H

#include "port/types.h"
#include "colonization.h"
#include "records.h"

#define EUROPEAN_NATION_COUNT 4

struct oracle_runner {
    const char *routine;
    void (*run_cases)(void);
};

/* One group's runners, as the build script's generated table lists them. */
struct oracle_group {
    const struct oracle_runner *runners;
    const unsigned *runner_count;
};

/* Reads exactly `count` bytes of the next case; 0 when the cases have run out. */
int read_exactly(void *buffer, unsigned long count);
void write_exactly(const void *buffer, unsigned long count);
void write_i16(int value);
/* One byte: 1 when `value` is non-zero, else 0. */
void write_truth(int value);

/* Tables that runners only read are filled so that every byte depends on its position; the
 * Rust tests fill theirs the same way (original-check's `pattern_byte`). */
#define UNIT_PATTERN_SALT 7
#define NATION_PATTERN_SALT 101
#define TRIBE_PATTERN_SALT 53
void fill_with_pattern(void *table, unsigned long byte_count, unsigned salt);
/* Fills the unit, nation and tribe tables with their patterns. */
void fill_read_only_tables(void);

/* What the stand-ins for the host record and report (host_stubs.c). */
extern unsigned char messages_shown;
extern i16 last_message_argument;
/* The stand-in for locking a block of memory gives the block a group has put here under
 * the handle's number, and counts how often it was asked. Handle 0 is no block. Each group
 * keeps to its own handles: map_planes 1 to 4, heap 5, text 6, text_reader 7, game_data 8. */
#define MEMORY_HANDLE_COUNT 16
extern void *memory_by_handle[MEMORY_HANDLE_COUNT];
extern unsigned char memory_locks_asked;
extern long ticks_to_report;
extern long ticks_step;
extern unsigned long generator_state;
void write_generator_state(void);

#endif
