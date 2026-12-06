/* table_readers.c -- oracle runners for the routines that read one value out of a table.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The next five read the pattern-filled tables.
 * case: the routine's two arguments (16-bit each)
 * answer: has_father one byte of truth; the others their result (16-bit) */
static void run_has_father_cases(void)
{
    i16 arguments[2];

    fill_read_only_tables();
    while (read_exactly(arguments, sizeof arguments))
        write_truth(has_father(arguments[0], arguments[1]));
}

static void run_two_argument_reader_cases(int (*read_table)(int, int))
{
    i16 arguments[2];

    fill_read_only_tables();
    while (read_exactly(arguments, sizeof arguments))
        write_i16(read_table(arguments[0], arguments[1]));
}

static void run_get_treaty_cases(void) { run_two_argument_reader_cases(get_treaty); }
static void run_pissed_cases(void) { run_two_argument_reader_cases(pissed); }
static void run_get_cargo_cases(void) { run_two_argument_reader_cases(get_cargo); }
static void run_get_cargo_amount_cases(void) { run_two_argument_reader_cases(get_cargo_amount); }

/* case: an anger figure (16-bit)
 * answer: its level (16-bit) */
static void run_piss_factor_cases(void)
{
    i16 anger;

    while (read_exactly(&anger, sizeof anger))
        write_i16(piss_factor(anger));
}

const struct oracle_runner table_readers_runners[] = {
    { "has_father", run_has_father_cases },
    { "get_treaty", run_get_treaty_cases },
    { "pissed", run_pissed_cases },
    { "get_cargo", run_get_cargo_cases },
    { "get_cargo_amount", run_get_cargo_amount_cases },
    { "piss_factor", run_piss_factor_cases },
};
const unsigned table_readers_runner_count = sizeof table_readers_runners / sizeof table_readers_runners[0];
