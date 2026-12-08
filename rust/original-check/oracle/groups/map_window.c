/* map_window.c -- oracle runners for what the map window works out from its frame, its
 * zoom and the square the map is centred on.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

__attribute__((weak)) MapSize g_map_size;
__attribute__((weak)) int g_view_w;
__attribute__((weak)) int g_view_h;

/* The game's own map window, which the routines given no window work on. */
__attribute__((weak)) MapWin g_map_window;
#define map_window g_map_window

static void give_frame(const i16 edges[4])
{
    ColChild *child = (ColChild *)map_window.colchild;

    child->rect.left = edges[0];
    child->rect.top = edges[1];
    child->rect.right = edges[2];
    child->rect.bottom = edges[3];
}

/* case:   the four edges of the map window's frame and the four edges of an area (16-bit
 *         each)
 * answer: the area's four edges afterwards (16-bit each) */
static void run_MapWin_ConformToViewWindow_cases(void)
{
    struct {
        i16 frame[4];
        i16 area[4];
    } given;
    RECT area;

    while (read_exactly(&given, sizeof given)) {
        give_frame(given.frame);
        area.left = given.area[0];
        area.top = given.area[1];
        area.right = given.area[2];
        area.bottom = given.area[3];
        MapWin_ConformToViewWindow(&map_window, &area);
        write_i16(area.left);
        write_i16(area.top);
        write_i16(area.right);
        write_i16(area.bottom);
    }
}

/* case:   the map window's zoom, the four edges of its frame, the column and row the map
 *         is centred on, and the map's width and height (16-bit each)
 * answer: how many columns and rows are shown, the width and height of a square, the
 *         first column and row shown and the column and row where the view ends (16-bit
 *         each) */
static void run_view_cases(void (*compute)(MapWin *))
{
    struct {
        i16 zoom;
        i16 frame[4];
        i16 center_column;
        i16 center_row;
        i16 map_width;
        i16 map_height;
    } given;

    while (read_exactly(&given, sizeof given)) {
        map_window.zoom = given.zoom;
        give_frame(given.frame);
        g_map_center_x = given.center_column;
        g_map_center_y = given.center_row;
        g_map_size.w = given.map_width;
        g_map_size.h = given.map_height;
        compute(&map_window);
        write_i16(g_view_w);
        write_i16(g_view_h);
        write_i16(g_tile_w);
        write_i16(g_tile_h);
        write_i16(g_view_x0);
        write_i16(g_view_y0);
        write_i16(g_view_x1);
        write_i16(g_view_y1);
    }
}

static void compute_for_the_games_map_window(MapWin *unused) { ComputeViewParameters(); }

static void run_MapWin_ComputeViewParameters_cases(void)
{
    run_view_cases(MapWin_ComputeViewParameters);
}

static void run_ComputeViewParameters_cases(void)
{
    run_view_cases(compute_for_the_games_map_window);
}

/* case:   the map window's zoom, the four edges of its frame, the column and row it
 *         draws in the middle of the frame, the map's width, and a square's column and
 *         row (16-bit each)
 * answer: where the square is drawn, across and down (16-bit each) */
static void run_mappos_to_winpos_cases(void)
{
    struct {
        i16 zoom;
        i16 frame[4];
        i16 center_column;
        i16 center_row;
        i16 map_width;
        i16 column;
        i16 row;
    } given;
    int x;
    int y;

    while (read_exactly(&given, sizeof given)) {
        map_window.zoom = given.zoom;
        give_frame(given.frame);
        map_window.cx = given.center_column;
        map_window.cy = given.center_row;
        g_map_size.w = given.map_width;
        mappos_to_winpos(&map_window, given.column, given.row, &x, &y);
        write_i16(x);
        write_i16(y);
    }
}

const struct oracle_runner map_window_runners[] = {
    { "MapWin_ConformToViewWindow", run_MapWin_ConformToViewWindow_cases },
    { "MapWin_ComputeViewParameters", run_MapWin_ComputeViewParameters_cases },
    { "ComputeViewParameters", run_ComputeViewParameters_cases },
    { "mappos_to_winpos", run_mappos_to_winpos_cases },
};
const unsigned map_window_runner_count = sizeof map_window_runners / sizeof map_window_runners[0];
