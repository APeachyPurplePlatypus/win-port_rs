/* colony_facts.c -- oracle runners for the routines about a colony's storage and buildings,
 * a nation's gold, terrain kinds and trade routes.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define COLONY_PATTERN_SALT 149
#define BUILDING_COUNT 42
/* How many colony records a set_building case fills and reports. */
#define REPORTED_COLONY_COUNT 4

/* case: the colony record to make current, its warehouse level (16-bit each)
 * answer: the storage room (16-bit) */
static void run_get_warehouse_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_colony_rec = &g_colonies[arguments[0]];
        g_cur_colony_rec->warehouses = (unsigned char)arguments[1];
        write_i16(get_warehouse());
    }
}

/* The nation table holds its pattern apart from the gold a case sets.
 * case: the nation (16-bit), its gold (32-bit)
 * answer: the gold reported (32-bit) */
static void run_check_gold_cases(void)
{
    i16 nation;
    i32 gold;
    i32 reported;

    fill_read_only_tables();
    while (read_exactly(&nation, sizeof nation) && read_exactly(&gold, sizeof gold)) {
        g_nations[nation].gold = gold;
        reported = (i32)check_gold(nation);
        write_exactly(&reported, sizeof reported);
    }
}

/* case: the construction item (16-bit)
 * answer: its kind, its index (16-bit each) */
static void run_get_production_class_cases(void)
{
    i16 item;
    int index;

    while (read_exactly(&item, sizeof item)) {
        write_i16(get_production_class(item, &index));
        write_i16(index);
    }
}

/* Before each case the first REPORTED_COLONY_COUNT colony records hold their pattern.
 * case: the colony record to make current, the building, whether it is built (16-bit each)
 * answer: every byte of the first REPORTED_COLONY_COUNT colony records */
static void run_set_building_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_colonies, REPORTED_COLONY_COUNT * sizeof(Colony), COLONY_PATTERN_SALT);
        g_cur_colony_rec = &g_colonies[arguments[0]];
        set_building(arguments[1], arguments[2]);
        write_exactly(g_colonies, REPORTED_COLONY_COUNT * sizeof(Colony));
    }
}

/* case: the building, the byte its table entry holds (16-bit each)
 * answer: the job (16-bit) */
static void run_job_of_building_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_job_of_building[arguments[0]] = (signed char)arguments[1];
        write_i16(job_of_building(arguments[0]));
    }
}

#define NO_NATION (-1)
#define SIMON_BOLIVAR_BYTE 2
#define SIMON_BOLIVAR_BIT 0x04

/* Before each case no European power has a founding father.
 * case: the colony record to make current, the nation that owns it, the European power to
 *       give Simon Bolivar or NO_NATION (16-bit each), the colony's bells, the bells for
 *       full support (32-bit each)
 * answer: the percentage (16-bit) */
static void run_colony_rebel_cases(void)
{
    i16 arguments[3];
    i32 bells[2];
    int nation;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(bells, sizeof bells)) {
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            __builtin_memset(g_nations[nation].father_bits, 0, sizeof g_nations[nation].father_bits);
        if (arguments[2] != NO_NATION)
            g_nations[arguments[2]].father_bits[SIMON_BOLIVAR_BYTE] = SIMON_BOLIVAR_BIT;
        g_cur_colony_rec = &g_colonies[arguments[0]];
        g_cur_colony_rec->nation = (unsigned char)arguments[1];
        g_cur_colony_rec->bells = bells[0];
        g_cur_colony_rec->bells_cap = bells[1];
        write_i16(colony_rebel());
    }
}

/* case: the map mode, the terrain byte (16-bit each)
 * answer: the terrain kind (one byte) */
static void run_terrain_fix_2_cases(void)
{
    i16 arguments[2];
    char kind;

    while (read_exactly(arguments, sizeof arguments)) {
        g_map_mode = arguments[0];
        kind = terrain_fix_2(arguments[1]);
        write_exactly(&kind, sizeof kind);
    }
}

/* Positions are byte distances from the start of the route table, cut to 16 bits: the 1995
 * program's pointer arithmetic keeps no more. */
static void write_current_route(void)
{
    write_i16(g_cur_route);
    write_i16((int)((char *)g_cur_route_rec - (char *)g_routes));
}

static void write_current_stop(void)
{
    write_i16(g_route_stop);
    write_i16((int)((char *)g_cur_route_stop - (char *)g_routes));
}

/* case: the route asked for (16-bit)
 * answer: the number remembered, the position of its record (16-bit each) */
static void run_set_dest_cases(void)
{
    i16 asked_for;

    while (read_exactly(&asked_for, sizeof asked_for)) {
        set_dest(asked_for);
        write_current_route();
    }
}

/* Each case makes a route current, then a stop, then another route.
 * case: the first route, the stop, the second route (16-bit each)
 * answer: the route remembered and the position of its record, the stop remembered and the
 *         position of its entry (16-bit each) */
static void run_set_route_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        set_dest(arguments[2]);
        write_current_route();
        write_current_stop();
    }
}

/* case: the unit, the byte its record keeps the route in (16-bit each)
 * answer: the route (16-bit) */
static void run_get_unit_route_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_units[arguments[0]].spec = (char)arguments[1];
        write_i16(get_unit_route(arguments[0]));
    }
}

const struct oracle_runner colony_facts_runners[] = {
    { "get_warehouse", run_get_warehouse_cases },
    { "check_gold", run_check_gold_cases },
    { "get_production_class", run_get_production_class_cases },
    { "set_building", run_set_building_cases },
    { "job_of_building", run_job_of_building_cases },
    { "colony_rebel", run_colony_rebel_cases },
    { "terrain_fix_2", run_terrain_fix_2_cases },
    { "set_dest", run_set_dest_cases },
    { "set_route", run_set_route_cases },
    { "get_unit_route", run_get_unit_route_cases },
};
const unsigned colony_facts_runner_count = sizeof colony_facts_runners / sizeof colony_facts_runners[0];
