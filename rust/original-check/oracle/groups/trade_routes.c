/* trade_routes.c -- oracle runners for prices in Europe, the removal of a trade route, and
 * some small routines about buildings, orders and the computer's strategies.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define PRICE_NATION_PATTERN_SALT 179
#define GOODS_KIND_COUNT 16

/* Before each case the European powers hold their pattern.
 * case: the European power to make current, the goods, the byte the goods' price holds when
 *       the goods are one of the sixteen kinds (16-bit each)
 * answer: every byte of the European powers */
static void run_price_cases(void (*change_price)(int))
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation),
                          PRICE_NATION_PATTERN_SALT);
        if (arguments[1] >= 0 && arguments[1] < GOODS_KIND_COUNT)
            g_nations[arguments[0]].price[arguments[1]] = (signed char)arguments[2];
        set_europe(arguments[0]);
        change_price(arguments[1]);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

static void run_market_price_fall_cases(void) { run_price_cases(market_price_fall); }
static void run_market_price_rise_cases(void) { run_price_cases(market_price_rise); }

#define BUILDING_COUNT 42

/* case: for each building the building it is built up into (one signed byte each), then the
 *       building (16-bit)
 * answer: the routine's result (16-bit) */
static void run_top_building_cases(void)
{
    signed char greater_buildings[BUILDING_COUNT];
    i16 building;
    int index;

    while (read_exactly(greater_buildings, sizeof greater_buildings)
           && read_exactly(&building, sizeof building)) {
        for (index = 0; index < BUILDING_COUNT; index++)
            g_buildings[index].next_level = greater_buildings[index];
        write_i16(top_building(building));
    }
}

#define NOT_STORED (-9)

/* Before each case both places the routine can store into hold NOT_STORED.
 * case: whether the first place is handed over, whether the second is (16-bit each)
 * answer: the routine's result, the first place, the second place (16-bit each) */
static void run_food_box_size_cases(void)
{
    i16 arguments[2];
    int first;
    int second;

    while (read_exactly(arguments, sizeof arguments)) {
        first = NOT_STORED;
        second = NOT_STORED;
        write_i16(food_box_size(arguments[0] ? &first : 0, arguments[1] ? &second : 0));
        write_i16(first);
        write_i16(second);
    }
}

#define ORDERED_UNIT_COUNT 8
#define ORDERED_UNIT_PATTERN_SALT 181

/* Before each case the first ORDERED_UNIT_COUNT units hold their pattern.
 * case: the unit the player is giving orders to (16-bit)
 * answer: every byte of the first ORDERED_UNIT_COUNT units */
static void run_clear_selected_orders_cases(void)
{
    i16 selected_unit;

    while (read_exactly(&selected_unit, sizeof selected_unit)) {
        fill_with_pattern(g_units, ORDERED_UNIT_COUNT * sizeof(Unit), ORDERED_UNIT_PATTERN_SALT);
        g_game.selected_unit = selected_unit;
        clear_selected_orders();
        write_exactly(g_units, ORDERED_UNIT_COUNT * sizeof(Unit));
    }
}

#define STRATEGY_PATTERN_SALT 191
#define STRATEGY_COUNT (EUROPEAN_NATION_COUNT * 16)

/* Before each case the strategies hold their pattern.
 * case: the European power (16-bit)
 * answer: every byte of the strategies */
static void run_clear_strategy_row_cases(void)
{
    i16 nation;

    while (read_exactly(&nation, sizeof nation)) {
        fill_with_pattern(g_strategies, STRATEGY_COUNT * sizeof(Plan), STRATEGY_PATTERN_SALT);
        clear_strategy_row(nation);
        write_exactly(g_strategies, STRATEGY_COUNT * sizeof(Plan));
    }
}

#define ROUTED_UNIT_COUNT 8
#define ROUTE_TABLE_CAPACITY 12
#define UNIT_TYPE_COUNT 24
#define REMOVED_ROUTE_PATTERN_SALT 193

struct routed_unit {
    unsigned char owner_and_flags;
    unsigned char type;
    unsigned char orders;
    unsigned char route_and_stop;
};

struct route_removal {
    i16 nation_on_turn;
    i16 unit_count;
    i16 route_count;
    i16 route;
    struct routed_unit units[ROUTED_UNIT_COUNT];
    unsigned char holds[UNIT_TYPE_COUNT];
};

/* Before each case the routes hold their pattern.
 * case: the nation on turn, the number of units, the number of routes, the route to remove
 *       (16-bit each); for each of the first ROUTED_UNIT_COUNT units its owner and flags,
 *       its type, its orders and the byte its route and stop share; then the holds of each
 *       unit type (one byte each)
 * answer: for each of those units its orders and the byte its route and stop share, then
 *         every byte of the routes and the number of routes (16-bit) */
static void run_route_remove_cases(void)
{
    struct route_removal removal;
    int index;

    while (read_exactly(&removal, sizeof removal)) {
        fill_with_pattern(g_routes, ROUTE_TABLE_CAPACITY * sizeof(RouteRec),
                          REMOVED_ROUTE_PATTERN_SALT);
        g_game.turn_nation = removal.nation_on_turn;
        g_game.unit_count = removal.unit_count;
        g_game.trade_route_count = removal.route_count;
        for (index = 0; index < ROUTED_UNIT_COUNT; index++) {
            g_units[index].flags = removal.units[index].owner_and_flags;
            g_units[index].type = removal.units[index].type;
            g_units[index].orders = removal.units[index].orders;
            g_units[index].spec = (char)removal.units[index].route_and_stop;
        }
        for (index = 0; index < UNIT_TYPE_COUNT; index++)
            g_unit_types[index].holds = removal.holds[index];
        route_remove(removal.route);
        for (index = 0; index < ROUTED_UNIT_COUNT; index++) {
            write_exactly(&g_units[index].orders, 1);
            write_exactly(&g_units[index].spec, 1);
        }
        write_exactly(g_routes, ROUTE_TABLE_CAPACITY * sizeof(RouteRec));
        write_i16(g_game.trade_route_count);
    }
}

struct stop_removal {
    i16 nation_on_turn;
    i16 unit_count;
    i16 route;
    i16 stop_count;
    i16 stop;
    struct routed_unit units[ROUTED_UNIT_COUNT];
    unsigned char holds[UNIT_TYPE_COUNT];
};

/* Before each case the routes hold their pattern.
 * case: the nation on turn, the number of units, the route to make current, the number of
 *       stops that route is given, the stop to remove (16-bit each); the units and the
 *       holds as for route_remove
 * answer: for each of those units the byte its route and stop share, then every byte of
 *         the routes */
static void run_kill_dest_cases(void)
{
    struct stop_removal removal;
    int index;

    while (read_exactly(&removal, sizeof removal)) {
        fill_with_pattern(g_routes, ROUTE_TABLE_CAPACITY * sizeof(RouteRec),
                          REMOVED_ROUTE_PATTERN_SALT);
        g_game.turn_nation = removal.nation_on_turn;
        g_game.unit_count = removal.unit_count;
        for (index = 0; index < ROUTED_UNIT_COUNT; index++) {
            g_units[index].flags = removal.units[index].owner_and_flags;
            g_units[index].type = removal.units[index].type;
            g_units[index].orders = removal.units[index].orders;
            g_units[index].spec = (char)removal.units[index].route_and_stop;
        }
        for (index = 0; index < UNIT_TYPE_COUNT; index++)
            g_unit_types[index].holds = removal.holds[index];
        g_cur_route = removal.route;
        g_cur_route_rec = &g_routes[removal.route];
        g_cur_route_rec->count = (unsigned char)removal.stop_count;
        kill_dest(removal.stop);
        for (index = 0; index < ROUTED_UNIT_COUNT; index++)
            write_exactly(&g_units[index].spec, 1);
        write_exactly(g_routes, ROUTE_TABLE_CAPACITY * sizeof(RouteRec));
    }
}

#define NAMED_COLONY_COUNT 48
#define NAME_LETTER_COUNT 26
#define NATION_TEXT_COUNT 8
#define BYTES_PER_NATION_TEXT 3
#define NAME_ANSWER_BYTES 8
#define NAMED_COLONY_PATTERN_SALT 61

/* Before each case the routes and the colonies hold their patterns; colony c is then named
 * with two letters, a capital that goes round the alphabet with c and a small one that
 * counts the rounds, and stored text n is "N" and the digit n.
 * case: the route to make current, the stop asked for, the colony that stop is given, the
 *       nation on turn, then the number of the text that names each European power (16-bit
 *       each)
 * answer: the name, in NAME_ANSWER_BYTES bytes filled up with zeros */
static void run_dest_name_cases(void)
{
    static char pool[NATION_TEXT_COUNT * BYTES_PER_NATION_TEXT];
    i16 arguments[4];
    i16 nation_names[EUROPEAN_NATION_COUNT];
    int index;

    for (index = 0; index < NATION_TEXT_COUNT; index++) {
        pool[index * BYTES_PER_NATION_TEXT] = 'N';
        pool[index * BYTES_PER_NATION_TEXT + 1] = (char)('0' + index);
        pool[index * BYTES_PER_NATION_TEXT + 2] = 0;
    }
    g_text_pool.ptr = pool;
    g_text_count = NATION_TEXT_COUNT;
    while (read_exactly(arguments, sizeof arguments)
           && read_exactly(nation_names, sizeof nation_names)) {
        char answer[NAME_ANSWER_BYTES] = { 0 };
        char *name;

        fill_with_pattern(g_routes, ROUTE_TABLE_CAPACITY * sizeof(RouteRec),
                          REMOVED_ROUTE_PATTERN_SALT);
        fill_with_pattern(g_colonies, NAMED_COLONY_COUNT * sizeof(Colony),
                          NAMED_COLONY_PATTERN_SALT);
        for (index = 0; index < NAMED_COLONY_COUNT; index++) {
            g_colonies[index].name[0] = (char)('A' + index % NAME_LETTER_COUNT);
            g_colonies[index].name[1] = (char)('a' + index / NAME_LETTER_COUNT);
            g_colonies[index].name[2] = 0;
        }
        g_cur_route_rec = &g_routes[arguments[0]];
        g_cur_route_rec->stops[arguments[1]].colony = arguments[2];
        g_game.turn_nation = arguments[3];
        for (index = 0; index < EUROPEAN_NATION_COUNT; index++)
            g_nation_name_word[index] = nation_names[index];
        name = dest_name(arguments[1]);
        for (index = 0; index < NAME_ANSWER_BYTES - 1 && name[index] != 0; index++)
            answer[index] = name[index];
        write_exactly(answer, sizeof answer);
    }
}

const struct oracle_runner trade_routes_runners[] = {
    { "dest_name", run_dest_name_cases },
    { "market_price_fall", run_market_price_fall_cases },
    { "market_price_rise", run_market_price_rise_cases },
    { "top_building", run_top_building_cases },
    { "food_box_size", run_food_box_size_cases },
    { "clear_selected_orders", run_clear_selected_orders_cases },
    { "clear_strategy_row", run_clear_strategy_row_cases },
    { "route_remove", run_route_remove_cases },
    { "kill_dest", run_kill_dest_cases },
};
const unsigned trade_routes_runner_count =
    sizeof trade_routes_runners / sizeof trade_routes_runners[0];
