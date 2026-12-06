/* colony_economy.c -- oracle runners for the routines about European market prices, what a
 * colony has built or is building, its colonists' progress and rebel feeling, its fields, and
 * a European power's wish for another colony.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define COLONY_COUNT 48
#define BUILDING_COUNT 42
#define GOODS_COUNT 16
#define UNIT_TYPE_COUNT 24
#define JOB_WITH_BUILDING_COUNT 19
#define FIELD_OFFSET_ENTRIES 21
#define COLONY_PATTERN_SALT 149
#define BUILDING_PATTERN_SALT 67
#define GOODS_PATTERN_SALT 29
#define UNIT_TYPE_PATTERN_SALT 149
/* How many colony records a set_progress case fills and reports. */
#define REPORTED_COLONY_COUNT 4

/* The counts the game keeps for each European power that the oracle's globals leave out. */
__attribute__((weak)) unsigned char g_nation_population[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_colony_count[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_cargo_capacity[EUROPEAN_NATION_COUNT];

/* The nation table holds its pattern apart from the one byte a case sets, which is put back.
 * case: the European power to make current, the goods, the byte to put where the goods'
 *       price is read (16-bit each)
 * answer: the price (16-bit) */
static void run_bid_or_ask_cases(int (*price_of)(int))
{
    i16 arguments[3];
    signed char *price;
    signed char pattern_price;

    fill_read_only_tables();
    fill_with_pattern(g_goods, GOODS_COUNT * sizeof(GoodsRec), GOODS_PATTERN_SALT);
    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_nation_rec = &g_nations[arguments[0]];
        price = &g_cur_nation_rec->price[arguments[1]];
        pattern_price = *price;
        *price = (signed char)arguments[2];
        write_i16(price_of(arguments[1]));
        *price = pattern_price;
    }
}

static void run_europe_bid_price_cases(void) { run_bid_or_ask_cases(europe_bid_price); }

/* As above, and the goods table holds its pattern apart from the spread a case sets.
 * case: the European power to make current, the goods, its price byte, its spread byte
 *       (16-bit each)
 * answer: the price (16-bit) */
static void run_europe_ask_price_cases(void)
{
    i16 arguments[4];
    signed char pattern_price;
    signed char pattern_spread;

    fill_read_only_tables();
    fill_with_pattern(g_goods, GOODS_COUNT * sizeof(GoodsRec), GOODS_PATTERN_SALT);
    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_nation_rec = &g_nations[arguments[0]];
        pattern_price = g_cur_nation_rec->price[arguments[1]];
        pattern_spread = g_goods[arguments[1]].spread;
        g_cur_nation_rec->price[arguments[1]] = (signed char)arguments[2];
        g_goods[arguments[1]].spread = (signed char)arguments[3];
        write_i16(europe_ask_price(arguments[1]));
        g_cur_nation_rec->price[arguments[1]] = pattern_price;
        g_goods[arguments[1]].spread = pattern_spread;
    }
}

struct colony_rebel_case {
    i16 colony;
    i32 bells;
    i32 bells_needed;
    /* The colony's owner, and the byte to give every European power where the bit of the
     * founding father the routine asks about is kept. */
    unsigned char owner;
    unsigned char father_byte;
} __attribute__((packed));

#define FATHER_BYTE_ASKED_ABOUT 2

/* The nation table holds its pattern apart from the father byte.
 * case: a colony_rebel_case
 * answer: the percentage (16-bit) */
static void run_colony_rebel_cases(void)
{
    struct colony_rebel_case rebel_case;
    int nation;

    fill_read_only_tables();
    while (read_exactly(&rebel_case, sizeof rebel_case)) {
        g_cur_colony_rec = &g_colonies[rebel_case.colony];
        g_cur_colony_rec->bells = rebel_case.bells;
        g_cur_colony_rec->bells_cap = rebel_case.bells_needed;
        g_cur_colony_rec->nation = rebel_case.owner;
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nations[nation].father_bits[FATHER_BYTE_ASKED_ABOUT] = rebel_case.father_byte;
        write_i16(colony_rebel());
    }
}

/* The colony table holds its pattern.
 * case: the colony, the building (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_colony_has_building_cases(void)
{
    i16 arguments[2];

    fill_with_pattern(g_colonies, COLONY_COUNT * sizeof(Colony), COLONY_PATTERN_SALT);
    while (read_exactly(arguments, sizeof arguments))
        write_i16(colony_has_building(arguments[0], arguments[1]));
}

/* The building table holds its pattern apart from the levels below.
 * case: every building's level-below byte (BUILDING_COUNT bytes), the building (16-bit)
 * answer: the first building of its family (16-bit) */
static void run_base_building_cases(void)
{
    signed char levels_below[BUILDING_COUNT];
    i16 asked_for;
    int building;

    fill_with_pattern(g_buildings, BUILDING_COUNT * sizeof(BuildingRec), BUILDING_PATTERN_SALT);
    while (read_exactly(levels_below, sizeof levels_below)
           && read_exactly(&asked_for, sizeof asked_for)) {
        for (building = 0; building < BUILDING_COUNT; building++)
            g_buildings[building].prev_level = levels_below[building];
        write_i16(base_building(asked_for));
    }
}

/* case: the job, the byte to put in the table's entry for it when it has one (16-bit each)
 * answer: the building (16-bit) */
static void run_building_of_job_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        if (arguments[0] >= 0 && arguments[0] < JOB_WITH_BUILDING_COUNT)
            g_building_of_job[arguments[0]] = (signed char)arguments[1];
        write_i16(building_of_job(arguments[0]));
    }
}

struct build_another_colony_case {
    i16 nation;
    i16 colonies_on_the_map;
    unsigned char population;
    unsigned char colony_count;
    unsigned char colonies_with_room;
    unsigned char leader_trait;
    unsigned char cargo_capacity;
    unsigned char unused;
    i16 average_colony_size;
} __attribute__((packed));

#define OTHER_NATIONS_BYTE 0x55

/* Every other European power's figures hold OTHER_NATIONS_BYTE in each byte.
 * case: a build_another_colony_case
 * answer: the wish (16-bit) */
static void run_build_another_colony_cases(void)
{
    struct build_another_colony_case wish_case;

    while (read_exactly(&wish_case, sizeof wish_case)) {
        __builtin_memset(g_nation_population, OTHER_NATIONS_BYTE, EUROPEAN_NATION_COUNT);
        __builtin_memset(g_nation_colony_count, OTHER_NATIONS_BYTE, EUROPEAN_NATION_COUNT);
        __builtin_memset(g_nation_cargo_capacity, OTHER_NATIONS_BYTE, EUROPEAN_NATION_COUNT);
        __builtin_memset(g_colonies_with_room, OTHER_NATIONS_BYTE, EUROPEAN_NATION_COUNT);
        __builtin_memset(g_leader_traits, OTHER_NATIONS_BYTE,
                         EUROPEAN_NATION_COUNT * sizeof(LeaderFace));
        __builtin_memset(g_avg_colony_size, OTHER_NATIONS_BYTE,
                         EUROPEAN_NATION_COUNT * sizeof(i16));
        g_game.colony_count = wish_case.colonies_on_the_map;
        g_nation_population[wish_case.nation] = wish_case.population;
        g_nation_colony_count[wish_case.nation] = wish_case.colony_count;
        g_colonies_with_room[wish_case.nation] = (signed char)wish_case.colonies_with_room;
        g_leader_traits[wish_case.nation].b = wish_case.leader_trait;
        g_nation_cargo_capacity[wish_case.nation] = wish_case.cargo_capacity;
        g_avg_colony_size[wish_case.nation] = wish_case.average_colony_size;
        write_i16(build_another_colony(wish_case.nation));
    }
}

#define FIRST_BUILDABLE_UNIT_TYPE 11
#define BUILDABLE_UNIT_TYPE_COUNT 7
#define COST_FROM_THE_PATTERN 0

static void set_building_cost(BuildingRec *building, int hammers, int tool_units)
{
    building->hammers = (i16)hammers;
    building->tools = (signed char)tool_units;
}

static void set_unit_type_cost(UnitType *unit_type, int hammer_units, int tool_units)
{
    unit_type->hammers = (unsigned char)hammer_units;
    unit_type->tools = (unsigned char)tool_units;
}

/* The building and unit-type tables hold their patterns. A case that sets a cost gives the
 * item's record its hammers figure (all 16 bits for a building, the low byte for a unit) and
 * its tools byte, and the record gets its pattern back afterwards; for an item that is
 * neither a building nor a unit nothing is set.
 * case: the item, COST_FROM_THE_PATTERN or anything else to set a cost, the hammers figure,
 *       the tools byte (16-bit each)
 * answer: the hammers, the tools (16-bit each) */
static void run_get_production_cost_cases(void)
{
    i16 arguments[4];
    int tools;
    int item;
    BuildingRec pattern_building;
    UnitType pattern_unit_type;
    BuildingRec *building;
    UnitType *unit_type;

    fill_with_pattern(g_buildings, BUILDING_COUNT * sizeof(BuildingRec), BUILDING_PATTERN_SALT);
    fill_with_pattern(g_unit_types, UNIT_TYPE_COUNT * sizeof(UnitType), UNIT_TYPE_PATTERN_SALT);
    while (read_exactly(arguments, sizeof arguments)) {
        item = arguments[0];
        building = 0;
        unit_type = 0;
        if (arguments[1] != COST_FROM_THE_PATTERN && item >= 0 && item < BUILDING_COUNT)
            building = &g_buildings[item];
        if (arguments[1] != COST_FROM_THE_PATTERN && item >= BUILDING_COUNT
            && item < BUILDING_COUNT + BUILDABLE_UNIT_TYPE_COUNT)
            unit_type = &g_unit_types[item - BUILDING_COUNT + FIRST_BUILDABLE_UNIT_TYPE];
        if (building != 0) {
            pattern_building = *building;
            set_building_cost(building, arguments[2], arguments[3]);
        }
        if (unit_type != 0) {
            pattern_unit_type = *unit_type;
            set_unit_type_cost(unit_type, arguments[2], arguments[3]);
        }
        write_i16(get_production_cost(item, &tools));
        write_i16(tools);
        if (building != 0)
            *building = pattern_building;
        if (unit_type != 0)
            *unit_type = pattern_unit_type;
    }
}

/* The colony table holds its pattern apart from the population a case sets, which is put
 * back.
 * case: the colony record to make current, its population byte, the colonist (16-bit each)
 * answer: the colonist's progress (16-bit) */
static void run_get_progress_cases(void)
{
    i16 arguments[3];
    signed char pattern_population;

    fill_with_pattern(g_colonies, COLONY_COUNT * sizeof(Colony), COLONY_PATTERN_SALT);
    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_colony_rec = &g_colonies[arguments[0]];
        pattern_population = g_cur_colony_rec->pop;
        g_cur_colony_rec->pop = (signed char)arguments[1];
        write_i16(get_progress(arguments[2]));
        g_cur_colony_rec->pop = pattern_population;
    }
}

/* Before each case the first REPORTED_COLONY_COUNT colony records hold their pattern.
 * case: the colony record to make current, its population byte, the colonist, the progress
 *       (16-bit each)
 * answer: every byte of the first REPORTED_COLONY_COUNT colony records */
static void run_set_progress_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_colonies, REPORTED_COLONY_COUNT * sizeof(Colony), COLONY_PATTERN_SALT);
        g_cur_colony_rec = &g_colonies[arguments[0]];
        g_cur_colony_rec->pop = (signed char)arguments[1];
        set_progress(arguments[2], arguments[3]);
        write_exactly(g_colonies, REPORTED_COLONY_COUNT * sizeof(Colony));
    }
}

/* case: the fields' column offsets and row offsets (FIELD_OFFSET_ENTRIES bytes each), the
 *       column and the row asked about (16-bit each)
 * answer: the field (16-bit) */
static void run_field_index_cases(void)
{
    i16 square[2];

    while (read_exactly(g_ring_dx, FIELD_OFFSET_ENTRIES)
           && read_exactly(g_ring_dy, FIELD_OFFSET_ENTRIES)
           && read_exactly(square, sizeof square))
        write_i16(field_index(square[0], square[1]));
}

const struct oracle_runner colony_economy_runners[] = {
    { "europe_bid_price", run_europe_bid_price_cases },
    { "europe_ask_price", run_europe_ask_price_cases },
    { "colony_rebel", run_colony_rebel_cases },
    { "colony_has_building", run_colony_has_building_cases },
    { "base_building", run_base_building_cases },
    { "building_of_job", run_building_of_job_cases },
    { "build_another_colony", run_build_another_colony_cases },
    { "get_production_cost", run_get_production_cost_cases },
    { "get_progress", run_get_progress_cases },
    { "set_progress", run_set_progress_cases },
    { "field_index", run_field_index_cases },
};
const unsigned colony_economy_runner_count =
    sizeof colony_economy_runners / sizeof colony_economy_runners[0];
