/* game_prefs.c -- oracle runners for where the preferences keep each window's placement.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"
#include "classes.h"

#define MOST_PLACEMENTS 32
#define PLACEMENT_PATTERN_SALT 83
#define NO_PLACEMENT (-1)

static GamePrefs prefs;

/* case: how many placements are in use, the window asked for, the window of each of the
 *       MOST_PLACEMENTS placements (16-bit each)
 * answer: which placement the routine gives, or NO_PLACEMENT (16-bit) */
static void run_GamePrefs_GetWindow_cases(void)
{
    i16 arguments[2];
    i16 windows[MOST_PLACEMENTS];
    PlacementRec *found;
    int entry;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(windows, sizeof windows)) {
        prefs.count = arguments[0];
        for (entry = 0; entry < MOST_PLACEMENTS; entry++)
            prefs.windows[entry].id = windows[entry];
        found = GamePrefs_GetWindow(&prefs, arguments[1]);
        write_i16(found == 0 ? NO_PLACEMENT : (int)(found - prefs.windows));
    }
}

/* Before each case the placements hold their pattern.
 * case: how many placements are in use, the window, its area's left, top, right and
 *       bottom, and its state (16-bit each)
 * answer: how many placements are in use afterwards (16-bit), then every placement's
 *         bytes */
static void run_GamePrefs_RegisterWindow_cases(void)
{
    i16 arguments[7];
    RECT area;

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(prefs.windows, sizeof prefs.windows, PLACEMENT_PATTERN_SALT);
        prefs.count = arguments[0];
        area.left = arguments[2];
        area.top = arguments[3];
        area.right = arguments[4];
        area.bottom = arguments[5];
        GamePrefs_RegisterWindow(&prefs, arguments[1], &area, arguments[6]);
        write_i16(prefs.count);
        write_exactly(prefs.windows, sizeof prefs.windows);
    }
}

/* Before each case the placements hold their pattern and all are in use.
 * case: the window asked for (16-bit)
 * answer: the area's left, top, right and bottom afterwards, each NOT_WRITTEN beforehand,
 *         and the state the routine gives (16-bit each) */
#define NOT_WRITTEN 0x5a5a

static void run_placement_lookup_cases(int reports_state)
{
    i16 window;
    RECT area;

    fill_with_pattern(prefs.windows, sizeof prefs.windows, PLACEMENT_PATTERN_SALT);
    while (read_exactly(&window, sizeof window)) {
        prefs.count = MOST_PLACEMENTS;
        if (reports_state) {
            write_i16(GamePrefs_WindowState(&prefs, window));
            continue;
        }
        area.left = area.top = area.right = area.bottom = NOT_WRITTEN;
        GamePrefs_WindowArea(&prefs, window, &area);
        write_i16(area.left);
        write_i16(area.top);
        write_i16(area.right);
        write_i16(area.bottom);
    }
}

static void run_GamePrefs_WindowArea_cases(void) { run_placement_lookup_cases(0); }
static void run_GamePrefs_WindowState_cases(void) { run_placement_lookup_cases(1); }

const struct oracle_runner game_prefs_runners[] = {
    { "GamePrefs_GetWindow", run_GamePrefs_GetWindow_cases },
    { "GamePrefs_RegisterWindow", run_GamePrefs_RegisterWindow_cases },
    { "GamePrefs_WindowArea", run_GamePrefs_WindowArea_cases },
    { "GamePrefs_WindowState", run_GamePrefs_WindowState_cases },
};
const unsigned game_prefs_runner_count = sizeof game_prefs_runners / sizeof game_prefs_runners[0];
