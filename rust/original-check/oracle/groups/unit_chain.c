/* unit_chain.c -- oracle runners for the routines that walk the units on one square.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define CHAINED_UNIT_COUNT 8

/* case: for each of the first CHAINED_UNIT_COUNT units its two links (16-bit each), then the
 *       unit to start from (16-bit)
 * answer: the routine's result (16-bit) */
static void run_unit_chain_cases(int (*walk_chain)(int))
{
    i16 links[CHAINED_UNIT_COUNT][2];
    i16 start;
    i16 found;
    int unit;

    while (read_exactly(links, sizeof links) && read_exactly(&start, sizeof start)) {
        for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
            g_units[unit].link = links[unit][0];
            g_units[unit].link2 = links[unit][1];
        }
        found = (i16)walk_chain(start);
        write_exactly(&found, sizeof found);
    }
}

static void run_next_unit_cases(void) { run_unit_chain_cases(next_unit); }
static void run_top_unit_cases(void) { run_unit_chain_cases(top_unit); }
static void run_bottom_unit_cases(void) { run_unit_chain_cases(bottom_unit); }

const struct oracle_runner unit_chain_runners[] = {
    { "next_unit", run_next_unit_cases },
    { "top_unit", run_top_unit_cases },
    { "bottom_unit", run_bottom_unit_cases },
};
const unsigned unit_chain_runner_count = sizeof unit_chain_runners / sizeof unit_chain_runners[0];
