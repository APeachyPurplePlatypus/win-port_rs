/* indicators.c -- oracle runners for the routine that clears the three indicators of the
 * screen and redraws those whose status went from set to clear, and for the routine that
 * redraws the colony screen's chosen panel.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define INDICATOR_BYTES 6

/* case: each indicator's paired value and status, the first indicator's first (16-bit each,
 *       one byte used)
 * answer: the same six bytes afterwards (one byte each) */
static void run_refresh_three_indicators_cases(void)
{
    i16 arguments[INDICATOR_BYTES];
    unsigned char *const bytes[INDICATOR_BYTES] = {
        &g_val_a, &g_st_a, &g_val_b, &g_st_b, &g_val_c, &g_st_c,
    };
    int index;

    while (read_exactly(arguments, sizeof arguments)) {
        for (index = 0; index < INDICATOR_BYTES; index++)
            *bytes[index] = (unsigned char)arguments[index];
        refresh_three_indicators();
        for (index = 0; index < INDICATOR_BYTES; index++)
            write_exactly(bytes[index], 1);
    }
}

/* case: the toggle, the chosen panel, the market's and the colony map's indicator statuses,
 *       the colony screen's mode (16-bit each)
 * answer: the toggle afterwards (16-bit) */
static void run_colony_cursor_update_cases(void)
{
    i16 arguments[5];

    g_cur_colony_rec = &g_colonies[0];
    while (read_exactly(arguments, sizeof arguments)) {
        g_panel_toggle = arguments[0];
        g_panel_mode = arguments[1];
        g_st_b = (unsigned char)arguments[2];
        g_st_c = (unsigned char)arguments[3];
        g_colony_mode = (unsigned char)arguments[4];
        colony_cursor_update();
        write_i16((i16)g_panel_toggle);
    }
}

const struct oracle_runner indicators_runners[] = {
    { "colony_cursor_update", run_colony_cursor_update_cases },
    { "refresh_three_indicators", run_refresh_three_indicators_cases },
};
const unsigned indicators_runner_count =
    sizeof indicators_runners / sizeof indicators_runners[0];
