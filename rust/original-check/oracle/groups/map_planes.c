/* map_planes.c -- oracle runners for the routines that address and read the map's planes,
 * and for the distance between two squares.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The original defines this in load_map_file, which is not linked here. */
__attribute__((weak)) MapSize g_map_size;

#define PLANE_COUNT 4
/* As many squares as the original allocates for its large map. */
#define PLANE_BYTES 12000
#define TERRAIN_PATTERN_SALT 11
#define FEATURE_PATTERN_SALT 67
#define CONTINENT_PATTERN_SALT 131
#define SITE_PATTERN_SALT 193
#define FIRST_PLANE_HANDLE 1

static unsigned char plane_bytes[PLANE_COUNT][PLANE_BYTES];

/* Stand-in for the memory manager's lock: a plane's handle gives that plane's bytes. */
__attribute__((weak)) void *MSHLock(int handle)
{
    return plane_bytes[handle - FIRST_PLANE_HANDLE];
}

/* Every plane holds its own pattern and is not locked yet, so the first case of a runner
 * locks the plane it reads and the later cases find it locked. */
static void set_up_unlocked_planes(void)
{
    fill_with_pattern(plane_bytes[0], PLANE_BYTES, TERRAIN_PATTERN_SALT);
    fill_with_pattern(plane_bytes[1], PLANE_BYTES, FEATURE_PATTERN_SALT);
    fill_with_pattern(plane_bytes[2], PLANE_BYTES, CONTINENT_PATTERN_SALT);
    fill_with_pattern(plane_bytes[3], PLANE_BYTES, SITE_PATTERN_SALT);
    g_plane0_handle = FIRST_PLANE_HANDLE;
    g_plane1_handle = FIRST_PLANE_HANDLE + 1;
    g_plane2_handle = FIRST_PLANE_HANDLE + 2;
    g_plane3_handle = FIRST_PLANE_HANDLE + 3;
    g_plane0 = 0;
    g_plane1 = 0;
    g_plane2 = 0;
    g_plane3 = 0;
}

/* The tests send only squares whose byte is inside the plane.
 * case: map width, map height, x, y (16-bit each)
 * answer: how many bytes into the plane the square's byte is (16-bit), then that byte */
static void run_loc_cases(unsigned char *(*locate)(int, int), const unsigned char *plane)
{
    i16 square[2];
    unsigned char *located;

    set_up_unlocked_planes();
    while (read_exactly(&g_map_size, sizeof g_map_size) && read_exactly(square, sizeof square)) {
        located = locate(square[0], square[1]);
        write_i16((int)(located - plane));
        write_exactly(located, 1);
    }
}

static void run_map_loc_cases(void) { run_loc_cases(map_loc, plane_bytes[0]); }
static void run_feature_loc_cases(void) { run_loc_cases(feature_loc, plane_bytes[1]); }
static void run_continent_loc_cases(void) { run_loc_cases(continent_loc, plane_bytes[2]); }
static void run_site_loc_cases(void) { run_loc_cases(site_loc, plane_bytes[3]); }

/* case: map width, map height, x, y (16-bit each)
 * answer: the byte the routine gives */
static void run_get_cases(unsigned char (*get)(int, int))
{
    i16 square[2];
    unsigned char value;

    set_up_unlocked_planes();
    while (read_exactly(&g_map_size, sizeof g_map_size) && read_exactly(square, sizeof square)) {
        value = get(square[0], square[1]);
        write_exactly(&value, sizeof value);
    }
}

static void run_map_get_cases(void) { run_get_cases(map_get); }
static void run_feature_get_cases(void) { run_get_cases(feature_get); }
static void run_site_get_cases(void) { run_get_cases(site_get); }

/* case: x1, y1, x2, y2 (16-bit each)
 * answer: the distance (16-bit) */
static void run_map_dist_cases(void)
{
    i16 squares[4];

    while (read_exactly(squares, sizeof squares))
        write_i16(map_dist(squares[0], squares[1], squares[2], squares[3]));
}

const struct oracle_runner map_planes_runners[] = {
    { "map_loc", run_map_loc_cases },
    { "map_get", run_map_get_cases },
    { "feature_loc", run_feature_loc_cases },
    { "feature_get", run_feature_get_cases },
    { "continent_loc", run_continent_loc_cases },
    { "site_loc", run_site_loc_cases },
    { "site_get", run_site_get_cases },
    { "map_dist", run_map_dist_cases },
};
const unsigned map_planes_runner_count = sizeof map_planes_runners / sizeof map_planes_runners[0];
