/* production_row.c -- oracle runners for the row of goods pictures the colony window puts
 * together before it draws it.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"

#define ROW_PATTERN_SALT 67

__attribute__((weak)) GoodsRow g_row;
__attribute__((weak)) int g_row_count;

/* Before each case the row holds its pattern.
 * case: how many entries the row has, then the kind, the count and the part the routine is
 *       given (16-bit each)
 * answer: the row's bytes and how many entries it has afterwards (16-bit) */
static void run_AddMultiIcon_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(&g_row, sizeof g_row, ROW_PATTERN_SALT);
        g_row_count = arguments[0];
        AddMultiIcon(arguments[1], arguments[2], arguments[3]);
        write_exactly(&g_row, sizeof g_row);
        write_i16(g_row_count);
    }
}

/* Before each case the row holds its pattern.
 * case: how many entries the row has (16-bit)
 * answer: the row's bytes and how many entries it has afterwards (16-bit) */
static void run_ResetMultiIcon_cases(void)
{
    i16 entry_count;

    while (read_exactly(&entry_count, sizeof entry_count)) {
        fill_with_pattern(&g_row, sizeof g_row, ROW_PATTERN_SALT);
        g_row_count = entry_count;
        ResetMultiIcon();
        write_exactly(&g_row, sizeof g_row);
        write_i16(g_row_count);
    }
}

const struct oracle_runner production_row_runners[] = {
    { "AddMultiIcon", run_AddMultiIcon_cases },
    { "ResetMultiIcon", run_ResetMultiIcon_cases },
};
const unsigned production_row_runner_count =
    sizeof production_row_runners / sizeof production_row_runners[0];
