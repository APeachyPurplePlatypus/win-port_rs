/* current.c -- oracle runners for the routines that choose the current colony, tribe, settlement and nation.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define LISTED_RECORD_COUNT 4

/* case: colony count, viewing nation (16-bit each), control byte of each European nation, the
 *       owner of each of the first LISTED_RECORD_COUNT colonies, the colony asked for (16-bit)
 * answer: the number remembered, the record chosen (16-bit each), whether it is the viewing
 *         player's, whether the grid marks are still flagged done (one byte each) */
static void run_set_colony_cases(void)
{
    i16 counts[2];
    signed char controls[EUROPEAN_NATION_COUNT];
    unsigned char owners[LISTED_RECORD_COUNT];
    i16 asked_for;
    int index;

    while (read_exactly(counts, sizeof counts) && read_exactly(controls, sizeof controls)
           && read_exactly(owners, sizeof owners) && read_exactly(&asked_for, sizeof asked_for)) {
        g_game.colony_count = counts[0];
        g_game.view_nation = counts[1];
        for (index = 0; index < EUROPEAN_NATION_COUNT; index++)
            g_nation_text[index].control = controls[index];
        for (index = 0; index < LISTED_RECORD_COUNT; index++)
            g_colonies[index].nation = owners[index];
        g_grid_marks_done = 1;
        set_colony(asked_for);
        write_i16(g_cur_colony_idx);
        write_i16((int)(g_cur_colony_rec - g_colonies));
        write_truth(g_cur_colony_is_players);
        write_truth(g_grid_marks_done);
    }
}

static void write_current_tribe(void)
{
    write_i16(g_cur_tribe);
    write_i16(g_cur_tribe_nation);
    write_i16((int)(g_cur_tribe_rec - g_tribes));
}

/* case: the tribe asked for (16-bit)
 * answer: the number remembered, the tribe's nation, the record chosen (16-bit each) */
static void run_set_tribe_cases(void)
{
    i16 asked_for;

    while (read_exactly(&asked_for, sizeof asked_for)) {
        set_tribe(asked_for);
        write_current_tribe();
    }
}

#define SETTLEMENT_CURRENT_BEFORE 3
#define TRIBE_CURRENT_BEFORE 5

/* Before each case settlement SETTLEMENT_CURRENT_BEFORE and tribe TRIBE_CURRENT_BEFORE are
 * current, so a call that changes nothing shows.
 * case: settlement count (16-bit), the owner of each of the first LISTED_RECORD_COUNT
 *       settlements, the settlement asked for (16-bit)
 * answer: the number remembered, the settlement record chosen (16-bit each), then the current
 *         tribe as run_set_tribe_cases writes it */
static void run_set_village_cases(void)
{
    i16 settlement_count;
    unsigned char owners[LISTED_RECORD_COUNT];
    i16 asked_for;
    int index;

    while (read_exactly(&settlement_count, sizeof settlement_count) && read_exactly(owners, sizeof owners)
           && read_exactly(&asked_for, sizeof asked_for)) {
        g_game.settlement_count = settlement_count;
        for (index = 0; index < LISTED_RECORD_COUNT; index++)
            g_settlements[index].owner = owners[index];
        g_cur_settlement_rec = &g_settlements[SETTLEMENT_CURRENT_BEFORE];
        set_tribe(TRIBE_CURRENT_BEFORE);
        set_village(asked_for);
        write_i16(g_cur_settlement);
        write_i16((int)(g_cur_settlement_rec - g_settlements));
        write_current_tribe();
    }
}

/* case: the European nation to make current, its boycotted-goods word, the goods (16-bit each)
 * answer: the nation remembered (16-bit), whether the goods is boycotted (one byte) */
static void run_boycott_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        g_nations[arguments[0]].boycott = arguments[1];
        set_europe(arguments[0]);
        write_i16(g_cur_nation);
        write_truth(boycott(arguments[2]));
    }
}

const struct oracle_runner current_runners[] = {
    { "set_colony", run_set_colony_cases },
    { "set_tribe", run_set_tribe_cases },
    { "set_village", run_set_village_cases },
    { "boycott", run_boycott_cases },
};
const unsigned current_runner_count = sizeof current_runners / sizeof current_runners[0];
