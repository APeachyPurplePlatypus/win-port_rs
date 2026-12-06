/* colony_work.c -- oracle runners for the routines about a colony's buildings, what
 * construction costs, how far colonists have been taught, a trade stop's orders and where
 * ships in transit are drawn.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define PATTERNED_COLONY_COUNT 4
#define COLONY_WORK_PATTERN_SALT 71
#define BUILDING_COUNT 42
#define BUILDING_PATTERN_SALT 73
#define UNIT_TYPE_COUNT 24
#define UNIT_TYPE_COST_PATTERN_SALT 79

static void fill_patterned_colonies(void)
{
    fill_with_pattern(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony),
                      COLONY_WORK_PATTERN_SALT);
}

/* The first PATTERNED_COLONY_COUNT colony records hold their pattern.
 * case: the colony, the building (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_colony_has_building_cases(void)
{
    i16 arguments[2];

    fill_patterned_colonies();
    while (read_exactly(arguments, sizeof arguments))
        write_i16(colony_has_building(arguments[0], arguments[1]));
}

/* The building and unit-type tables hold their patterns, apart from the hammers byte of
 * the unit types, which a case sets.
 * case: the construction item, the hammers byte every unit type holds (16-bit each)
 * answer: the hammers, the tools, and the hammers again from a call that leaves the tools
 *         pointer out (16-bit each) */
static void run_get_production_cost_cases(void)
{
    i16 arguments[2];
    int tools;
    int type;

    fill_with_pattern(g_buildings, BUILDING_COUNT * sizeof(BuildingRec), BUILDING_PATTERN_SALT);
    fill_with_pattern(g_unit_types, UNIT_TYPE_COUNT * sizeof(UnitType),
                      UNIT_TYPE_COST_PATTERN_SALT);
    while (read_exactly(arguments, sizeof arguments)) {
        for (type = 0; type < UNIT_TYPE_COUNT; type++)
            g_unit_types[type].hammers = (unsigned char)arguments[1];
        write_i16(get_production_cost(arguments[0], &tools));
        write_i16(tools);
        write_i16(get_production_cost(arguments[0], 0));
    }
}

/* Before each case the first PATTERNED_COLONY_COUNT colony records hold their pattern.
 * case: the colony record to make current, the byte its population holds, the colonist
 *       (16-bit each)
 * answer: the progress (16-bit) */
static void run_get_progress_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_colonies();
        g_cur_colony_rec = &g_colonies[arguments[0]];
        g_cur_colony_rec->pop = (signed char)arguments[1];
        write_i16(get_progress(arguments[2]));
    }
}

/* Before each case the first PATTERNED_COLONY_COUNT colony records hold their pattern.
 * case: the colony record to make current, the byte its population holds, the colonist, the
 *       progress (16-bit each)
 * answer: every byte of the first PATTERNED_COLONY_COUNT colony records */
static void run_set_progress_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_colonies();
        g_cur_colony_rec = &g_colonies[arguments[0]];
        g_cur_colony_rec->pop = (signed char)arguments[1];
        set_progress(arguments[2], arguments[3]);
        write_exactly(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony));
    }
}

/* case: the route and the stop to make current, the byte the stop's order counts hold, the
 *       routine's argument (16-bit each)
 * answer: the count (16-bit) */
static void run_get_num_orders_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        g_cur_route_stop->rest[0] = (char)arguments[2];
        write_i16(get_num_orders(arguments[3]));
    }
}

/* case: one byte, which nothing reads
 * answer: the routine's result (16-bit) */
static void run_map_check_cases(void)
{
    unsigned char unused;

    while (read_exactly(&unused, sizeof unused))
        write_i16(map_check());
}

/* reset_colony takes nothing and changes nothing, so all this shows is that it returns.
 * case: one byte
 * answer: the same byte, written after the call */
static void run_reset_colony_cases(void)
{
    unsigned char marker;

    while (read_exactly(&marker, sizeof marker)) {
        reset_colony();
        write_exactly(&marker, sizeof marker);
    }
}

#define TRANSIT_RESULT_COUNT 5
#define NOT_SET 0x5a5a

/* Before each case every result holds NOT_SET.
 * case: the ship's number, where the lane starts, how many quarter-size ships fit, the
 *       extra gap between full-size ships (16-bit each)
 * answer: the tier, the x, the sprite, the width, the size (16-bit each) */
static void run_get_transit_loc_cases(void)
{
    i16 arguments[4];
    int results[TRANSIT_RESULT_COUNT];
    int index;

    while (read_exactly(arguments, sizeof arguments)) {
        for (index = 0; index < TRANSIT_RESULT_COUNT; index++)
            results[index] = NOT_SET;
        get_transit_loc(arguments[0], arguments[1], arguments[2], arguments[3], &results[0],
                        &results[1], &results[2], &results[3], &results[4]);
        for (index = 0; index < TRANSIT_RESULT_COUNT; index++)
            write_i16(results[index]);
    }
}

const struct oracle_runner colony_work_runners[] = {
    { "colony_has_building", run_colony_has_building_cases },
    { "get_production_cost", run_get_production_cost_cases },
    { "get_progress", run_get_progress_cases },
    { "set_progress", run_set_progress_cases },
    { "get_num_orders", run_get_num_orders_cases },
    { "map_check", run_map_check_cases },
    { "reset_colony", run_reset_colony_cases },
    { "get_transit_loc", run_get_transit_loc_cases },
};
const unsigned colony_work_runner_count = sizeof colony_work_runners / sizeof colony_work_runners[0];
