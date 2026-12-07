/* supply_and_stacks.c -- oracle runners for what a colony makes and uses of each kind of
 * goods, for orders given to every unit on a square, and for some small routines beside
 * them.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

extern void analyze_cash_flow(int good, int prod, int use, int stock);
extern int cargo_free(int goods);
extern int net_cargo_change(int i, int *out);
extern int ai_sell(int goods);
extern int needs_a_building(int idx);
extern void unspot_stack(int u);
extern void issue_stack_orders(int u, int orders);
extern char build_me_a(int n);
extern void push_pickup(int n);
extern void add_pickup(int colony, int value, int loads, int troops);
extern void clear_pickup(void);
extern void simple_cash_flow(int idx, int use);
extern void collect_stats_1(int nation);
extern void anti_revolution(void);

#define TALLIED_GOODS_COUNT 20
#define CONSUMPTION_BEFORE 100
#define DEFICIT_BEFORE 200
#define SHORTFALL_BEFORE 300

static void write_tally(const int *tally)
{
    int goods;

    for (goods = 0; goods < TALLIED_GOODS_COUNT; goods++)
        write_i16(tally[goods]);
}

/* Before each case entry N of what is used holds CONSUMPTION_BEFORE + N, and likewise the
 * deficits and the shortfalls.
 * case: the goods, how much is made, used and in stock (16-bit each)
 * answer: what is used, the deficits and the shortfalls, twenty numbers each (16-bit) */
static void run_analyze_cash_flow_cases(void)
{
    i16 arguments[4];
    int goods;

    while (read_exactly(arguments, sizeof arguments)) {
        for (goods = 0; goods < TALLIED_GOODS_COUNT; goods++) {
            g_consumption[goods] = CONSUMPTION_BEFORE + goods;
            g_deficit[goods] = DEFICIT_BEFORE + goods;
            g_shortfall[goods] = SHORTFALL_BEFORE + goods;
        }
        analyze_cash_flow(arguments[0], arguments[1], arguments[2], arguments[3]);
        write_tally(g_consumption);
        write_tally(g_deficit);
        write_tally(g_shortfall);
    }
}

#define SUPPLIED_COLONY_COUNT 3
#define SUPPLIED_COLONY_PATTERN_SALT 233

static void fill_supplied_colonies(void)
{
    fill_with_pattern(g_colonies, SUPPLIED_COLONY_COUNT * sizeof(Colony),
                      SUPPLIED_COLONY_PATTERN_SALT);
}

/* Puts an amount where the colony keeps its stock of a kind of goods, or where it would if
 * it stocked that kind. */
static void put_in_stock(Colony *colony, int goods, i16 amount)
{
    __builtin_memcpy((char *)colony->stock + goods * (int)sizeof amount, &amount, sizeof amount);
}

/* Before each case the first SUPPLIED_COLONY_COUNT colonies hold their pattern and nothing
 * is made or used.
 * case: the goods, how much of them is used, made and in stock, the current colony's
 *       record (16-bit each)
 * answer: one byte of truth */
static void run_cargo_free_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_supplied_colonies();
        __builtin_memset(g_prod, 0, TALLIED_GOODS_COUNT * sizeof g_prod[0]);
        __builtin_memset(g_consumption, 0, TALLIED_GOODS_COUNT * sizeof g_consumption[0]);
        g_cur_colony_rec = &g_colonies[arguments[4]];
        g_consumption[arguments[0]] = arguments[1];
        g_prod[arguments[0]] = arguments[2];
        put_in_stock(g_cur_colony_rec, arguments[0], arguments[3]);
        write_truth(cargo_free(arguments[0]));
    }
}

#define OTHER_SHORTFALLS 1000
#define NOTE_BEFORE (-77)

/* Before each case no kind of goods is made from another, nothing is made or used, and
 * entry N of the shortfalls holds OTHER_SHORTFALLS + N.
 * case: the goods, how much of them is made and used, the goods they are made from (a
 *       signed byte), how much the colony is short of those, whether the shortfall is to be
 *       noted (16-bit each)
 * answer: the routine's result, then the note, NOTE_BEFORE beforehand (16-bit each) */
static void run_net_cargo_change_cases(void)
{
    i16 arguments[6];
    int goods;
    int note;

    while (read_exactly(arguments, sizeof arguments)) {
        for (goods = 0; goods < TALLIED_GOODS_COUNT; goods++) {
            g_goods_input[goods] = -1;
            g_prod[goods] = 0;
            g_consumption[goods] = 0;
            g_shortfall[goods] = OTHER_SHORTFALLS + goods;
        }
        g_prod[arguments[0]] = arguments[1];
        g_consumption[arguments[0]] = arguments[2];
        g_goods_input[arguments[0]] = (signed char)arguments[3];
        if (arguments[3] >= 0)
            g_shortfall[arguments[3]] = arguments[4];
        note = NOTE_BEFORE;
        write_i16(net_cargo_change(arguments[0], arguments[5] ? &note : 0));
        write_i16(note);
    }
}

#define BUILDING_BITS_BYTE_COUNT 6
#define BUILDING_COUNT 42

/* Before each case the first SUPPLIED_COLONY_COUNT colonies hold their pattern and nothing
 * is made.
 * case: the buildings the colony the game was last asked for has, a bit each (six bytes),
 *       then the goods, that colony's number, how many tools and how many muskets are made
 *       (16-bit each)
 * answer: one byte of truth */
static void run_ai_sell_cases(void)
{
    unsigned char building_bits[BUILDING_BITS_BYTE_COUNT];
    i16 arguments[4];

    while (read_exactly(building_bits, sizeof building_bits)
           && read_exactly(arguments, sizeof arguments)) {
        fill_supplied_colonies();
        __builtin_memset(g_prod, 0, TALLIED_GOODS_COUNT * sizeof g_prod[0]);
        g_cur_colony_idx = arguments[1];
        __builtin_memcpy(g_colonies[arguments[1]].flags, building_bits, sizeof building_bits);
        g_prod[14] = arguments[2];
        g_prod[15] = arguments[3];
        write_truth(ai_sell(arguments[0]));
    }
}

#define BUILD_NEED_COUNT 6
#define BUILD_NEED_PATTERN_SALT 239

/* Before each case the first SUPPLIED_COLONY_COUNT colonies and the needs hold their
 * patterns and nothing is made.
 * case: for each building the building it is built up into (one signed byte each), the
 *       buildings the colony the game was last asked for has, a bit each (six bytes), then
 *       the need, its building, its goods, how much of them is made and in stock, the
 *       colony the game was last asked for and the current colony's record (16-bit each)
 * answer: one byte of truth */
static void run_needs_a_building_cases(void)
{
    signed char greater_buildings[BUILDING_COUNT];
    unsigned char building_bits[BUILDING_BITS_BYTE_COUNT];
    i16 arguments[7];
    int building;

    while (read_exactly(greater_buildings, sizeof greater_buildings)
           && read_exactly(building_bits, sizeof building_bits)
           && read_exactly(arguments, sizeof arguments)) {
        fill_supplied_colonies();
        fill_with_pattern(g_build_needs, BUILD_NEED_COUNT * sizeof(BuildNeed),
                          BUILD_NEED_PATTERN_SALT);
        __builtin_memset(g_prod, 0, TALLIED_GOODS_COUNT * sizeof g_prod[0]);
        for (building = 0; building < BUILDING_COUNT; building++)
            g_buildings[building].next_level = greater_buildings[building];
        g_build_needs[arguments[0]].building = (unsigned char)arguments[1];
        g_build_needs[arguments[0]].goods = (unsigned char)arguments[2];
        g_prod[arguments[2]] = arguments[3];
        g_cur_colony_idx = arguments[5];
        g_cur_colony_rec = &g_colonies[arguments[6]];
        put_in_stock(g_cur_colony_rec, arguments[2], arguments[4]);
        __builtin_memcpy(g_colonies[arguments[5]].flags, building_bits, sizeof building_bits);
        write_truth(needs_a_building(arguments[0]));
    }
}

#define STACKED_UNIT_COUNT 8

/* case: every byte of the first STACKED_UNIT_COUNT units, then the unit (16-bit)
 * answer: every byte of those units */
static void run_unspot_stack_cases(void)
{
    i16 unit;

    while (read_exactly(g_units, STACKED_UNIT_COUNT * sizeof(Unit))
           && read_exactly(&unit, sizeof unit)) {
        unspot_stack(unit);
        write_exactly(g_units, STACKED_UNIT_COUNT * sizeof(Unit));
    }
}

/* case: every byte of the first STACKED_UNIT_COUNT units, then the unit and the orders
 *       (16-bit each)
 * answer: every byte of those units */
static void run_issue_stack_orders_cases(void)
{
    i16 arguments[2];

    while (read_exactly(g_units, STACKED_UNIT_COUNT * sizeof(Unit))
           && read_exactly(arguments, sizeof arguments)) {
        issue_stack_orders(arguments[0], arguments[1]);
        write_exactly(g_units, STACKED_UNIT_COUNT * sizeof(Unit));
    }
}

/* Before each case the first SUPPLIED_COLONY_COUNT colonies hold their pattern.
 * case: the current colony's record, the number, the byte of flags the colony's status
 *       holds (16-bit each)
 * answer: the routine's result as a signed byte (16-bit), then every byte of those
 *         colonies */
static void run_build_me_a_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_supplied_colonies();
        g_cur_colony_rec = &g_colonies[arguments[0]];
        g_cur_colony_rec->status = (unsigned char)arguments[2];
        write_i16((signed char)build_me_a(arguments[1]));
        write_exactly(g_colonies, SUPPLIED_COLONY_COUNT * sizeof(Colony));
    }
}

#define PICKUP_COUNT 16

/* case: every byte of the list, then the place (16-bit)
 * answer: every byte of the list */
static void run_push_pickup_cases(void)
{
    i16 place;

    while (read_exactly(g_cargo_pickups, PICKUP_COUNT * sizeof(Pickup))
           && read_exactly(&place, sizeof place)) {
        push_pickup(place);
        write_exactly(g_cargo_pickups, PICKUP_COUNT * sizeof(Pickup));
    }
}

/* case: every byte of the list, then the colony, what its cargo is worth, the loads and the
 *       troops (16-bit each)
 * answer: every byte of the list */
static void run_add_pickup_cases(void)
{
    i16 arguments[4];

    while (read_exactly(g_cargo_pickups, PICKUP_COUNT * sizeof(Pickup))
           && read_exactly(arguments, sizeof arguments)) {
        add_pickup(arguments[0], arguments[1], arguments[2], arguments[3]);
        write_exactly(g_cargo_pickups, PICKUP_COUNT * sizeof(Pickup));
    }
}

/* case: every byte of the list
 * answer: every byte of the list */
static void run_clear_pickup_cases(void)
{
    while (read_exactly(g_cargo_pickups, PICKUP_COUNT * sizeof(Pickup))) {
        clear_pickup();
        write_exactly(g_cargo_pickups, PICKUP_COUNT * sizeof(Pickup));
    }
}

/* Before each case the first SUPPLIED_COLONY_COUNT colonies hold their pattern, nothing is
 * made, and what is used, the deficits and the shortfalls are as before
 * analyze_cash_flow's cases.
 * case: the goods, how much of them is used, made and in stock, how much ore the colony is
 *       short of, the current colony's record (16-bit each)
 * answer: what is used, the deficits and the shortfalls, twenty numbers each (16-bit) */
static void run_simple_cash_flow_cases(void)
{
    i16 arguments[6];
    int goods;

    while (read_exactly(arguments, sizeof arguments)) {
        fill_supplied_colonies();
        for (goods = 0; goods < TALLIED_GOODS_COUNT; goods++) {
            g_prod[goods] = 0;
            g_consumption[goods] = CONSUMPTION_BEFORE + goods;
            g_deficit[goods] = DEFICIT_BEFORE + goods;
            g_shortfall[goods] = SHORTFALL_BEFORE + goods;
        }
        g_shortfall[6] = arguments[4];
        g_cur_colony_rec = &g_colonies[arguments[5]];
        g_prod[arguments[0]] = arguments[2];
        put_in_stock(g_cur_colony_rec, arguments[0], arguments[3]);
        simple_cash_flow(arguments[0], arguments[1]);
        write_tally(g_consumption);
        write_tally(g_deficit);
        write_tally(g_shortfall);
    }
}

#define UNIT_TYPE_COUNT 24
#define SPECIALTY_TALLY_COUNT 29
#define COLONY_CURRENT_BEFORE 2

/* Before each case colony COLONY_CURRENT_BEFORE is current.
 * case: every byte of the first STACKED_UNIT_COUNT units, each type of unit's job as a
 *       colonist (one signed byte each), every byte of the first SUPPLIED_COLONY_COUNT
 *       colonies, then the number of units, the number of colonies and the nation (16-bit
 *       each)
 * answer: the tally (one byte for each speciality), then the colony the game was last asked
 *         for and the current colony's record (16-bit each) */
static void run_collect_stats_1_cases(void)
{
    i16 arguments[3];

    while (read_exactly(g_units, STACKED_UNIT_COUNT * sizeof(Unit))
           && read_exactly(g_unit_type_class, UNIT_TYPE_COUNT)
           && read_exactly(g_colonies, SUPPLIED_COLONY_COUNT * sizeof(Colony))
           && read_exactly(arguments, sizeof arguments)) {
        g_game.unit_count = arguments[0];
        g_game.colony_count = arguments[1];
        g_game.view_nation = 0;
        g_cur_colony_idx = COLONY_CURRENT_BEFORE;
        g_cur_colony_rec = &g_colonies[COLONY_CURRENT_BEFORE];
        collect_stats_1(arguments[2]);
        write_exactly(g_specialty_tally, SPECIALTY_TALLY_COUNT);
        write_i16(g_cur_colony_idx);
        write_i16((int)(g_cur_colony_rec - g_colonies));
    }
}

/* case: the colour of each European power beforehand (one byte each)
 * answer: the colours afterwards */
static void run_anti_revolution_cases(void)
{
    while (read_exactly(g_nation_colour, EUROPEAN_NATION_COUNT)) {
        anti_revolution();
        write_exactly(g_nation_colour, EUROPEAN_NATION_COUNT);
    }
}

#define RAW_GOODS_MADE 7
#define WORKSHOP_LINE_LENGTH 3

/* Before each case the first SUPPLIED_COLONY_COUNT colonies hold their pattern, the colony
 * makes RAW_GOODS_MADE of the raw goods, and what is used, the deficits and the shortfalls
 * are as before analyze_cash_flow's cases. The workshop is the first of a line of
 * WORKSHOP_LINE_LENGTH buildings numbered one after the other.
 * case: the raw goods, the finished goods, how much of the finished goods is made, how much
 *       of the raw goods is in stock, the colony, the workshop the finished goods are made
 *       in (16-bit each), then the buildings the colony has, a bit each (six bytes)
 * answer: what is used, the deficits and the shortfalls, twenty numbers each (16-bit) */
static void run_factory_cash_flow_cases(void)
{
    i16 arguments[6];
    unsigned char building_bits[BUILDING_BITS_BYTE_COUNT];
    int goods;
    int level;

    while (read_exactly(arguments, sizeof arguments)
           && read_exactly(building_bits, sizeof building_bits)) {
        fill_supplied_colonies();
        for (goods = 0; goods < TALLIED_GOODS_COUNT; goods++) {
            g_prod[goods] = 0;
            g_consumption[goods] = CONSUMPTION_BEFORE + goods;
            g_deficit[goods] = DEFICIT_BEFORE + goods;
            g_shortfall[goods] = SHORTFALL_BEFORE + goods;
        }
        for (level = 0; level < WORKSHOP_LINE_LENGTH; level++)
            g_buildings[arguments[5] + level].next_level =
                level + 1 < WORKSHOP_LINE_LENGTH ? arguments[5] + level + 1 : -1;
        g_building_of_job[arguments[1]] = (signed char)arguments[5];
        g_cur_colony_idx = arguments[4];
        g_cur_colony_rec = &g_colonies[arguments[4]];
        __builtin_memcpy(g_cur_colony_rec->flags, building_bits, sizeof building_bits);
        g_prod[arguments[0]] = RAW_GOODS_MADE;
        g_prod[arguments[1]] = arguments[2];
        put_in_stock(g_cur_colony_rec, arguments[0], arguments[3]);
        factory_cash_flow(arguments[0], arguments[1]);
        write_tally(g_consumption);
        write_tally(g_deficit);
        write_tally(g_shortfall);
    }
}

const struct oracle_runner supply_and_stacks_runners[] = {
    { "factory_cash_flow", run_factory_cash_flow_cases },
    { "analyze_cash_flow", run_analyze_cash_flow_cases },
    { "cargo_free", run_cargo_free_cases },
    { "net_cargo_change", run_net_cargo_change_cases },
    { "ai_sell", run_ai_sell_cases },
    { "needs_a_building", run_needs_a_building_cases },
    { "unspot_stack", run_unspot_stack_cases },
    { "issue_stack_orders", run_issue_stack_orders_cases },
    { "build_me_a", run_build_me_a_cases },
    { "push_pickup", run_push_pickup_cases },
    { "add_pickup", run_add_pickup_cases },
    { "clear_pickup", run_clear_pickup_cases },
    { "simple_cash_flow", run_simple_cash_flow_cases },
    { "collect_stats_1", run_collect_stats_1_cases },
    { "anti_revolution", run_anti_revolution_cases },
};
const unsigned supply_and_stacks_runner_count =
    sizeof supply_and_stacks_runners / sizeof supply_and_stacks_runners[0];
