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

#define UNIT_TYPE_COUNT 24
#define UNIT_TYPE_JOB_PATTERN_SALT 211

/* The job of each unit type holds its pattern, which makes some types colonists and others
 * not.
 * case: for each of the first CHAINED_UNIT_COUNT units the unit below it and its type
 *       (16-bit each), then the top unit of the colony's square and the colonist asked for
 *       (16-bit each)
 * answer: the unit found (16-bit) */
static void run_nth_unit_with_job_cases(void)
{
    i16 units[CHAINED_UNIT_COUNT][2];
    i16 arguments[2];
    int unit;

    fill_with_pattern(g_unit_type_class, UNIT_TYPE_COUNT, UNIT_TYPE_JOB_PATTERN_SALT);
    while (read_exactly(units, sizeof units) && read_exactly(arguments, sizeof arguments)) {
        for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
            g_units[unit].link2 = units[unit][0];
            g_units[unit].type = (unsigned char)units[unit][1];
        }
        g_tile_first_unit = arguments[0];
        write_i16(nth_unit_with_job(arguments[1]));
    }
}

static void run_unit_chain_count_cases(void) { run_unit_chain_cases(unit_chain_count); }
static void run_place_in_stack_cases(void) { run_unit_chain_cases(place_in_stack); }

struct kinds_case {
    i16 links[CHAINED_UNIT_COUNT][2];
    unsigned char kinds[CHAINED_UNIT_COUNT];
    i16 start;
    i16 wanted;
} __attribute__((packed));

static int read_kinds_case(struct kinds_case *stacks)
{
    int unit;

    if (!read_exactly(stacks, sizeof *stacks))
        return 0;
    for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
        g_units[unit].link = stacks->links[unit][0];
        g_units[unit].link2 = stacks->links[unit][1];
        g_units[unit].type = stacks->kinds[unit];
    }
    return 1;
}

/* case: for each of the first CHAINED_UNIT_COUNT units its two links (16-bit each), then
 *       the type of each (one byte each), the unit to start from and the type to count
 *       (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_count_units_of_type_cases(void)
{
    struct kinds_case stacks;

    while (read_kinds_case(&stacks))
        write_i16(count_units_of_type(stacks.start, (unsigned char)stacks.wanted));
}

/* case: as for count_units_of_type, with which unit from the top in place of the type
 * answer: the routine's result (16-bit) */
static void run_nth_in_chain_cases(void)
{
    struct kinds_case stacks;

    while (read_kinds_case(&stacks))
        write_i16(nth_in_chain(stacks.start, stacks.wanted));
}

/* case: for each of the first CHAINED_UNIT_COUNT units its two links, then the two units
 *       (16-bit each)
 * answer: the two links of each of those units (16-bit each) */
static void run_unit_swap_links_cases(void)
{
    i16 links[CHAINED_UNIT_COUNT][2];
    i16 swapped[2];
    int unit;

    while (read_exactly(links, sizeof links) && read_exactly(swapped, sizeof swapped)) {
        for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
            g_units[unit].link = links[unit][0];
            g_units[unit].link2 = links[unit][1];
        }
        unit_swap_links(swapped[0], swapped[1]);
        for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
            write_i16(g_units[unit].link);
            write_i16(g_units[unit].link2);
        }
    }
}

const struct oracle_runner unit_chain_runners[] = {
    { "unit_swap_links", run_unit_swap_links_cases },
    { "unit_chain_count", run_unit_chain_count_cases },
    { "place_in_stack", run_place_in_stack_cases },
    { "count_units_of_type", run_count_units_of_type_cases },
    { "nth_in_chain", run_nth_in_chain_cases },
    { "next_unit", run_next_unit_cases },
    { "top_unit", run_top_unit_cases },
    { "bottom_unit", run_bottom_unit_cases },
    { "nth_unit_with_job", run_nth_unit_with_job_cases },
};
const unsigned unit_chain_runner_count = sizeof unit_chain_runners / sizeof unit_chain_runners[0];
