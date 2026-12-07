/* plans_and_orders.c -- oracle runners for the plans and strategies the computer keeps, and
 * for some small routines about units, their orders and what is known of a colony.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define PLAN_COUNT (EUROPEAN_NATION_COUNT * 64)
#define STRATEGY_COUNT (EUROPEAN_NATION_COUNT * 16)
#define PLAN_ARGUMENT_COUNT 6

struct plans_case {
    Plan plans[PLAN_COUNT];
    Plan strategies[STRATEGY_COUNT];
    i16 arguments[PLAN_ARGUMENT_COUNT];
};

static int read_plans_case(struct plans_case *given)
{
    if (!read_exactly(given, sizeof *given))
        return 0;
    __builtin_memcpy(g_plans, given->plans, sizeof given->plans);
    __builtin_memcpy(g_strategies, given->strategies, sizeof given->strategies);
    return 1;
}

static void write_plans_and_strategies(void)
{
    write_exactly(g_plans, PLAN_COUNT * sizeof(Plan));
    write_exactly(g_strategies, STRATEGY_COUNT * sizeof(Plan));
}

/* Every runner of plans and strategies takes the same case and, but for at_plan, gives the
 * same answer.
 * case: every byte of the plans, every byte of the strategies, then six numbers (16-bit
 *       each), of which the routine's arguments are the first
 * answer: every byte of the plans, then of the strategies */
static void run_kill_plan_cases(void)
{
    struct plans_case given;

    while (read_plans_case(&given)) {
        kill_plan(given.arguments[0], given.arguments[1]);
        write_plans_and_strategies();
    }
}

static void run_push_plan_cases(void)
{
    struct plans_case given;

    while (read_plans_case(&given)) {
        push_plan(given.arguments[0], given.arguments[1]);
        write_plans_and_strategies();
    }
}

/* answer: the routine's result (16-bit) */
static void run_at_plan_cases(void)
{
    struct plans_case given;

    while (read_plans_case(&given))
        write_i16(at_plan(given.arguments[0], given.arguments[1], given.arguments[2],
                          given.arguments[3]));
}

static void run_add_plan_cases(void)
{
    struct plans_case given;

    while (read_plans_case(&given)) {
        add_plan(given.arguments[0], given.arguments[1], given.arguments[2],
                 given.arguments[3], given.arguments[4]);
        write_plans_and_strategies();
    }
}

static void run_add_strategy_cases(void)
{
    struct plans_case given;

    while (read_plans_case(&given)) {
        add_strategy(given.arguments[0], given.arguments[1], given.arguments[2],
                     given.arguments[3], given.arguments[4]);
        write_plans_and_strategies();
    }
}

static void run_clear_plan_cases(void)
{
    struct plans_case given;

    while (read_plans_case(&given)) {
        clear_plan(given.arguments[0]);
        write_plans_and_strategies();
    }
}

static void run_kill_strategy_cases(void)
{
    struct plans_case given;

    while (read_plans_case(&given)) {
        kill_strategy(given.arguments[0], given.arguments[1], given.arguments[2],
                      given.arguments[3], given.arguments[4]);
        write_plans_and_strategies();
    }
}

static void run_push_strategy_cases(void)
{
    struct plans_case given;

    while (read_plans_case(&given)) {
        push_strategy(given.arguments[0], given.arguments[1]);
        write_plans_and_strategies();
    }
}

#define ORDERED_UNIT_COUNT 8
#define SENT_UNIT_PATTERN_SALT 197

/* Before each case the first ORDERED_UNIT_COUNT units hold their pattern.
 * case: the unit (16-bit)
 * answer: every byte of the first ORDERED_UNIT_COUNT units */
static void run_unspot_unit_cases(void)
{
    i16 unit;

    while (read_exactly(&unit, sizeof unit)) {
        fill_with_pattern(g_units, ORDERED_UNIT_COUNT * sizeof(Unit), SENT_UNIT_PATTERN_SALT);
        unspot_unit(unit);
        write_exactly(g_units, ORDERED_UNIT_COUNT * sizeof(Unit));
    }
}

/* Before each case the first ORDERED_UNIT_COUNT units hold their pattern.
 * case: the unit, the mission, the column, the row (16-bit each)
 * answer: every byte of the first ORDERED_UNIT_COUNT units */
static void run_order_to_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_units, ORDERED_UNIT_COUNT * sizeof(Unit), SENT_UNIT_PATTERN_SALT);
        order_to(arguments[0], arguments[1], arguments[2], arguments[3]);
        write_exactly(g_units, ORDERED_UNIT_COUNT * sizeof(Unit));
    }
}

#define UNIT_TYPE_COUNT 24
#define CHECKED_UNIT 2

/* case: the type of unit CHECKED_UNIT, the job of that type as a colonist (a signed byte),
 *       then what the two places noted hold beforehand (16-bit each)
 * answer: the two places noted (16-bit each) */
static void run_check_for_colonist_cases(void)
{
    i16 arguments[4];
    int is_colonist;
    int is_pioneer;

    while (read_exactly(arguments, sizeof arguments)) {
        g_units[CHECKED_UNIT].type = (unsigned char)arguments[0];
        g_unit_type_class[arguments[0]] = (signed char)arguments[1];
        is_colonist = arguments[2];
        is_pioneer = arguments[3];
        check_for_colonist(CHECKED_UNIT, &is_colonist, &is_pioneer);
        write_i16(is_colonist);
        write_i16(is_pioneer);
    }
}

#define FAKE_TYPE_PATTERN_SALT 199

/* Before each case the unit types hold their pattern.
 * case: the picture, the strength (16-bit each)
 * answer: every byte of the unit types */
static void run_make_fake_type_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_unit_types, UNIT_TYPE_COUNT * sizeof(UnitType),
                          FAKE_TYPE_PATTERN_SALT);
        make_fake_type(arguments[0], arguments[1]);
        write_exactly(g_unit_types, UNIT_TYPE_COUNT * sizeof(UnitType));
    }
}

#define NOT_NOTED (-9)

struct placed_unit {
    unsigned char owner_and_flags;
    unsigned char x;
    unsigned char y;
};

/* Before each case the distance noted holds NOT_NOTED.
 * case: the number of units, the nation, the unit left out, the column, the row (16-bit
 *       each), then the owner and flags, the column and the row of each of the first
 *       ORDERED_UNIT_COUNT units (one byte each)
 * answer: the routine's result, then the distance noted (16-bit each) */
static void run_find_my_close_unit_cases(void)
{
    i16 arguments[5];
    struct placed_unit placed[ORDERED_UNIT_COUNT];
    int unit;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(placed, sizeof placed)) {
        for (unit = 0; unit < ORDERED_UNIT_COUNT; unit++) {
            g_units[unit].flags = placed[unit].owner_and_flags;
            g_units[unit].x = placed[unit].x;
            g_units[unit].y = placed[unit].y;
        }
        g_game.unit_count = arguments[0];
        g_nearest_unit_dist = NOT_NOTED;
        write_i16(find_my_close_unit((unsigned char)arguments[1], arguments[2], arguments[3],
                                     arguments[4]));
        write_i16(g_nearest_unit_dist);
    }
}

#define ACTIVE_UNIT_MAP_SIDE 20
#define ACTIVE_UNIT_SQUARE 5
#define ORDERS_SENTRY_BYTE 1

/* The first ORDERED_UNIT_COUNT units are colonists of the first nation, whose turn it is,
 * on one square of a map of ACTIVE_UNIT_MAP_SIDE squares a side, with a move to make. No
 * nation has a founding father.
 * case: the number of units, which of the units are not on sentry duty: one bit each, the
 *       lowest for the first, then the unit (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_get_next_active_unit_cases(void)
{
    i16 arguments[3];
    int unit;

    while (read_exactly(arguments, sizeof arguments)) {
        __builtin_memset(g_units, 0, ORDERED_UNIT_COUNT * sizeof(Unit));
        __builtin_memset(g_nations, 0, EUROPEAN_NATION_COUNT * sizeof(Nation));
        for (unit = 0; unit < ORDERED_UNIT_COUNT; unit++) {
            g_units[unit].x = ACTIVE_UNIT_SQUARE;
            g_units[unit].y = ACTIVE_UNIT_SQUARE;
            if (!(arguments[1] >> unit & 1))
                g_units[unit].orders = ORDERS_SENTRY_BYTE;
        }
        g_unit_types[0].moves = 1;
        g_map_size.w = ACTIVE_UNIT_MAP_SIDE;
        g_map_size.h = ACTIVE_UNIT_MAP_SIDE;
        g_game.turn_nation = 0;
        g_game.unit_count = arguments[0];
        write_i16(get_next_active_unit(arguments[2]));
    }
}

#define SEEN_COLONY_COUNT 4
#define SEEN_COLONY_PATTERN_SALT 211
#define BUILDING_COUNT 42

/* Before each case the first SEEN_COLONY_COUNT colonies hold their pattern.
 * case: for each building the building it is built up into (one signed byte each), then
 *       the colony and the nation (16-bit each)
 * answer: every byte of the first SEEN_COLONY_COUNT colonies */
static void run_set_see_cases(void)
{
    signed char greater_buildings[BUILDING_COUNT];
    i16 arguments[2];
    int building;

    while (read_exactly(greater_buildings, sizeof greater_buildings)
           && read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_colonies, SEEN_COLONY_COUNT * sizeof(Colony),
                          SEEN_COLONY_PATTERN_SALT);
        for (building = 0; building < BUILDING_COUNT; building++)
            g_buildings[building].next_level = greater_buildings[building];
        set_see(arguments[0], arguments[1]);
        write_exactly(g_colonies, SEEN_COLONY_COUNT * sizeof(Colony));
    }
}

/* case: the nation, the holder, whether tribes are asked about, the unit, the settlement
 *       that unit comes from, how angry the holder's tribe is with the nation and
 *       how angry that settlement is with it (16-bit each); the two angers are stored only
 *       when the holder is a tribe and the nation a European power
 * answer: the routine's result (16-bit) */
static void run_menace_cases(void)
{
    i16 arguments[7];

    while (read_exactly(arguments, sizeof arguments)) {
        if (arguments[3] >= 0)
            g_units[arguments[3]].home = (signed char)arguments[4];
        if (arguments[1] >= EUROPEAN_NATION_COUNT && arguments[0] >= 0
            && arguments[0] < EUROPEAN_NATION_COUNT) {
            g_tribes[arguments[1] - EUROPEAN_NATION_COUNT].anger[arguments[0]] = arguments[5];
            g_settlements[arguments[4]].anger[arguments[0]] = arguments[6];
        }
        write_i16(menace(arguments[0], arguments[1], arguments[2], arguments[3]));
    }
}

const struct oracle_runner plans_and_orders_runners[] = {
    { "kill_plan", run_kill_plan_cases },
    { "push_plan", run_push_plan_cases },
    { "at_plan", run_at_plan_cases },
    { "add_plan", run_add_plan_cases },
    { "add_strategy", run_add_strategy_cases },
    { "clear_plan", run_clear_plan_cases },
    { "kill_strategy", run_kill_strategy_cases },
    { "push_strategy", run_push_strategy_cases },
    { "unspot_unit", run_unspot_unit_cases },
    { "order_to", run_order_to_cases },
    { "check_for_colonist", run_check_for_colonist_cases },
    { "make_fake_type", run_make_fake_type_cases },
    { "find_my_close_unit", run_find_my_close_unit_cases },
    { "get_next_active_unit", run_get_next_active_unit_cases },
    { "set_see", run_set_see_cases },
    { "menace", run_menace_cases },
};
const unsigned plans_and_orders_runner_count =
    sizeof plans_and_orders_runners / sizeof plans_and_orders_runners[0];
