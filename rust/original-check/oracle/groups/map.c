/* map.c -- oracle runners for the routines that test a square against the map's size and measure
 * between two squares.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The original defines this in load_map_file, which is not linked here. */
__attribute__((weak)) MapSize g_map_size;

/* case: map width, map height, x, y (16-bit each)
 * answer: 1 when the square is on the map, else 0 (one byte) */
static void run_on_map_cases(void)
{
    i16 square[2];
    unsigned char is_on_map;

    while (read_exactly(&g_map_size, sizeof g_map_size) && read_exactly(square, sizeof square)) {
        is_on_map = (unsigned char)(on_map(square[0], square[1]) != 0);
        write_exactly(&is_on_map, sizeof is_on_map);
    }
}

/* case: map width, map height, x, y (16-bit each)
 * answer: 1 when the square is anywhere on the map, else 0 (one byte) */
static void run_map_index_in_range_cases(void)
{
    i16 square[2];

    while (read_exactly(&g_map_size, sizeof g_map_size) && read_exactly(square, sizeof square))
        write_truth(map_index_in_range(square[0], square[1]));
}

/* case: the first square's x and y, the second square's x and y (16-bit each)
 * answer: the distance (16-bit) */
static void run_map_dist_cases(void)
{
    i16 squares[4];

    while (read_exactly(squares, sizeof squares))
        write_i16(map_dist(squares[0], squares[1], squares[2], squares[3]));
}

const struct oracle_runner map_runners[] = {
    { "on_map", run_on_map_cases },
    { "map_index_in_range", run_map_index_in_range_cases },
    { "map_dist", run_map_dist_cases },
};
const unsigned map_runner_count = sizeof map_runners / sizeof map_runners[0];
