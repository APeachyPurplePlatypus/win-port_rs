/* map_planes.c -- oracle runners for the routines that read and change the map's four planes
 * of one byte for each square.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define PLANE_COUNT 4
#define PLANE_BYTES 4176
#define MAP_PLANE_PATTERN_SALT 211

extern unsigned char map_get(int x, int y);
extern unsigned char feature_get(int x, int y);
extern unsigned char continent_get(int x, int y);
extern unsigned char continent_at(int x, int y);
extern unsigned char site_get(int x, int y);
extern unsigned char *map_loc(int x, int y);
extern unsigned char *feature_loc(int x, int y);
extern unsigned char *continent_loc(int x, int y);
extern unsigned char *site_loc(int x, int y);
extern void feature_set(int x, int y, int mask, int on);
extern int map_plane1_test_bits(int x, int y, unsigned char mask);
extern void square_region_set(int x, int y, int region);
extern void site_routine(void);
extern int terrain_is_ocean(int x, int y);
extern int land_region_at(int x, int y);

__attribute__((weak)) MapSize g_map_size;

static unsigned char planes[PLANE_COUNT][PLANE_BYTES];

/* The stand-in for locking a block of memory: a plane's handle is its number plus one. */
__attribute__((weak)) void *MSHLock(int handle)
{
    return planes[handle - 1];
}

/* Every plane holds its pattern, the pattern of plane N salted with the shared salt plus N.
 * A plane the case leaves unlocked has no pointer yet, so the routine locks it itself. */
static void prepare_planes(int width, int height, int are_locked)
{
    int plane;

    for (plane = 0; plane < PLANE_COUNT; plane++)
        fill_with_pattern(planes[plane], PLANE_BYTES, MAP_PLANE_PATTERN_SALT + (unsigned)plane);
    g_map_size.w = width;
    g_map_size.h = height;
    g_plane0_handle = 1;
    g_plane1_handle = 2;
    g_plane2_handle = 3;
    g_plane3_handle = 4;
    g_plane0 = are_locked ? planes[0] : 0;
    g_plane1 = are_locked ? planes[1] : 0;
    g_plane2 = are_locked ? planes[2] : 0;
    g_plane3 = are_locked ? planes[3] : 0;
}

/* case: the map's width and height, the column, the row, whether the planes are already
 *       locked (16-bit each)
 * answer: the routine's result (one byte) */
static void run_square_reader_cases(unsigned char (*read_square)(int, int))
{
    i16 arguments[5];
    unsigned char result;

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], arguments[4]);
        result = read_square(arguments[2], arguments[3]);
        write_exactly(&result, sizeof result);
    }
}

static void run_map_get_cases(void) { run_square_reader_cases(map_get); }
static void run_feature_get_cases(void) { run_square_reader_cases(feature_get); }
static void run_continent_get_cases(void) { run_square_reader_cases(continent_get); }
static void run_continent_at_cases(void) { run_square_reader_cases(continent_at); }
static void run_site_get_cases(void) { run_square_reader_cases(site_get); }

/* case: as for the readers
 * answer: how far into its plane the routine's result points (32-bit) */
static void run_square_pointer_cases(unsigned char *(*point_at_square)(int, int), int plane)
{
    i16 arguments[5];
    i32 position;

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], arguments[4]);
        position = (i32)(point_at_square(arguments[2], arguments[3]) - planes[plane]);
        write_exactly(&position, sizeof position);
    }
}

static void run_map_loc_cases(void) { run_square_pointer_cases(map_loc, 0); }
static void run_feature_loc_cases(void) { run_square_pointer_cases(feature_loc, 1); }
static void run_continent_loc_cases(void) { run_square_pointer_cases(continent_loc, 2); }
static void run_site_loc_cases(void) { run_square_pointer_cases(site_loc, 3); }

/* case: the map's width and height, the column, the row, the bits, whether to set them
 *       (16-bit each)
 * answer: the feature plane's bytes afterwards */
static void run_feature_set_cases(void)
{
    i16 arguments[6];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        feature_set(arguments[2], arguments[3], arguments[4], arguments[5]);
        write_exactly(planes[1], PLANE_BYTES);
    }
}

/* case: the map's width and height, the column, the row, the bits (16-bit each)
 * answer: one byte of truth */
static void run_map_plane1_test_bits_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        write_truth(map_plane1_test_bits(arguments[2], arguments[3],
                                         (unsigned char)arguments[4]));
    }
}

/* case: the map's width and height, the column, the row, the region (16-bit each)
 * answer: the continent plane's bytes afterwards */
static void run_square_region_set_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        square_region_set(arguments[2], arguments[3], arguments[4]);
        write_exactly(planes[2], PLANE_BYTES);
    }
}

/* site_routine takes nothing and changes nothing, so all this shows is that it returns.
 * case: one byte
 * answer: the same byte, written after the call */
static void run_site_routine_cases(void)
{
    unsigned char marker;

    while (read_exactly(&marker, sizeof marker)) {
        site_routine();
        write_exactly(&marker, sizeof marker);
    }
}

/* Puts the case's terrain byte on the case's square when the square is on the map. */
static void prepare_terrain_case(const i16 *arguments)
{
    prepare_planes(arguments[0], arguments[1], 1);
    if (arguments[2] >= 0 && arguments[2] < arguments[0] && arguments[3] >= 0
        && arguments[3] < arguments[1])
        planes[0][arguments[2] + arguments[3] * arguments[0]] = (unsigned char)arguments[4];
}

/* case: the map's width and height, the column, the row, the square's terrain byte (16-bit
 *       each)
 * answer: one byte of truth */
static void run_terrain_is_ocean_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_terrain_case(arguments);
        write_truth(terrain_is_ocean(arguments[2], arguments[3]));
    }
}

/* case: as for terrain_is_ocean
 * answer: the routine's result (16-bit) */
static void run_land_region_at_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_terrain_case(arguments);
        write_i16(land_region_at(arguments[2], arguments[3]));
    }
}

const struct oracle_runner map_planes_runners[] = {
    { "map_get", run_map_get_cases },
    { "map_loc", run_map_loc_cases },
    { "feature_get", run_feature_get_cases },
    { "feature_loc", run_feature_loc_cases },
    { "feature_set", run_feature_set_cases },
    { "map_plane1_test_bits", run_map_plane1_test_bits_cases },
    { "continent_get", run_continent_get_cases },
    { "continent_loc", run_continent_loc_cases },
    { "continent_at", run_continent_at_cases },
    { "square_region_set", run_square_region_set_cases },
    { "site_get", run_site_get_cases },
    { "site_loc", run_site_loc_cases },
    { "site_routine", run_site_routine_cases },
    { "terrain_is_ocean", run_terrain_is_ocean_cases },
    { "land_region_at", run_land_region_at_cases },
};
const unsigned map_planes_runner_count = sizeof map_planes_runners / sizeof map_planes_runners[0];
