/* saved_game.c -- oracle runner for the routine that writes the game to a saved-game file.
 *
 * The runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layout is written above it. See oracle_support.h.
 */
#include "oracle_support.h"

#define SAVED_GAME_PATTERN_SALT 229
#define PATTERNED_RECORD_COUNT 4
#define PLANE_BYTES 64
#define STREAM_BYTES 8192
#define UNSET_BYTES_FROM_THE_END (0x378 + 2 + 4 + 4)
#define UNSET_BYTE_COUNT 4
#define FILE_NAME "GAME01.SAV"
#define SAVE_VERSION 0x49

/* From files.c. */
extern void answer_file_calls_with(i32 answer);
extern void write_file_calls_noted(void);
extern void collect_writes_into(unsigned char *bytes, long capacity);
extern long collected_write_count(void);

/* Globals the generated list of globals lacks. */
__attribute__((weak)) unsigned char g_nation_unit_count[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_colony_count[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_free_colonists[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_pop_by_nation[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_population[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_land_strength[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_cargo_capacity[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_ship_count[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_armed_ships[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_ai_military_target[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_strength[EUROPEAN_NATION_COUNT];
__attribute__((weak)) i16 g_cursor_x;
__attribute__((weak)) i16 g_cursor_y;

static unsigned char planes[4][PLANE_BYTES];
static unsigned char stream[STREAM_BYTES];

/* The salt for the next global filled; see fill_saved_globals. The addresses are taken in
 * code, not kept in a table, so that the linker relocates those of the globals it aliases. */
static unsigned next_salt;

static void fill_next(void *bytes, unsigned long byte_count)
{
    fill_with_pattern(bytes, byte_count, next_salt++);
}

/* Every global the routine writes, in the order it writes them; each is filled with the
 * pattern salted with SAVED_GAME_PATTERN_SALT plus its place in this list. */
static void fill_saved_globals(void)
{
    next_salt = SAVED_GAME_PATTERN_SALT;
    fill_next(&g_game, sizeof g_game);
    fill_next(g_nation_text, EUROPEAN_NATION_COUNT * sizeof g_nation_text[0]);
    fill_next(g_rec6_78e0, sizeof g_rec6_78e0);
    fill_next(g_colonies, PATTERNED_RECORD_COUNT * sizeof g_colonies[0]);
    fill_next(g_units, PATTERNED_RECORD_COUNT * sizeof g_units[0]);
    fill_next(g_nations, EUROPEAN_NATION_COUNT * sizeof g_nations[0]);
    fill_next(g_settlements, PATTERNED_RECORD_COUNT * sizeof g_settlements[0]);
    fill_next(g_tribes, 8 * sizeof g_tribes[0]);
    fill_next(g_leader_traits, EUROPEAN_NATION_COUNT * sizeof g_leader_traits[0]);
    fill_next(g_nation_unit_count, EUROPEAN_NATION_COUNT);
    fill_next(g_nation_colony_count, EUROPEAN_NATION_COUNT);
    fill_next(g_nation_free_colonists, EUROPEAN_NATION_COUNT);
    fill_next(g_pop_by_nation, EUROPEAN_NATION_COUNT);
    fill_next(g_nation_population, EUROPEAN_NATION_COUNT);
    fill_next(g_nation_land_strength, EUROPEAN_NATION_COUNT);
    fill_next(g_nation_cargo_capacity, EUROPEAN_NATION_COUNT);
    fill_next(g_nation_ship_count, EUROPEAN_NATION_COUNT);
    fill_next(g_military_power, EUROPEAN_NATION_COUNT * sizeof g_military_power[0]);
    fill_next(g_nation_armed_ships, EUROPEAN_NATION_COUNT);
    fill_next(g_ai_military_target, EUROPEAN_NATION_COUNT);
    fill_next(g_nation_strength, EUROPEAN_NATION_COUNT);
    fill_next(g_unit_tally, EUROPEAN_NATION_COUNT * sizeof g_unit_tally[0]);
    fill_next(g_region_settlements, 16);
    fill_next(g_region_flags, 16);
    fill_next(g_region_unit_count, EUROPEAN_NATION_COUNT * 16);
    fill_next(g_region_colony_count, EUROPEAN_NATION_COUNT * 16);
    fill_next(g_nation_region_strength, EUROPEAN_NATION_COUNT * 16);
    fill_next(g_region_population, EUROPEAN_NATION_COUNT * 16);
    fill_next(g_nation_region, EUROPEAN_NATION_COUNT * 16);
    fill_next(g_region_attack, EUROPEAN_NATION_COUNT * 16);
    fill_next(g_avg_colony_size, sizeof g_avg_colony_size);
    fill_next(&g_show_icon_counts, 1);
    fill_next(g_tribe_strength, 8);
    fill_next(g_tribe_pop, 8);
    fill_next(g_tribe_settlement_count, 8);
    fill_next(g_tribe_region, 8 * 16);
    fill_next(&g_cursor_x, 2);
    fill_next(&g_cursor_y, 2);
    fill_next(&g_zoom, 2);
    fill_next(&g_map_center_x, 2);
    fill_next(&g_map_center_y, 2);
    fill_next(planes[0], PLANE_BYTES);
    fill_next(planes[1], PLANE_BYTES);
    fill_next(planes[2], PLANE_BYTES);
    fill_next(planes[3], PLANE_BYTES);
    fill_next(g_coarse_grid_sea, sizeof g_coarse_grid_sea);
    fill_next(g_coarse_grid_land, sizeof g_coarse_grid_land);
    fill_next(g_region_farmland, 16);
    fill_next(g_region_size, sizeof g_region_size);
    fill_next(&g_seed_base, 4);
    fill_next(&g_scenery_seed, 2);
    fill_next(g_routes, 12 * sizeof g_routes[0]);
}

/* Every global the routine writes holds its pattern (see fill_saved_globals); the name and
 * the version are those of the 1995 program's data, and every file call answers 1.
 * case: the colonies, units and settlements counted in the game header, the map's width and
 *       height, the bytes of each map plane in use (16-bit each), the clock's ticks (32-bit)
 * answer: the routine's result (16-bit), what the file calls left noted (see files.c), how
 *         many bytes were written (32-bit), the first STREAM_BYTES of them with nought after
 *         the last and nought in place of the UNSET_BYTE_COUNT bytes the routine never sets
 *         (UNSET_BYTES_FROM_THE_END from the end), then the generator's state afterwards */
static void run_save_game_cases(void)
{
    i16 arguments[6];
    i32 ticks;
    i32 written;
    char name[] = FILE_NAME;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(&ticks, sizeof ticks)) {
        fill_saved_globals();
        __builtin_memcpy(g_save_magic, "COLONIZE", 9);
        g_save_version = SAVE_VERSION;
        g_game.colony_count = arguments[0];
        g_game.unit_count = arguments[1];
        g_game.settlement_count = arguments[2];
        g_map_size.w = arguments[3];
        g_map_size.h = arguments[4];
        g_map_bytes = (unsigned short)arguments[5];
        g_plane0 = planes[0];
        g_plane1 = planes[1];
        g_plane2 = planes[2];
        g_plane3 = planes[3];
        ticks_to_report = ticks;
        generator_state = 0;
        __builtin_memset(stream, 0, sizeof stream);
        answer_file_calls_with(1);
        collect_writes_into(stream, STREAM_BYTES);
        write_i16(save_game(name));
        written = (i32)collected_write_count();
        collect_writes_into(0, 0);
        if (written >= UNSET_BYTES_FROM_THE_END && written <= STREAM_BYTES)
            __builtin_memset(stream + written - UNSET_BYTES_FROM_THE_END, 0, UNSET_BYTE_COUNT);
        write_file_calls_noted();
        write_exactly(&written, sizeof written);
        write_exactly(stream, sizeof stream);
        write_generator_state();
    }
}

extern void perform_save(int slot);

extern void autosave(void);

/* Every global the routine writes holds its pattern, the game header's counts and the map
 * planes' bytes in use are nought, the map is 58 by 72, the clock is at nought and every
 * file call answers 1. */
static void prepare_small_save(void)
{
    fill_saved_globals();
    __builtin_memcpy(g_save_magic, "COLONIZE", 9);
    g_save_version = SAVE_VERSION;
    g_game.colony_count = 0;
    g_game.unit_count = 0;
    g_game.settlement_count = 0;
    g_map_size.w = 58;
    g_map_size.h = 72;
    g_map_bytes = 0;
    g_plane0 = planes[0];
    g_plane1 = planes[1];
    g_plane2 = planes[2];
    g_plane3 = planes[3];
    ticks_to_report = 0;
    generator_state = 0;
    answer_file_calls_with(1);
    collect_writes_into(stream, STREAM_BYTES);
}

/* answer: what the file calls left noted (see files.c), then how many bytes were written
 *         (32-bit) */
static void write_small_save(void)
{
    i32 written = (i32)collected_write_count();

    collect_writes_into(0, 0);
    write_file_calls_noted();
    write_exactly(&written, sizeof written);
}

/* The game is saved as prepare_small_save leaves it.
 * case: the slot, the player's nation and the year (16-bit each)
 * answer: see write_small_save */
static void run_perform_save_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_small_save();
        g_game.player_nation = arguments[1];
        g_game.year = arguments[2];
        perform_save(arguments[0]);
        write_small_save();
    }
}

/* The game is saved as prepare_small_save leaves it.
 * case: the player's nation, the year, the season and the count of turns played (16-bit
 *       each)
 * answer: see write_small_save */
static void run_autosave_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_small_save();
        g_game.player_nation = arguments[0];
        g_game.year = arguments[1];
        g_game.season = arguments[2];
        g_game.turn_counter = arguments[3];
        autosave();
        write_small_save();
    }
}

const struct oracle_runner saved_game_runners[] = {
    { "save_game", run_save_game_cases },
    { "perform_save", run_perform_save_cases },
    { "autosave", run_autosave_cases },
};
const unsigned saved_game_runner_count = sizeof saved_game_runners / sizeof saved_game_runners[0];
