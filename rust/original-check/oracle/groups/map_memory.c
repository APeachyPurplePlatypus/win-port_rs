/* map_memory.c -- oracle runners for the routines that give the map's planes their memory
 * and lock and unlock it.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define PLANE_COUNT 4
#define PLANE_BYTES 64
#define PLANE_PATTERN_SALT 517
#define PLANE_HANDLE 9
#define MAP_BYTES_NOT_SET 0x5a5a5a5a
#define VIEW_NOT_SET 0x7777

extern int allocate_map_memory(int big);
extern void map_plane0_lock(void);
extern void map_plane1_lock(void);
extern void map_plane2_lock(void);
extern void map_plane3_lock(void);
extern void map_plane3_unlock(void);
extern void map_free(void);
extern void feature_free(void);
extern void continent_free(void);

static unsigned char planes[PLANE_COUNT][PLANE_BYTES];

static unsigned char **plane_pointers[PLANE_COUNT] = { &g_plane0, &g_plane1, &g_plane2,
                                                       &g_plane3 };
static short *plane_handles[PLANE_COUNT] = { &g_plane0_handle, &g_plane1_handle,
                                             &g_plane2_handle, &g_plane3_handle };

static void set_planes_apart(void)
{
    int plane;

    for (plane = 0; plane < PLANE_COUNT; plane++) {
        *plane_pointers[plane] = 0;
        *plane_handles[plane] = 0;
    }
}

/* Before each case no plane has a block, and the count of bytes and the view hold values
 * no case gives. Whatever handle the host's stand-in gives, locking it finds memory.
 * case:   the map's width and height, and whether the map is the big one (16-bit each)
 * answer: what the routine gives (16-bit), the bytes each plane takes (32-bit), the view's
 *         width and height (16-bit each), and for each plane whether it has a block and
 *         whether the block is locked in place (one byte each) */
static void run_allocate_map_memory_cases(void)
{
    struct {
        i16 width;
        i16 height;
        i16 big;
    } given;
    int plane;
    int handle;

    for (handle = 1; handle < MEMORY_HANDLE_COUNT; handle++)
        memory_by_handle[handle] = planes;
    while (read_exactly(&given, sizeof given)) {
        set_planes_apart();
        g_map_bytes = MAP_BYTES_NOT_SET;
        g_view_px_w = VIEW_NOT_SET;
        g_view_px_h = VIEW_NOT_SET;
        g_map_size.w = given.width;
        g_map_size.h = given.height;
        write_i16(allocate_map_memory(given.big));
        write_exactly(&g_map_bytes, 4);
        write_i16(g_view_px_w);
        write_i16(g_view_px_h);
        for (plane = 0; plane < PLANE_COUNT; plane++) {
            unsigned char has_block = *plane_handles[plane] != 0;
            unsigned char is_locked = *plane_pointers[plane] != 0;

            write_exactly(&has_block, 1);
            write_exactly(&is_locked, 1);
        }
    }
}

/* The planes hold their pattern before each case, each with its block and locked where the
 * case says.
 * case:   for each plane whether it is locked (one byte each)
 * answer: the planes' bytes */
static void run_plane_cases(void (*lock_or_unlock)(void))
{
    unsigned char locked[PLANE_COUNT];
    int plane;

    memory_by_handle[PLANE_HANDLE] = planes;
    while (read_exactly(locked, sizeof locked)) {
        fill_with_pattern(planes, sizeof planes, PLANE_PATTERN_SALT);
        for (plane = 0; plane < PLANE_COUNT; plane++) {
            *plane_handles[plane] = PLANE_HANDLE;
            *plane_pointers[plane] = locked[plane] ? planes[plane] : 0;
        }
        lock_or_unlock();
        write_exactly(planes, sizeof planes);
    }
}

static void run_map_plane0_lock_cases(void) { run_plane_cases(map_plane0_lock); }
static void run_map_plane1_lock_cases(void) { run_plane_cases(map_plane1_lock); }
static void run_map_plane2_lock_cases(void) { run_plane_cases(map_plane2_lock); }
static void run_map_plane3_lock_cases(void) { run_plane_cases(map_plane3_lock); }
static void run_map_plane3_unlock_cases(void) { run_plane_cases(map_plane3_unlock); }
static void run_map_free_cases(void) { run_plane_cases(map_free); }
static void run_feature_free_cases(void) { run_plane_cases(feature_free); }
static void run_continent_free_cases(void) { run_plane_cases(continent_free); }

const struct oracle_runner map_memory_runners[] = {
    { "allocate_map_memory", run_allocate_map_memory_cases },
    { "map_plane0_lock", run_map_plane0_lock_cases },
    { "map_plane1_lock", run_map_plane1_lock_cases },
    { "map_plane2_lock", run_map_plane2_lock_cases },
    { "map_plane3_lock", run_map_plane3_lock_cases },
    { "map_plane3_unlock", run_map_plane3_unlock_cases },
    { "map_free", run_map_free_cases },
    { "feature_free", run_feature_free_cases },
    { "continent_free", run_continent_free_cases },
};
const unsigned map_memory_runner_count = sizeof map_memory_runners / sizeof map_memory_runners[0];
