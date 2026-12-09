/* indicators.c -- oracle runner for the routine that clears the three indicators of the
 * screen and redraws those whose status went from set to clear.
 *
 * The runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layout is written above it. See oracle_support.h.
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

const struct oracle_runner indicators_runners[] = {
    { "refresh_three_indicators", run_refresh_three_indicators_cases },
};
const unsigned indicators_runner_count =
    sizeof indicators_runners / sizeof indicators_runners[0];
