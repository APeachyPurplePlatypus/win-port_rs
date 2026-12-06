/* unit.c -- oracle runners for the routines that change one unit record.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define UNIT_UNDER_TEST 0

/* case: unit record, control byte of each European nation
 * answer: unit record, messages shown, last message argument */
static void run_use_tools_cases(void)
{
    signed char controls[EUROPEAN_NATION_COUNT];
    int nation;

    while (read_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit)) && read_exactly(controls, sizeof controls)) {
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_text[nation].control = controls[nation];
        messages_shown = 0;
        last_message_argument = 0;
        use_tools(UNIT_UNDER_TEST);
        write_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit));
        write_exactly(&messages_shown, sizeof messages_shown);
        write_exactly(&last_message_argument, sizeof last_message_argument);
    }
}

/* case: unit record, new owner (16-bit)
 * answer: unit record */
static void run_set_owner_cases(void)
{
    i16 owner;

    while (read_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit)) && read_exactly(&owner, sizeof owner)) {
        set_owner(UNIT_UNDER_TEST, owner);
        write_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit));
    }
}

const struct oracle_runner unit_runners[] = {
    { "use_tools", run_use_tools_cases },
    { "set_owner", run_set_owner_cases },
};
const unsigned unit_runner_count = sizeof unit_runners / sizeof unit_runners[0];
