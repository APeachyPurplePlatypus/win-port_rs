/* tribe_census.c -- oracle runner for the routine that counts a tribe afresh.
 *
 * The runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runner. See oracle_support.h.
 */
#include "oracle_support.h"

#define TRIBE_COUNT 8
#define REGION_COUNT 16
#define UNIT_TYPE_COUNT 24
#define COMBAT_SIDE_COUNT 2
#define CENSUS_MAP_WIDTH 8
#define CENSUS_MAP_HEIGHT 8
#define CENSUS_MAP_BYTES (CENSUS_MAP_WIDTH * CENSUS_MAP_HEIGHT)
#define CENSUS_SETTLEMENTS 6
#define CENSUS_UNITS 8
#define SETTLEMENT_PATTERN_SALT 29
#define UNIT_TYPE_PATTERN_SALT 149
#define SETTLEMENT_CURRENT_BEFORE 3
#define TRIBE_CURRENT_BEFORE 5
#define SETTLEMENT_ASKED_FOR_BEFORE -7

__attribute__((weak)) MapSize g_map_size;
__attribute__((weak)) unsigned char g_tribe_strength[TRIBE_COUNT];
__attribute__((weak)) unsigned char g_tribe_pop[TRIBE_COUNT];
__attribute__((weak)) unsigned char g_tribe_settlement_count[TRIBE_COUNT];
__attribute__((weak)) unsigned char g_tribe_region[TRIBE_COUNT][REGION_COUNT];
__attribute__((weak)) unsigned char g_region_settlements[REGION_COUNT];

extern void set_tribe(int tribe);

/* case:   the tribe, how many settlements and how many units there are (16-bit each); the
 *         terrain and the continents of a map of CENSUS_MAP_WIDTH by CENSUS_MAP_HEIGHT;
 *         for each of CENSUS_SETTLEMENTS settlements its column, row, owner and size; for
 *         each of CENSUS_UNITS units its column, row, kind, the byte its owner is in, its
 *         condition, how many cargoes it carries and its speciality; the attack strength
 *         of each kind of unit; and the byte every count holds beforehand (one byte each)
 * answer: each tribe's strength, people and settlements; each tribe's strength on each
 *         body of land; the settlements on each body of land (one byte each); the flags
 *         and the base strength noted for each side of a fight, the settlement and the
 *         tribe last asked for, and which settlement and which tribe are current (16-bit
 *         each) */
struct census_case {
    i16 tribe;
    i16 settlement_count;
    i16 unit_count;
    unsigned char terrain[CENSUS_MAP_BYTES];
    unsigned char continents[CENSUS_MAP_BYTES];
    struct {
        unsigned char x;
        unsigned char y;
        unsigned char owner;
        unsigned char size;
    } settlements[CENSUS_SETTLEMENTS];
    struct {
        unsigned char x;
        unsigned char y;
        unsigned char kind;
        unsigned char owner_and_flags;
        unsigned char condition;
        unsigned char cargo_count;
        unsigned char specialty;
    } units[CENSUS_UNITS];
    unsigned char attacks[UNIT_TYPE_COUNT];
    unsigned char counted_before;
} __attribute__((packed));

static unsigned char census_terrain[CENSUS_MAP_BYTES];
static unsigned char census_continents[CENSUS_MAP_BYTES];

static void set_up_census_case(const struct census_case *given)
{
    int index;

    g_map_size.w = CENSUS_MAP_WIDTH;
    g_map_size.h = CENSUS_MAP_HEIGHT;
    __builtin_memcpy(census_terrain, given->terrain, CENSUS_MAP_BYTES);
    __builtin_memcpy(census_continents, given->continents, CENSUS_MAP_BYTES);
    g_plane0 = census_terrain;
    g_plane2 = census_continents;

    fill_read_only_tables();
    fill_with_pattern(g_settlements, CENSUS_SETTLEMENTS * sizeof(Settlement),
                      SETTLEMENT_PATTERN_SALT);
    fill_with_pattern(g_unit_types, UNIT_TYPE_COUNT * sizeof(UnitType), UNIT_TYPE_PATTERN_SALT);
    g_game.settlement_count = given->settlement_count;
    g_game.unit_count = given->unit_count;
    for (index = 0; index < CENSUS_SETTLEMENTS; index++) {
        g_settlements[index].x = given->settlements[index].x;
        g_settlements[index].y = given->settlements[index].y;
        g_settlements[index].owner = given->settlements[index].owner;
        g_settlements[index].size = given->settlements[index].size;
    }
    for (index = 0; index < CENSUS_UNITS; index++) {
        g_units[index].x = given->units[index].x;
        g_units[index].y = given->units[index].y;
        g_units[index].type = given->units[index].kind;
        g_units[index].flags = given->units[index].owner_and_flags;
        g_units[index].flags2 = given->units[index].condition;
        g_units[index].cargo_count = given->units[index].cargo_count;
        g_units[index].spec = (char)given->units[index].specialty;
    }
    for (index = 0; index < UNIT_TYPE_COUNT; index++)
        g_unit_types[index].attack = given->attacks[index];

    __builtin_memset(g_tribe_strength, given->counted_before, sizeof g_tribe_strength);
    __builtin_memset(g_tribe_pop, given->counted_before, sizeof g_tribe_pop);
    __builtin_memset(g_tribe_settlement_count, given->counted_before,
                     sizeof g_tribe_settlement_count);
    __builtin_memset(g_tribe_region, given->counted_before, sizeof g_tribe_region);
    __builtin_memset(g_region_settlements, given->counted_before, sizeof g_region_settlements);
    for (index = 0; index < COMBAT_SIDE_COUNT; index++) {
        g_combat_flags[index] = 0;
        g_combat_str[index] = 0;
    }
    g_cur_settlement = SETTLEMENT_ASKED_FOR_BEFORE;
    g_cur_settlement_rec = &g_settlements[SETTLEMENT_CURRENT_BEFORE];
    set_tribe(TRIBE_CURRENT_BEFORE);
}

static void run_collect_indian_stats_cases(void)
{
    struct census_case given;
    int side;

    while (read_exactly(&given, sizeof given)) {
        set_up_census_case(&given);
        collect_indian_stats(given.tribe);
        write_exactly(g_tribe_strength, sizeof g_tribe_strength);
        write_exactly(g_tribe_pop, sizeof g_tribe_pop);
        write_exactly(g_tribe_settlement_count, sizeof g_tribe_settlement_count);
        write_exactly(g_tribe_region, sizeof g_tribe_region);
        write_exactly(g_region_settlements, sizeof g_region_settlements);
        for (side = 0; side < COMBAT_SIDE_COUNT; side++)
            write_i16(g_combat_flags[side]);
        for (side = 0; side < COMBAT_SIDE_COUNT; side++)
            write_i16(g_combat_str[side]);
        write_i16(g_cur_settlement);
        write_i16(g_cur_tribe);
        write_i16((int)(g_cur_settlement_rec - g_settlements));
        write_i16((int)(g_cur_tribe_rec - g_tribes));
    }
}

const struct oracle_runner tribe_census_runners[] = {
    { "collect_indian_stats", run_collect_indian_stats_cases },
};
const unsigned tribe_census_runner_count =
    sizeof tribe_census_runners / sizeof tribe_census_runners[0];
