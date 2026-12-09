/* europe_trade.c -- oracle runners for what trading in Europe does to the markets, the
 * ranking of the European powers, the custom house's goods, the pictures already shown, and
 * where a unit waiting on the docks is drawn.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define EUROPE_TRADE_NATION_PATTERN_SALT 191
#define EUROPE_TRADE_COLONY_PATTERN_SALT 193
#define EUROPE_TRADE_GAME_PATTERN_SALT 197
#define PATTERNED_COLONY_COUNT 4
#define NOT_SET 0x5a5a

/* Two globals the generated list of globals lacks. */
__attribute__((weak)) unsigned char g_nation_population[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_colony_count[EUROPEAN_NATION_COUNT];

extern void traffic_to_europe(int good, int amount);
extern void traffic_from_europe(int good, int amount);
extern int cargo_from_europe(int unit, int good, int want);
extern void get_unit_loc(int index, int x, int *band, int *pos, int *row_y, int *p6, int *p7);
extern int woodcut_get(int n);
extern int custom_sell(int n);
extern void custom_set(int bit, int on);
extern void set_ranks(void);

/* Before each case the nation table holds its pattern.
 * case: the goods, the amount, the current nation, the level of difficulty, the goods'
 *       shift, the nation's tax, the nation's price for the goods, the goods' spread, then
 *       who controls each European nation (16-bit each)
 * answer: the nation table's bytes afterwards */
#define TRADE_ARGUMENT_COUNT (8 + EUROPEAN_NATION_COUNT)

static int read_trade_case(i16 *arguments)
{
    int nation;

    if (!read_exactly(arguments, TRADE_ARGUMENT_COUNT * sizeof *arguments))
        return 0;
    fill_with_pattern(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation),
                      EUROPE_TRADE_NATION_PATTERN_SALT);
    g_cur_nation = arguments[2];
    g_cur_nation_rec = &g_nations[arguments[2]];
    g_game.difficulty = (unsigned char)arguments[3];
    g_goods[arguments[0]].shift = (unsigned char)arguments[4];
    g_cur_nation_rec->tax = (signed char)arguments[5];
    g_cur_nation_rec->price[arguments[0]] = (signed char)arguments[6];
    g_goods[arguments[0]].spread = (signed char)arguments[7];
    for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
        g_nation_text[nation].control = (signed char)arguments[8 + nation];
    return 1;
}

static void run_traffic_cases(void (*record_trade)(int, int))
{
    i16 arguments[TRADE_ARGUMENT_COUNT];

    while (read_trade_case(arguments)) {
        record_trade(arguments[0], arguments[1]);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

static void run_traffic_to_europe_cases(void) { run_traffic_cases(traffic_to_europe); }
static void run_traffic_from_europe_cases(void) { run_traffic_cases(traffic_from_europe); }

#define BUYING_UNIT 2
#define BUYING_UNIT_TYPE 14
#define GOLD_BEFORE_BUYING 5000

/* Every byte of the buying unit that the case does not give is zero, and the buying nation
 * has GOLD_BEFORE_BUYING.
 * case: a trade case, whose amount is the amount wanted; then the slots a unit of the buying
 *       unit's type has (16-bit)
 * answer: the routine's result (16-bit), the nation table's bytes, then the buying unit's */
static void run_cargo_from_europe_cases(void)
{
    i16 arguments[TRADE_ARGUMENT_COUNT];
    i16 slots_of_type;
    Unit *unit = &g_units[BUYING_UNIT];

    while (read_trade_case(arguments) && read_exactly(&slots_of_type, sizeof slots_of_type)) {
        __builtin_memset(unit, 0, sizeof *unit);
        unit->type = BUYING_UNIT_TYPE;
        g_unit_types[BUYING_UNIT_TYPE].holds = (unsigned char)slots_of_type;
        g_cur_nation_rec->gold = GOLD_BEFORE_BUYING;
        write_i16(cargo_from_europe(BUYING_UNIT, arguments[0], arguments[1]));
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
        write_exactly(unit, sizeof *unit);
    }
}

#define SELLING_UNIT_CARGO_BYTES 3
#define SELLING_UNIT_HOLD_BYTES 6

/* Before each case the nation table holds its pattern; the selling unit is cleared, then is
 * of type BUYING_UNIT_TYPE with every cargo slot holding the case's goods and amount.
 * case: a trade case as above whose amount is the most sold, then the slot, the slots in
 *       use, the amount every slot holds, the slots a unit of the type has (16-bit each)
 * answer: the routine's result, or NOT_SET for an unused slot, whose result is never set,
 *         and the amount the game noted, or NOT_SET (16-bit each), the nation table's bytes,
 *         then the unit's bytes */
static void run_cargo_to_europe_cases(void)
{
    i16 arguments[TRADE_ARGUMENT_COUNT];
    i16 hold[4];
    Unit *unit = &g_units[BUYING_UNIT];
    unsigned char goods_in_both_halves;
    int price;

    while (read_trade_case(arguments) && read_exactly(hold, sizeof hold)) {
        __builtin_memset(unit, 0, sizeof *unit);
        unit->type = BUYING_UNIT_TYPE;
        unit->cargo_count = (unsigned char)hold[1];
        goods_in_both_halves = (unsigned char)(arguments[0] | arguments[0] << 4);
        __builtin_memset(unit->cargo, goods_in_both_halves, SELLING_UNIT_CARGO_BYTES);
        __builtin_memset(unit->hold.amount, (unsigned char)hold[2], SELLING_UNIT_HOLD_BYTES);
        g_unit_types[BUYING_UNIT_TYPE].holds = (unsigned char)hold[3];
        g_cargo_amount = NOT_SET;
        price = cargo_to_europe(BUYING_UNIT, hold[0], arguments[1]);
        write_i16(g_cargo_amount == NOT_SET ? NOT_SET : price);
        write_i16(g_cargo_amount);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
        write_exactly(unit, sizeof *unit);
    }
}

#define UNIT_LOCATION_RESULT_COUNT 5

/* Before each case every result holds NOT_SET.
 * case: the unit's number, where its row starts (16-bit each)
 * answer: the row, the x, the y, the width, the height (16-bit each) */
static void run_get_unit_loc_cases(void)
{
    i16 arguments[2];
    int results[UNIT_LOCATION_RESULT_COUNT];
    int index;

    while (read_exactly(arguments, sizeof arguments)) {
        for (index = 0; index < UNIT_LOCATION_RESULT_COUNT; index++)
            results[index] = NOT_SET;
        get_unit_loc(arguments[0], arguments[1], &results[0], &results[1], &results[2],
                     &results[3], &results[4]);
        for (index = 0; index < UNIT_LOCATION_RESULT_COUNT; index++)
            write_i16(results[index]);
    }
}

#define WOODCUT_BYTES 4

/* The game's record holds its pattern, then the bytes of the case.
 * case: the picture's number (16-bit), the WOODCUT_BYTES bytes of pictures shown
 * answer: the routine's result (16-bit) */
static void run_woodcut_get_cases(void)
{
    i16 picture;
    unsigned char shown[WOODCUT_BYTES];

    fill_with_pattern(&g_game, sizeof g_game, EUROPE_TRADE_GAME_PATTERN_SALT);
    while (read_exactly(&picture, sizeof picture) && read_exactly(shown, sizeof shown)) {
        __builtin_memcpy(g_game.woodcuts_seen, shown, sizeof shown);
        write_i16(woodcut_get(picture));
    }
}

/* Before each case the game's record holds its pattern, then the bytes of the case.
 * case: the picture's number, whether it has been shown (16-bit each), the WOODCUT_BYTES
 *       bytes of pictures shown
 * answer: every byte of the game's record */
static void run_woodcut_set_cases(void)
{
    i16 arguments[2];
    unsigned char shown[WOODCUT_BYTES];

    while (read_exactly(arguments, sizeof arguments) && read_exactly(shown, sizeof shown)) {
        fill_with_pattern(&g_game, sizeof g_game, EUROPE_TRADE_GAME_PATTERN_SALT);
        __builtin_memcpy(g_game.woodcuts_seen, shown, sizeof shown);
        woodcut_set(arguments[0], arguments[1]);
        write_exactly(&g_game, sizeof g_game);
    }
}

static void fill_patterned_colonies(void)
{
    fill_with_pattern(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony),
                      EUROPE_TRADE_COLONY_PATTERN_SALT);
}

/* The first PATTERNED_COLONY_COUNT colonies hold their pattern.
 * case: the current colony, the goods (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_custom_sell_cases(void)
{
    i16 arguments[2];

    fill_patterned_colonies();
    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_colony_rec = &g_colonies[arguments[0]];
        write_i16(custom_sell(arguments[1]));
    }
}

/* Before each case the first PATTERNED_COLONY_COUNT colonies hold their pattern.
 * case: the current colony, the goods, whether they are sold (16-bit each)
 * answer: the bytes of those colonies afterwards */
static void run_custom_set_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_colonies();
        g_cur_colony_rec = &g_colonies[arguments[0]];
        custom_set(arguments[1], arguments[2]);
        write_exactly(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony));
    }
}

/* Before each case every rank and every place in the order holds NOT_SET.
 * case: each nation's colonists, each nation's colonies, each nation's military power
 *       (16-bit each), each nation's gold (32-bit each)
 * answer: the nations in order, then each nation's rank (16-bit each) */
static void run_set_ranks_cases(void)
{
    i16 counts[3 * EUROPEAN_NATION_COUNT];
    i32 gold[EUROPEAN_NATION_COUNT];
    int nation;

    while (read_exactly(counts, sizeof counts) && read_exactly(gold, sizeof gold)) {
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++) {
            g_nation_population[nation] = (unsigned char)counts[nation];
            g_nation_colony_count[nation] = (unsigned char)counts[EUROPEAN_NATION_COUNT + nation];
            g_military_power[nation] = (u16)counts[2 * EUROPEAN_NATION_COUNT + nation];
            g_nations[nation].gold = gold[nation];
            g_rank_ids[nation] = NOT_SET;
            g_rank[nation] = NOT_SET;
        }
        set_ranks();
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            write_i16(g_rank_ids[nation]);
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            write_i16((int)g_rank[nation]);
    }
}

const struct oracle_runner europe_trade_runners[] = {
    { "traffic_to_europe", run_traffic_to_europe_cases },
    { "traffic_from_europe", run_traffic_from_europe_cases },
    { "cargo_from_europe", run_cargo_from_europe_cases },
    { "cargo_to_europe", run_cargo_to_europe_cases },
    { "get_unit_loc", run_get_unit_loc_cases },
    { "woodcut_get", run_woodcut_get_cases },
    { "woodcut_set", run_woodcut_set_cases },
    { "custom_sell", run_custom_sell_cases },
    { "custom_set", run_custom_set_cases },
    { "set_ranks", run_set_ranks_cases },
};
const unsigned europe_trade_runner_count =
    sizeof europe_trade_runners / sizeof europe_trade_runners[0];
