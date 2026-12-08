/* game_brains.c -- oracle runners for the record of the routines that take the game through
 * its turns.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"

#define POWER_COUNT 4
#define GOODS_KIND_COUNT 16
#define GOODS_VALUE_PATTERN_SALT 89
#define ORDERED_UNIT_PATTERN_SALT 97
#define ORDERED_UNIT_COUNT 8
#define NOT_SET 0x5a5a

__attribute__((weak)) unsigned char g_goods_value[POWER_COUNT][GOODS_KIND_COUNT];
__attribute__((weak)) char g_loaded_flag;

/* The C reconstruction calls this after it writes the record's step; the 1995 program has
 * no such call. */
__attribute__((weak)) void w16_lockstep_step(void *brains)
{
    (void)brains;
}

static GameBrains brains;

static int read_brains(void)
{
    i16 numbers[6];

    if (!read_exactly(numbers, sizeof numbers))
        return 0;
    brains.f0 = numbers[0];
    brains.step = numbers[1];
    brains.phase = numbers[2];
    brains.awaiting_human = numbers[3];
    brains.nation = numbers[4];
    brains.unit_held = numbers[5];
    return 1;
}

static void write_brains(void)
{
    write_i16(brains.f0);
    write_i16(brains.step);
    write_i16(brains.phase);
    write_i16(brains.awaiting_human);
    write_i16(brains.nation);
    write_i16(brains.unit_held);
}

/* case: the record's six numbers (16-bit each)
 * answer: the six numbers afterwards */
static void run_GameBrains_Reset_cases(void)
{
    while (read_brains()) {
        GameBrains_Reset(&brains);
        write_brains();
    }
}

static void run_GameBrains_NextUnitTurn_cases(void)
{
    while (read_brains()) {
        GameBrains_NextUnitTurn(&brains);
        write_brains();
    }
}

/* Before each case what goods are worth holds its pattern, and the mark of a game under
 * way and the current power are NOT_SET.
 * case: the record's six numbers, whether the game was loaded (16-bit each), then each
 *       power's price of each kind of goods (one signed byte each)
 * answer: the six numbers afterwards, the mark of a game under way, the current power
 *         (16-bit each), then what each kind of goods is worth to each power (one byte
 *         each) */
static void run_GameBrains_Init_cases(void)
{
    i16 is_loaded;
    signed char prices[POWER_COUNT][GOODS_KIND_COUNT];
    int power;

    while (read_brains() && read_exactly(&is_loaded, sizeof is_loaded)
           && read_exactly(prices, sizeof prices)) {
        for (power = 0; power < POWER_COUNT; power++)
            __builtin_memcpy(g_nations[power].price, prices[power], GOODS_KIND_COUNT);
        fill_with_pattern(g_goods_value, sizeof g_goods_value, GOODS_VALUE_PATTERN_SALT);
        g_loaded_flag = (char)is_loaded;
        g_game.game_in_progress = NOT_SET;
        g_cur_nation = NOT_SET;
        GameBrains_Init(&brains);
        write_brains();
        write_i16(g_game.game_in_progress);
        write_i16(g_cur_nation);
        write_exactly(g_goods_value, sizeof g_goods_value);
    }
}

/* Before each case the first ORDERED_UNIT_COUNT units hold their pattern.
 * case: the record's six numbers, the unit the player is giving orders to, the column and
 *       the row to go to (16-bit each)
 * answer: the routine's result (16-bit), the six numbers afterwards, then every byte of
 *         those units */
static void run_GameBrains_UnitGotoXY_cases(void)
{
    i16 arguments[3];

    while (read_brains() && read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_units, ORDERED_UNIT_COUNT * sizeof(Unit), ORDERED_UNIT_PATTERN_SALT);
        g_game.selected_unit = arguments[0];
        write_i16(GameBrains_UnitGotoXY(&brains, arguments[1], arguments[2]));
        write_brains();
        write_exactly(g_units, ORDERED_UNIT_COUNT * sizeof(Unit));
    }
}

const struct oracle_runner game_brains_runners[] = {
    { "GameBrains_Reset", run_GameBrains_Reset_cases },
    { "GameBrains_NextUnitTurn", run_GameBrains_NextUnitTurn_cases },
    { "GameBrains_Init", run_GameBrains_Init_cases },
    { "GameBrains_UnitGotoXY", run_GameBrains_UnitGotoXY_cases },
};
const unsigned game_brains_runner_count =
    sizeof game_brains_runners / sizeof game_brains_runners[0];
