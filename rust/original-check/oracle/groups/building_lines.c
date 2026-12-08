/* building_lines.c -- oracle runners for where a building stands in its line and on the
 * colony screen, and for some small routines: the order a colony builds in, the crosses an
 * immigrant takes, and a sort.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define BUILDING_COUNT 42
#define SITE_KIND_COUNT 16
#define SITE_COUNT 15
#define BUILDING_BITS_BYTE_COUNT 6
#define LINED_BUILDING_PATTERN_SALT 263
#define SITE_KIND_PATTERN_SALT 269

/* Before each case the buildings and the kinds of the lines hold their patterns.
 * case: the building, the building it is built up from, the other building that must
 *       stand, the building it is built up into, the line (16-bit each)
 * answer: every byte of the buildings, then the kind of each line (one byte each) */
static void run_setup_building_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_buildings, BUILDING_COUNT * sizeof(BuildingRec),
                          LINED_BUILDING_PATTERN_SALT);
        fill_with_pattern(g_site_kind, SITE_KIND_COUNT, SITE_KIND_PATTERN_SALT);
        setup_building(arguments[0], arguments[1], arguments[2], arguments[3], arguments[4]);
        write_exactly(g_buildings, BUILDING_COUNT * sizeof(BuildingRec));
        write_exactly(g_site_kind, SITE_KIND_COUNT);
    }
}

#define DOCKS_PURCHASE_COUNT 6
#define DOCKS_PURCHASE_PATTERN_SALT 281
#define A_HANDLE 0x5a5a

__attribute__((weak)) int g_seam_handle;

/* Before each case the buildings, the kinds of the lines and what the docks sell hold their
 * patterns, and the handle of the block the map pictures' makers share is A_HANDLE.
 * case: one byte, which nothing reads
 * answer: every byte of the buildings, the kind of each line (one byte each), every byte
 *         of what the docks sell, then one byte of truth: whether the handle is still set */
static void run_init_data_cases(void)
{
    unsigned char unread;

    while (read_exactly(&unread, sizeof unread)) {
        fill_with_pattern(g_buildings, BUILDING_COUNT * sizeof(BuildingRec),
                          LINED_BUILDING_PATTERN_SALT);
        fill_with_pattern(g_site_kind, SITE_KIND_COUNT, SITE_KIND_PATTERN_SALT);
        fill_with_pattern(g_recruit, DOCKS_PURCHASE_COUNT * sizeof(Recruit),
                          DOCKS_PURCHASE_PATTERN_SALT);
        g_seam_handle = A_HANDLE;
        init_data();
        write_exactly(g_buildings, BUILDING_COUNT * sizeof(BuildingRec));
        write_exactly(g_site_kind, SITE_KIND_COUNT);
        write_exactly(g_recruit, DOCKS_PURCHASE_COUNT * sizeof(Recruit));
        write_truth(g_seam_handle != 0);
    }
}

struct site_case {
    unsigned char building_bits[BUILDING_BITS_BYTE_COUNT];
    signed char lesser_buildings[BUILDING_COUNT];
    signed char families[BUILDING_COUNT];
    signed char site_slots[SITE_COUNT];
    signed char site_buildings[SITE_COUNT];
    i16 building;
    i16 colony;
};

/* case: the buildings the colony has, a bit each (six bytes); for each building the
 *       building it is built up from and its line (one signed byte each); for each line its
 *       place on the colony screen, and for each place the building drawn there (one signed
 *       byte each); then the building and the colony the game was last asked for (16-bit
 *       each)
 * answer: the routine's result (16-bit) */
static void run_site_cases(int (*find_site)(int))
{
    struct site_case given;
    int building;

    while (read_exactly(&given, sizeof given)) {
        for (building = 0; building < BUILDING_COUNT; building++) {
            g_buildings[building].prev_level = given.lesser_buildings[building];
            g_buildings[building].family = given.families[building];
        }
        __builtin_memcpy(g_site_slot, given.site_slots, SITE_COUNT);
        __builtin_memcpy(g_site_building, given.site_buildings, SITE_COUNT);
        g_cur_colony_idx = given.colony;
        __builtin_memcpy(g_colonies[given.colony].flags, given.building_bits,
                         BUILDING_BITS_BYTE_COUNT);
        write_i16(find_site(given.building));
    }
}

static void run_building_class_if_own_cases(void) { run_site_cases(building_class_if_own); }
static void run_building_class_value_cases(void) { run_site_cases(building_class_value); }

/* case: the tick count the clock reports, the number every colony's order is reseeded
 *       from (32-bit each), then the colony's column, its row and the current colony's
 *       record (16-bit each)
 * answer: generator state afterwards (32-bit) */
static void run_reset_building_sequence_cases(void)
{
    i32 seeds[2];
    i16 arguments[3];

    while (read_exactly(seeds, sizeof seeds) && read_exactly(arguments, sizeof arguments)) {
        ticks_to_report = seeds[0];
        g_seed_base = seeds[1];
        g_cur_colony_rec = &g_colonies[arguments[2]];
        g_cur_colony_rec->x = (unsigned char)arguments[0];
        g_cur_colony_rec->y = (unsigned char)arguments[1];
        reset_building_sequence();
        write_generator_state();
    }
}

#define PEOPLED_UNIT_COUNT 8
#define PEOPLED_COLONY_COUNT 3
#define UNIT_TYPE_COUNT 24
#define RATE_BEFORE 0x5a5a

/* case: every byte of the first PEOPLED_UNIT_COUNT units, each type of unit's job as a
 *       colonist (one signed byte each), every byte of the first PEOPLED_COLONY_COUNT
 *       colonies; then the nation, the number of colonies, the number of units, the current
 *       European power, the level of difficulty, the flags of each European power and who
 *       controls each (16-bit each)
 * answer: the routine's result, then the number it notes, RATE_BEFORE beforehand (16-bit
 *         each) */
static void run_europe_religious_threshold_cases(void)
{
    i16 arguments[5 + 2 * EUROPEAN_NATION_COUNT];
    int nation;
    int rate;

    while (read_exactly(g_units, PEOPLED_UNIT_COUNT * sizeof(Unit))
           && read_exactly(g_unit_type_class, UNIT_TYPE_COUNT)
           && read_exactly(g_colonies, PEOPLED_COLONY_COUNT * sizeof(Colony))
           && read_exactly(arguments, sizeof arguments)) {
        g_game.colony_count = arguments[1];
        g_game.unit_count = arguments[2];
        g_cur_nation = arguments[3];
        g_game.difficulty = (unsigned char)arguments[4];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++) {
            g_nations[nation].flags = (unsigned char)arguments[5 + nation];
            g_nation_text[nation].control =
                (signed char)arguments[5 + EUROPEAN_NATION_COUNT + nation];
        }
        rate = RATE_BEFORE;
        write_i16(europe_religious_threshold(arguments[0], &rate));
        write_i16(rate);
    }
}

#define SORTED_PAIR_COUNT 8

/* case: the number of pairs to sort (16-bit), then the items and the keys (one signed byte
 *       each)
 * answer: the items, then the keys */
static void run_sort_pairs_by_key_cases(void)
{
    i16 count;
    char items[SORTED_PAIR_COUNT];
    char keys[SORTED_PAIR_COUNT];

    while (read_exactly(&count, sizeof count) && read_exactly(items, sizeof items)
           && read_exactly(keys, sizeof keys)) {
        sort_pairs_by_key(count, items, keys);
        write_exactly(items, sizeof items);
        write_exactly(keys, sizeof keys);
    }
}

const struct oracle_runner building_lines_runners[] = {
    { "setup_building", run_setup_building_cases },
    { "init_data", run_init_data_cases },
    { "building_class_if_own", run_building_class_if_own_cases },
    { "building_class_value", run_building_class_value_cases },
    { "reset_building_sequence", run_reset_building_sequence_cases },
    { "europe_religious_threshold", run_europe_religious_threshold_cases },
    { "sort_pairs_by_key", run_sort_pairs_by_key_cases },
};
const unsigned building_lines_runner_count =
    sizeof building_lines_runners / sizeof building_lines_runners[0];
