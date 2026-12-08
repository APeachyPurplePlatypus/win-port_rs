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

#define STOCKED_GOODS_COUNT 16

/* Before each case the colony makes none of any goods but the one the case names.
 * case: the colony record to make current, its warehouse level, the goods, whether to ask
 *       for them, the colony's stock of them, how much of them it makes, and the goods it
 *       asks for beforehand (16-bit each)
 * answer: the goods it asks for afterwards (one signed byte) */
static void run_ask_for_cargo_cases(void)
{
    i16 arguments[7];

    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_colony_rec = &g_colonies[arguments[0]];
        g_cur_colony_rec->warehouses = (unsigned char)arguments[1];
        g_cur_colony_rec->stock[arguments[2]] = arguments[4];
        __builtin_memset(g_prod, 0, STOCKED_GOODS_COUNT * sizeof g_prod[0]);
        g_prod[arguments[2]] = arguments[5];
        g_cur_colony_rec->wanted_goods = (signed char)arguments[6];
        ask_for_cargo(arguments[2], arguments[3]);
        write_exactly(&g_cur_colony_rec->wanted_goods, 1);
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

#define UNIT_TYPE_COUNT 24
#define MISC_NOTHING 32
#define NAME_TEXT_COUNT 8
#define NAME_TEXT_BYTES 4
/* Which stored text names each thing: every text is the name of some building and of some
 * unit kind, and neighbours in a table never share one. */
#define BUILDING_NAME(building) ((building) % NAME_TEXT_COUNT)
#define UNIT_TYPE_NAME(type) (((type) * 3 + 1) % NAME_TEXT_COUNT)
#define NOTHING_NAME 6

/* The pool holds NAME_TEXT_COUNT texts of NAME_TEXT_BYTES bytes each, terminator included.
 * case: the construction item (16-bit)
 * answer: where in the pool its name starts (16-bit) */
static void run_get_production_name_cases(void)
{
    static char pool[NAME_TEXT_COUNT * NAME_TEXT_BYTES];
    i16 item;
    int index;

    for (index = 0; index < (int)sizeof pool; index++)
        pool[index] = (char)((index + 1) % NAME_TEXT_BYTES == 0 ? 0 : 'a' + index);
    g_text_pool.ptr = pool;
    g_text_count = NAME_TEXT_COUNT;
    for (index = 0; index < BUILDING_COUNT; index++)
        g_buildings[index].name = BUILDING_NAME(index);
    for (index = 0; index < UNIT_TYPE_COUNT; index++)
        g_unit_types[index].name = UNIT_TYPE_NAME(index);
    g_misc_words[MISC_NOTHING] = NOTHING_NAME;
    while (read_exactly(&item, sizeof item))
        write_i16((int)(get_production_name(item) - pool));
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
    { "ask_for_cargo", run_ask_for_cargo_cases },
    { "check_gold", run_check_gold_cases },
    { "get_production_class", run_get_production_class_cases },
    { "set_building", run_set_building_cases },
    { "job_of_building", run_job_of_building_cases },
    { "colony_rebel", run_colony_rebel_cases },
    { "get_production_name", run_get_production_name_cases },
    { "terrain_fix_2", run_terrain_fix_2_cases },
    { "set_dest", run_set_dest_cases },
    { "set_route", run_set_route_cases },
    { "get_unit_route", run_get_unit_route_cases },
};
const unsigned colony_facts_runner_count = sizeof colony_facts_runners / sizeof colony_facts_runners[0];
