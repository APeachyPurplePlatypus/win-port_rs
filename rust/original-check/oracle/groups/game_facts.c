/* game_facts.c -- oracle runners for small routines about the year, the bells a nation
 * needs, founding fathers and treaties, a route stop's orders, terrain, where a unit is, the
 * units on a square, and 32-bit minimum and maximum.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define GAME_FACTS_NATION_PATTERN_SALT 173
#define GAME_FACTS_TRIBE_PATTERN_SALT 59
#define TRIBE_COUNT 8
#define UNIT_TYPE_COUNT 24
#define CHAINED_UNIT_COUNT 8
#define EUROPE 999
#define NOTHING_NOTED (-9)

/* case: the nation, the level of difficulty, the year, the game's flags, the fathers the
 *       nation has, then who controls each European nation (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_freedom_level_cases(void)
{
    i16 arguments[5 + EUROPEAN_NATION_COUNT];
    int nation;

    while (read_exactly(arguments, sizeof arguments)) {
        g_game.difficulty = (unsigned char)arguments[1];
        g_game.year = arguments[2];
        g_game.game_flags = arguments[3];
        g_nations[arguments[0]].fathers = (unsigned char)arguments[4];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_text[nation].control = (signed char)arguments[5 + nation];
        write_i16(freedom_level(arguments[0]));
    }
}

/* case: the year (16-bit)
 * answer: the routine's result (16-bit) */
static void run_Century_cases(void)
{
    i16 year;

    while (read_exactly(&year, sizeof year)) {
        g_game.year = year;
        write_i16(Century());
    }
}

/* case: the unit, the colony, the unit's x, y and flags byte, the colony's x and y, which a
 *       case about Europe does not use (16-bit each)
 * answer: one byte of truth */
static void run_in_port_cases(void)
{
    i16 arguments[7];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments)) {
        unit = &g_units[arguments[0]];
        unit->x = (unsigned char)arguments[2];
        unit->y = (unsigned char)arguments[3];
        unit->flags = (unsigned char)arguments[4];
        if (arguments[1] != EUROPE) {
            g_colonies[arguments[1]].x = (unsigned char)arguments[5];
            g_colonies[arguments[1]].y = (unsigned char)arguments[6];
        }
        write_truth(in_port(arguments[0], arguments[1]));
    }
}

/* The next two take two 32-bit numbers.
 * case: the two numbers (32-bit each)
 * answer: the routine's result (32-bit) */
static void run_long_choice_cases(long (*choose)(long, long))
{
    i32 numbers[2];
    i32 chosen;

    while (read_exactly(numbers, sizeof numbers)) {
        chosen = choose(numbers[0], numbers[1]);
        write_exactly(&chosen, sizeof chosen);
    }
}

static void run_max_long_cases(void) { run_long_choice_cases(max_long_1018_b375); }
static void run_min_long_cases(void) { run_long_choice_cases(min_long_1018_b3a3); }

static void fill_patterned_nations(void)
{
    fill_with_pattern(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation),
                      GAME_FACTS_NATION_PATTERN_SALT);
}

/* The European nations' records hold their pattern before each case.
 * case: the nation, the father, whether the nation is to have him (16-bit each)
 * answer: every byte of the European nations' records */
static void run_set_father_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_nations();
        set_father(arguments[0], arguments[1], arguments[2]);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

/* The European nations' and the tribes' records hold their patterns before each case.
 * case: the nation, the other nation, the treaty (16-bit each)
 * answer: the routine's result (16-bit), then every byte of the European nations' records
 *         and of the tribes' */
static void run_set_treaty_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_nations();
        fill_with_pattern(g_tribes, TRIBE_COUNT * sizeof(Tribe), GAME_FACTS_TRIBE_PATTERN_SALT);
        write_i16(set_treaty(arguments[0], arguments[1], arguments[2]));
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
        write_exactly(g_tribes, TRIBE_COUNT * sizeof(Tribe));
    }
}

/* The European nations' records hold their pattern before each case.
 * case: the nation (16-bit), the gold it has, the amount to add (32-bit each)
 * answer: every byte of the European nations' records */
static void run_add_gold_cases(void)
{
    i16 nation;
    i32 amounts[2];

    while (read_exactly(&nation, sizeof nation) && read_exactly(amounts, sizeof amounts)) {
        fill_patterned_nations();
        g_nations[nation].gold = amounts[0];
        add_gold(nation, amounts[1]);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

/* The European nations' and the tribes' records hold their patterns before each case.
 * case: the nation, the other nation, the terms (16-bit each)
 * answer: the routine's result (16-bit), then every byte of the European nations' records
 *         and of the tribes' */
static void run_treaty_change_cases(int (*change_treaty)(int, int, int))
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_nations();
        fill_with_pattern(g_tribes, TRIBE_COUNT * sizeof(Tribe), GAME_FACTS_TRIBE_PATTERN_SALT);
        write_i16(change_treaty(arguments[0], arguments[1], arguments[2]));
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
        write_exactly(g_tribes, TRIBE_COUNT * sizeof(Tribe));
    }
}

/* case: as for add_gold, the amount being taken
 * answer: as for add_gold */
static void run_subtract_gold_cases(void)
{
    i16 nation;
    i32 amounts[2];

    while (read_exactly(&nation, sizeof nation) && read_exactly(amounts, sizeof amounts)) {
        fill_patterned_nations();
        g_nations[nation].gold = amounts[0];
        subtract_gold(nation, amounts[1]);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

static void run_treaty_on_cases(void) { run_treaty_change_cases(treaty_on); }
static void run_treaty_off_cases(void) { run_treaty_change_cases(treaty_off); }

/* case: the route and the stop to make current, the byte the stop's order counts hold, the
 *       routine's two arguments (16-bit each)
 * answer: the byte the stop's order counts hold afterwards */
static void run_set_num_orders_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        g_cur_route_stop->rest[0] = (char)arguments[2];
        set_num_orders(arguments[3], arguments[4]);
        write_exactly(&g_cur_route_stop->rest[0], 1);
    }
}

/* case: the route and the stop to make current, the byte the stop's order counts hold, the
 *       colony (16-bit each)
 * answer: every byte of the stop */
static void run_new_dest_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        g_cur_route_stop->rest[0] = (char)arguments[2];
        new_dest(arguments[3]);
        write_exactly(g_cur_route_stop, sizeof *g_cur_route_stop);
    }
}

/* case: the route and the stop to make current, the order (16-bit each)
 * answer: how far past the start of the stop the routine's result points (16-bit) */
static void run_orders_pointer_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        write_i16((int)(orders_pointer(arguments[2]) - (char *)g_cur_route_stop));
    }
}

/* case: a map square's terrain byte, as the int the routine takes (16-bit)
 * answer: the routine's result (16-bit) */
static void run_terrain_type_cases(void)
{
    i16 terrain;

    while (read_exactly(&terrain, sizeof terrain))
        write_i16(terrain_type(terrain));
}

/* Before each case the three values the routine sets hold NOTHING_NOTED.
 * case: the column, the row (16-bit each)
 * answer: the three values (16-bit each) */
static void run_arm_indians_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_pending_flag = NOTHING_NOTED;
        g_pending_col = NOTHING_NOTED;
        g_pending_row = NOTHING_NOTED;
        arm_indians(arguments[0], arguments[1]);
        write_i16(g_pending_flag);
        write_i16(g_pending_col);
        write_i16(g_pending_row);
    }
}

/* free_galleon changes nothing, so all this shows is that it returns.
 * case: one byte
 * answer: the same byte, written after the call */
static void run_free_galleon_cases(void)
{
    unsigned char marker;

    while (read_exactly(&marker, sizeof marker)) {
        free_galleon(marker);
        write_exactly(&marker, sizeof marker);
    }
}

/* The start of every case about the units on a square: every byte of the first
 * CHAINED_UNIT_COUNT units that the case does not give is zero.
 *   for each of the first CHAINED_UNIT_COUNT units the unit above it, the unit below it and
 *   its type (16-bit each), then the cargo slots and the picture of every unit type (one
 *   byte each), then the unit and the routine's other argument (16-bit each) */
struct square_case {
    i16 units[CHAINED_UNIT_COUNT][3];
    unsigned char type_holds[UNIT_TYPE_COUNT];
    unsigned char type_icons[UNIT_TYPE_COUNT];
    i16 unit;
    i16 argument;
};

static int read_square_case(struct square_case *square_case)
{
    int index;

    if (!read_exactly(square_case, sizeof *square_case))
        return 0;
    __builtin_memset(g_units, 0, CHAINED_UNIT_COUNT * sizeof(Unit));
    for (index = 0; index < CHAINED_UNIT_COUNT; index++) {
        g_units[index].link = square_case->units[index][0];
        g_units[index].link2 = square_case->units[index][1];
        g_units[index].type = (unsigned char)square_case->units[index][2];
    }
    for (index = 0; index < UNIT_TYPE_COUNT; index++) {
        g_unit_types[index].holds = square_case->type_holds[index];
        g_unit_types[index].icon = square_case->type_icons[index];
    }
    return 1;
}

/* case: a square case; the other argument is the number among the units without cargo slots
 * answer: the unit (16-bit) */
static void run_nth_noncarrier_cases(void)
{
    struct square_case square_case;

    while (read_square_case(&square_case))
        write_i16(nth_noncarrier_in_chain(square_case.unit, square_case.argument));
}

/* case: a square case; the other argument is whether a ship is wanted
 * answer: the unit the routine hands back, then its picture (16-bit each) */
static void run_pick_ship_in_chain_cases(void)
{
    struct square_case square_case;
    int shown_unit;
    int icon;

    while (read_square_case(&square_case)) {
        shown_unit = NOTHING_NOTED;
        icon = pick_ship_in_chain(square_case.unit, square_case.argument, &shown_unit);
        write_i16(shown_unit);
        write_i16(icon);
    }
}

const struct oracle_runner game_facts_runners[] = {
    { "freedom_level", run_freedom_level_cases },
    { "Century", run_Century_cases },
    { "in_port", run_in_port_cases },
    { "max_long_1018_b375", run_max_long_cases },
    { "min_long_1018_b3a3", run_min_long_cases },
    { "set_father", run_set_father_cases },
    { "set_treaty", run_set_treaty_cases },
    { "add_gold", run_add_gold_cases },
    { "subtract_gold", run_subtract_gold_cases },
    { "treaty_on", run_treaty_on_cases },
    { "treaty_off", run_treaty_off_cases },
    { "set_num_orders", run_set_num_orders_cases },
    { "new_dest", run_new_dest_cases },
    { "orders_pointer", run_orders_pointer_cases },
    { "terrain_type", run_terrain_type_cases },
    { "arm_indians", run_arm_indians_cases },
    { "free_galleon", run_free_galleon_cases },
    { "nth_noncarrier_in_chain", run_nth_noncarrier_cases },
    { "pick_ship_in_chain", run_pick_ship_in_chain_cases },
};
const unsigned game_facts_runner_count =
    sizeof game_facts_runners / sizeof game_facts_runners[0];
