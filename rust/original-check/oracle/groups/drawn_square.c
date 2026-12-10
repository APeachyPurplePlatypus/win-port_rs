/* drawn_square.c -- oracle runners for the routines that look at what lies around the map
 * square whose picture is being made.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"

#define DIRECTION_STEPS 9
#define PLANE_BYTES 64
#define CORNERS 4

__attribute__((weak)) MapSize g_map_size;
__attribute__((weak)) int g_map_mode;
__attribute__((weak)) signed char g_dir_dx[DIRECTION_STEPS];
__attribute__((weak)) signed char g_dir_dy[DIRECTION_STEPS];
__attribute__((weak)) unsigned char *g_tile_map_loc;
__attribute__((weak)) unsigned char *g_tile_feature_loc;
__attribute__((weak)) unsigned char *g_draw_map_loc;
__attribute__((weak)) unsigned char *g_draw_feature_loc;
__attribute__((weak)) unsigned char *g_draw_site_loc;
__attribute__((weak)) unsigned char g_draw_mask;
__attribute__((weak)) unsigned char g_tile_land_neighbours;
__attribute__((weak)) unsigned char g_tile_land_mask;
__attribute__((weak)) unsigned char g_tile_corner_bits[CORNERS];
__attribute__((weak)) unsigned char g_tile_terrain;
__attribute__((weak)) unsigned char g_tile_terrain_class;
__attribute__((weak)) unsigned char g_sq_land_neighbours;
__attribute__((weak)) unsigned char g_sq_land_mask;
__attribute__((weak)) unsigned char g_sq_corner_bits[CORNERS];
__attribute__((weak)) unsigned char g_sq_terrain;
__attribute__((weak)) unsigned char g_sq_class;
__attribute__((weak)) unsigned char *g_cur_cell;
__attribute__((weak)) unsigned char g_coast_edges[CORNERS];
__attribute__((weak)) unsigned char g_cell_terrain;
__attribute__((weak)) unsigned char g_cell_class;

/* case: the column step and the row step of each direction (one signed byte each); the
 *   map's width, the map mode, where in its plane each of the five places kept is (the
 *   single-square maker's terrain and features, then the region maker's terrain, features
 *   and sites) and two numbers the routine is given (16-bit each); the seen mask and the
 *   terrain each maker found before (one byte each); the terrain, the features and the
 *   sites
 * answer: the routine's result (16-bit), then for the single-square maker and for the
 *   region maker what a scan leaves: the count of land neighbours, their mask, the four
 *   corners, the terrain and its class (one byte each) */
struct square_case {
    signed char column_steps[DIRECTION_STEPS];
    signed char row_steps[DIRECTION_STEPS];
    i16 map_width;
    i16 map_mode;
    i16 positions[5];
    i16 arguments[2];
    unsigned char seen_mask;
    unsigned char terrain_found_before[2];
    unsigned char terrain[PLANE_BYTES];
    unsigned char features[PLANE_BYTES];
    unsigned char sites[PLANE_BYTES];
} __attribute__((packed));

static struct square_case square;

static int read_square_case(void)
{
    if (!read_exactly(&square, sizeof square))
        return 0;
    __builtin_memcpy(g_dir_dx, square.column_steps, DIRECTION_STEPS);
    __builtin_memcpy(g_dir_dy, square.row_steps, DIRECTION_STEPS);
    g_map_size.w = square.map_width;
    g_map_mode = square.map_mode;
    g_tile_map_loc = square.terrain + square.positions[0];
    g_tile_feature_loc = square.features + square.positions[1];
    g_draw_map_loc = square.terrain + square.positions[2];
    g_draw_feature_loc = square.features + square.positions[3];
    g_draw_site_loc = square.sites + square.positions[4];
    g_draw_mask = square.seen_mask;
    g_tile_land_neighbours = g_tile_land_mask = g_tile_terrain_class = 0;
    g_sq_land_neighbours = g_sq_land_mask = g_sq_class = 0;
    __builtin_memset(g_tile_corner_bits, 0, CORNERS);
    __builtin_memset(g_sq_corner_bits, 0, CORNERS);
    g_tile_terrain = square.terrain_found_before[0];
    g_sq_terrain = square.terrain_found_before[1];
    return 1;
}

static void write_square_answer(int result)
{
    write_i16(result);
    write_exactly(&g_tile_land_neighbours, 1);
    write_exactly(&g_tile_land_mask, 1);
    write_exactly(g_tile_corner_bits, CORNERS);
    write_exactly(&g_tile_terrain, 1);
    write_exactly(&g_tile_terrain_class, 1);
    write_exactly(&g_sq_land_neighbours, 1);
    write_exactly(&g_sq_land_mask, 1);
    write_exactly(g_sq_corner_bits, CORNERS);
    write_exactly(&g_sq_terrain, 1);
    write_exactly(&g_sq_class, 1);
}

static void run_neighbor_bits_cases(void)
{
    while (read_square_case())
        write_square_answer((int)neighbor_bits(square.arguments[0], square.arguments[1]));
}

static void run_neighbor_bits_alt_cases(void)
{
    while (read_square_case())
        write_square_answer((int)neighbor_bits_alt(square.arguments[0], square.arguments[1]));
}

static void run_orthogonal_neighbor_bits_cases(void)
{
    while (read_square_case())
        write_square_answer((int)orthogonal_neighbor_bits(square.arguments[0], square.arguments[1]));
}

static void run_tile_neighbor_mask_cases(void)
{
    while (read_square_case())
        write_square_answer((int)tile_neighbor_mask(square.arguments[0], square.arguments[1]));
}

static void run_tile_neighbor_match_cases(void)
{
    while (read_square_case())
        write_square_answer((int)tile_neighbor_match(square.arguments[0], square.arguments[1]));
}

static void run_tile_neighbor_match_alt_cases(void)
{
    while (read_square_case())
        write_square_answer((int)tile_neighbor_match_alt(square.arguments[0], square.arguments[1]));
}

static void run_neighbor_is_forest_1038_d44f_cases(void)
{
    while (read_square_case())
        write_square_answer((int)neighbor_is_forest_1038_d44f(square.arguments[0], square.arguments[1]));
}

static void run_neighbor_is_forest_1040_00d5_cases(void)
{
    while (read_square_case())
        write_square_answer((int)neighbor_is_forest_1040_00d5(square.arguments[0], square.arguments[1]));
}

static void run_tile_neighbor_clear_cases(void)
{
    while (read_square_case())
        write_square_answer(tile_neighbor_clear());
}

static void run_neighbor_terrain_scan_1038_d520_cases(void)
{
    while (read_square_case())
        write_square_answer(neighbor_terrain_scan_1038_d520());
}

static void run_neighbor_terrain_scan_1040_02cc_cases(void)
{
    while (read_square_case())
        write_square_answer(neighbor_terrain_scan_1040_02cc());
}

#define NOT_CLEARED 0xff

/* The scan is on the place in the terrain that the case gives for the region maker's
 * sites, which neither maker's terrain is on, and found, the time before, the terrain in
 * the low byte of the first number. Before each case the corners and the class hold
 * NOT_CLEARED.
 * case: a square case
 * answer: the routine's result (16-bit), then the four corners, the terrain and its class
 *   (one byte each) */
static void run_ScanOceanDither_cases(void)
{
    while (read_square_case()) {
        g_cur_cell = square.terrain + square.positions[4];
        g_cell_terrain = (unsigned char)square.arguments[0];
        __builtin_memset(g_coast_edges, NOT_CLEARED, CORNERS);
        g_cell_class = NOT_CLEARED;
        write_i16(ScanOceanDither());
        write_exactly(g_coast_edges, CORNERS);
        write_exactly(&g_cell_terrain, 1);
        write_exactly(&g_cell_class, 1);
    }
}

#define STACK_CLEARED 4096

extern char ScanOcean(int x, int y);

/* Puts zeros where the frame of the next routine the runner calls will lie, so that a
 * local the routine reads before setting holds nought. */
static void __attribute__((noinline)) clear_the_stack_below(void)
{
    volatile unsigned char cleared[STACK_CLEARED];
    int byte;

    for (byte = 0; byte < STACK_CLEARED; byte++)
        cleared[byte] = 0;
}

/* The map's plane of terrain is the case's terrain, and the square is at the column and
 * row of the case's two numbers. The local that ScanOcean sets only for water reads nought
 * for land, as the port takes it (B71). Before each case the corners, the terrain and the
 * class hold NOT_CLEARED.
 * case: a square case
 * answer: the routine's result and the place in the plane the scan is on (16-bit each),
 *   then the four corners, the terrain and its class (one byte each) */
static void run_ScanOcean_cases(void)
{
    while (read_square_case()) {
        char drawn_as;

        g_plane0 = square.terrain;
        g_cur_cell = 0;
        g_cell_terrain = g_cell_class = NOT_CLEARED;
        __builtin_memset(g_coast_edges, NOT_CLEARED, CORNERS);
        clear_the_stack_below();
        drawn_as = ScanOcean(square.arguments[0], square.arguments[1]);
        write_i16(drawn_as);
        write_i16((i16)(g_cur_cell - square.terrain));
        write_exactly(g_coast_edges, CORNERS);
        write_exactly(&g_cell_terrain, 1);
        write_exactly(&g_cell_class, 1);
    }
}

static void run_neighbor_mask_1038_d4b9_cases(void)
{
    while (read_square_case())
        write_square_answer(neighbor_mask_1038_d4b9(square.arguments[0], square.arguments[1]));
}

static void run_neighbor_mask_1040_013f_cases(void)
{
    while (read_square_case())
        write_square_answer(neighbor_mask_1040_013f(square.arguments[0], square.arguments[1]));
}

const struct oracle_runner drawn_square_runners[] = {
    { "neighbor_mask_1038_d4b9", run_neighbor_mask_1038_d4b9_cases },
    { "neighbor_mask_1040_013f", run_neighbor_mask_1040_013f_cases },
    { "neighbor_bits", run_neighbor_bits_cases },
    { "neighbor_bits_alt", run_neighbor_bits_alt_cases },
    { "orthogonal_neighbor_bits", run_orthogonal_neighbor_bits_cases },
    { "tile_neighbor_mask", run_tile_neighbor_mask_cases },
    { "tile_neighbor_match", run_tile_neighbor_match_cases },
    { "tile_neighbor_match_alt", run_tile_neighbor_match_alt_cases },
    { "neighbor_is_forest_1038_d44f", run_neighbor_is_forest_1038_d44f_cases },
    { "neighbor_is_forest_1040_00d5", run_neighbor_is_forest_1040_00d5_cases },
    { "tile_neighbor_clear", run_tile_neighbor_clear_cases },
    { "neighbor_terrain_scan_1038_d520", run_neighbor_terrain_scan_1038_d520_cases },
    { "neighbor_terrain_scan_1040_02cc", run_neighbor_terrain_scan_1040_02cc_cases },
    { "ScanOceanDither", run_ScanOceanDither_cases },
    { "ScanOcean", run_ScanOcean_cases },
};
const unsigned drawn_square_runner_count =
    sizeof drawn_square_runners / sizeof drawn_square_runners[0];
