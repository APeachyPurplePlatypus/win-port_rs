/* market.c -- oracle runners for the routines that give Europe's prices for goods.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The nation table holds its pattern.
 * case: the European power to make current, the goods (16-bit each)
 * answer: the price Europe pays (16-bit) */
static void run_europe_bid_price_cases(void)
{
    i16 arguments[2];

    fill_read_only_tables();
    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_nation_rec = &g_nations[arguments[0]];
        write_i16(europe_bid_price(arguments[1]));
    }
}

/* case: the European power to make current, the goods, the byte that power's price for the
 *       goods holds, the byte the goods' spread holds (16-bit each)
 * answer: the price Europe asks (16-bit) */
static void run_europe_ask_price_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_nation_rec = &g_nations[arguments[0]];
        g_cur_nation_rec->price[arguments[1]] = (signed char)arguments[2];
        g_goods[arguments[1]].spread = (signed char)arguments[3];
        write_i16(europe_ask_price(arguments[1]));
    }
}

const struct oracle_runner market_runners[] = {
    { "europe_bid_price", run_europe_bid_price_cases },
    { "europe_ask_price", run_europe_ask_price_cases },
};
const unsigned market_runner_count = sizeof market_runners / sizeof market_runners[0];
