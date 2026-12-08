/* docks_and_sites.c -- oracle runners for who next appears on a power's docks, what can be
 * bought there, where a colony's buildings are drawn, and the order of a colony's people.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define PURCHASE_COUNT 6
#define PURCHASE_PATTERN_SALT 271

/* Before each case the six purchases hold their pattern.
 * case: the first byte, the kind of unit, the price, the cut in tax, the fourth byte, the
 *       entry (16-bit each)
 * answer: every byte of the six purchases */
static void run_setup_purchase_cases(void)
{
    i16 arguments[6];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_recruit, PURCHASE_COUNT * sizeof(Recruit), PURCHASE_PATTERN_SALT);
        setup_purchase(arguments[0], arguments[1], arguments[2], arguments[3], arguments[4],
                       arguments[5]);
        write_exactly(g_recruit, PURCHASE_COUNT * sizeof(Recruit));
    }
}

#define DOCKS_GAME_PATTERN_SALT 277

/* Before each case the game's record holds its pattern.
 * case: the nation whose view is shown (16-bit)
 * answer: every byte of the game's record */
static void run_strategy_routine_cases(void)
{
    i16 view_nation;

    while (read_exactly(&view_nation, sizeof view_nation)) {
        fill_with_pattern(&g_game, sizeof g_game, DOCKS_GAME_PATTERN_SALT);
        g_game.view_nation = view_nation;
        strategy_routine();
        write_exactly(&g_game, sizeof g_game);
    }
}

#define BUILDING_COUNT 42
#define SITE_KIND_COUNT 16
#define SITE_COUNT 15
#define SITE_KIND_BAND_COUNT 5
#define BUILDING_BITS_BYTE_COUNT 6
#define SITE_PATTERN_SALT 281

static const unsigned char first_site_of_kind[SITE_KIND_BAND_COUNT] = { 0, 7, 11, 13, 14 };
static const unsigned char site_count_of_kind[SITE_KIND_BAND_COUNT] = { 7, 4, 2, 1, 1 };

struct layout_case {
    i32 ticks;
    i32 seed_base;
    i16 x;
    i16 y;
    i16 colony;
    unsigned char building_bits[BUILDING_BITS_BYTE_COUNT];
    signed char families[BUILDING_COUNT];
    signed char kinds[BUILDING_COUNT];
};

/* Before each case the kinds of the places, the places of the lines and the buildings drawn
 * hold one pattern, one after the other, and the places of each kind are the 1995 program's.
 * case: the tick count the clock reports, the number colonies are reseeded from (32-bit
 *       each), the colony's column, its row, the colony (16-bit each), the buildings it
 *       has, a bit each (six bytes), then each building's family and kind (one signed byte
 *       each)
 * answer: the kind of each place (16 bytes), the place of each line and the building at
 *         each place (15 bytes each), then the generator's state (32-bit) */
static void run_layout_cases(void (*lay_out)(void))
{
    struct layout_case given;
    int building;

    while (read_exactly(&given.ticks, sizeof given.ticks)
           && read_exactly(&given.seed_base, sizeof given.seed_base)
           && read_exactly(&given.x, 3 * sizeof(i16))
           && read_exactly(given.building_bits, sizeof given.building_bits)
           && read_exactly(given.families, sizeof given.families)
           && read_exactly(given.kinds, sizeof given.kinds)) {
        fill_with_pattern(g_site_kind, SITE_KIND_COUNT, SITE_PATTERN_SALT);
        fill_with_pattern(g_site_slot, SITE_COUNT, SITE_PATTERN_SALT + 1);
        fill_with_pattern(g_site_building, SITE_COUNT, SITE_PATTERN_SALT + 2);
        __builtin_memcpy(g_kind_base, first_site_of_kind, sizeof first_site_of_kind);
        __builtin_memcpy(g_kind_count, site_count_of_kind, sizeof site_count_of_kind);
        for (building = 0; building < BUILDING_COUNT; building++) {
            g_buildings[building].family = given.families[building];
            g_buildings[building].kind = given.kinds[building];
        }
        ticks_to_report = given.ticks;
        g_seed_base = given.seed_base;
        g_cur_colony_idx = given.colony;
        g_cur_colony_rec = &g_colonies[given.colony];
        g_cur_colony_rec->x = (unsigned char)given.x;
        g_cur_colony_rec->y = (unsigned char)given.y;
        __builtin_memcpy(g_cur_colony_rec->flags, given.building_bits,
                         BUILDING_BITS_BYTE_COUNT);
        lay_out();
        write_exactly(g_site_kind, SITE_KIND_COUNT);
        write_exactly(g_site_slot, SITE_COUNT);
        write_exactly(g_site_building, SITE_COUNT);
        write_generator_state();
    }
}

static void run_make_building_table_cases(void) { run_layout_cases(make_building_table); }
static void run_compute_colony_screen_cases(void) { run_layout_cases(compute_colony_screen); }

#define DOCKS_PLACE_COUNT 3
#define FATHER_BYTES 4

struct docks_case {
    u32 generator;
    i16 is_from_pool;
    i16 nation;
    i16 control;
    i16 difficulty;
    unsigned char docks[DOCKS_PLACE_COUNT];
    unsigned char recruit_generator;
    unsigned char recruit_shift;
    unsigned char father_bits[FATHER_BYTES];
};

/* case: the generator's state (32-bit), whether the recruit comes from the pool, the
 *       current European power, who controls it, the level of difficulty (16-bit each),
 *       the specialities on the power's docks (three bytes), the state of its own
 *       generator, the number added to its draws, and the founding fathers it has, a bit
 *       each (four bytes)
 * answer: the routine's result, the state of the power's generator (one byte each), then
 *         the generator's state (32-bit) */
static void run_fill_docks_cases(void)
{
    struct docks_case given;
    unsigned char recruit;

    while (read_exactly(&given.generator, sizeof given.generator)
           && read_exactly(&given.is_from_pool, 4 * sizeof(i16))
           && read_exactly(given.docks, sizeof given.docks)
           && read_exactly(&given.recruit_generator, 1)
           && read_exactly(&given.recruit_shift, 1)
           && read_exactly(given.father_bits, sizeof given.father_bits)) {
        generator_state = given.generator;
        g_cur_nation = given.nation;
        g_cur_nation_rec = &g_nations[given.nation];
        g_nation_text[given.nation].control = (signed char)given.control;
        g_game.difficulty = (unsigned char)given.difficulty;
        __builtin_memcpy(g_cur_nation_rec->recruit, given.docks, sizeof given.docks);
        g_cur_nation_rec->seed = given.recruit_generator;
        g_cur_nation_rec->seed_add = given.recruit_shift;
        __builtin_memcpy(g_cur_nation_rec->father_bits, given.father_bits,
                         sizeof given.father_bits);
        recruit = fill_docks(given.is_from_pool);
        write_exactly(&recruit, 1);
        write_exactly(&g_cur_nation_rec->seed, 1);
        write_generator_state();
    }
}

/* case: every byte of the current colony, then the colonist picked on the colony screen and
 *       the current colony's record (16-bit each)
 * answer: every byte of the colony, then the colonist picked (16-bit) */
static void run_sort_colonists_by_profession_cases(void)
{
    Colony colony;
    i16 arguments[2];

    while (read_exactly(&colony, sizeof colony) && read_exactly(arguments, sizeof arguments)) {
        g_cur_colony_rec = &g_colonies[arguments[1]];
        *g_cur_colony_rec = colony;
        g_selected_colonist = arguments[0];
        sort_colonists_by_profession();
        write_exactly(g_cur_colony_rec, sizeof colony);
        write_i16(g_selected_colonist);
    }
}

const struct oracle_runner docks_and_sites_runners[] = {
    { "setup_purchase", run_setup_purchase_cases },
    { "strategy_routine", run_strategy_routine_cases },
    { "make_building_table", run_make_building_table_cases },
    { "compute_colony_screen", run_compute_colony_screen_cases },
    { "fill_docks", run_fill_docks_cases },
    { "sort_colonists_by_profession", run_sort_colonists_by_profession_cases },
};
const unsigned docks_and_sites_runner_count =
    sizeof docks_and_sites_runners / sizeof docks_and_sites_runners[0];
