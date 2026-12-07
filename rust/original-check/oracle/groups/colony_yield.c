/* colony_yield.c -- oracle runners for what a colony's people make.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define BUILDING_COUNT 42
#define BUILDING_JOB_COUNT 19
#define LAST_TRIBE 7
#define GOOD_NOT_ASKED_FOR 0x5555

struct building_facts {
    signed char greater_building;
    signed char upkeep;
};

struct yield_case {
    Colony colony;
    unsigned char nation_flags;
    unsigned char father_bits[4];
    signed char control;
    unsigned char difficulty;
    TribeName last_tribe_words;
    struct building_facts buildings[BUILDING_COUNT];
    signed char building_of_job[BUILDING_JOB_COUNT];
    i16 colonist;
    i16 is_good_asked_for;
} __attribute__((packed));

/* The first colony record is current; its nation must be a European power.
 * case: a struct yield_case: the colony record; its nation's flags, founding fathers and
 *       control; the difficulty; the last tribe's words; for each building the building it
 *       is built up into and its upkeep; the building of each job; the colonist; whether
 *       to ask for the good
 * answer: the amount, then the good or GOOD_NOT_ASKED_FOR (16-bit each) */
static void run_compute_colonist_yield_cases(void)
{
    struct yield_case yield_case;
    Nation *owner;
    int good;
    int index;

    while (read_exactly(&yield_case, sizeof yield_case)) {
        g_colonies[0] = yield_case.colony;
        g_cur_colony_rec = &g_colonies[0];
        g_cur_colony_idx = 0;
        owner = &g_nations[yield_case.colony.nation];
        owner->flags = yield_case.nation_flags;
        __builtin_memcpy(owner->father_bits, yield_case.father_bits, sizeof owner->father_bits);
        g_nation_text[yield_case.colony.nation].control = yield_case.control;
        g_game.difficulty = yield_case.difficulty;
        g_tribe[LAST_TRIBE] = yield_case.last_tribe_words;
        for (index = 0; index < BUILDING_COUNT; index++) {
            g_buildings[index].next_level = yield_case.buildings[index].greater_building;
            g_buildings[index].upkeep = yield_case.buildings[index].upkeep;
        }
        for (index = 0; index < BUILDING_JOB_COUNT; index++)
            g_building_of_job[index] = yield_case.building_of_job[index];
        good = GOOD_NOT_ASKED_FOR;
        write_i16(compute_colonist_yield(yield_case.colonist,
                                         yield_case.is_good_asked_for ? &good : 0));
        write_i16(good);
    }
}

const struct oracle_runner colony_yield_runners[] = {
    { "compute_colonist_yield", run_compute_colonist_yield_cases },
};
const unsigned colony_yield_runner_count =
    sizeof colony_yield_runners / sizeof colony_yield_runners[0];
