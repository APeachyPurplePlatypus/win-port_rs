/* fixed_answers.c -- oracle runners for the routines whose answer does not depend on the
 * game.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define UNREAD_NUMBER_COUNT 3

/* case: three numbers the routine is not to read (16-bit each)
 * answer: what the routine returns (16-bit) */
static void run_return_zero_1008_b239_cases(void)
{
    i16 numbers[UNREAD_NUMBER_COUNT];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_zero_1008_b239(&numbers[0], &numbers[1], &numbers[2]));
}

static void run_return_zero_1040_74b9_cases(void)
{
    i16 numbers[UNREAD_NUMBER_COUNT];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_zero_1040_74b9());
}

static void run_return_zero_1040_7d05_cases(void)
{
    i16 numbers[UNREAD_NUMBER_COUNT];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_zero_1040_7d05());
}

static void run_return_zero_1040_7d19_cases(void)
{
    i16 numbers[UNREAD_NUMBER_COUNT];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_zero_1040_7d19());
}

static void run_return_zero_1040_a4b7_cases(void)
{
    i16 numbers[UNREAD_NUMBER_COUNT];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_zero_1040_a4b7(&numbers[0]));
}

static void run_return_zero_1040_a4cb_cases(void)
{
    i16 numbers[UNREAD_NUMBER_COUNT];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_zero_1040_a4cb(&numbers[0]));
}

static void run_return_one_1038_cf4b_cases(void)
{
    i16 numbers[UNREAD_NUMBER_COUNT];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_one_1038_cf4b());
}

/* Stand-ins for the 1995 runtime library's routines that read and write a file, which
 * count their calls. */
static i16 file_transfers;

__attribute__((weak)) unsigned fread_rtl(void *bytes, unsigned size, unsigned count, FILE *file)
{
    (void)bytes, (void)size, (void)count, (void)file;
    file_transfers++;
    return count;
}

__attribute__((weak)) unsigned fwrite_rtl(void *bytes, unsigned size, unsigned count, FILE *file)
{
    (void)bytes, (void)size, (void)count, (void)file;
    file_transfers++;
    return count;
}

/* case: three numbers the routine is not to read (16-bit each)
 * answer: what the routine returns, then the calls made to read or write a file (16-bit
 *         each) */
static void run_block_transfer_cases(int (*transfer_blocks)(void))
{
    i16 numbers[UNREAD_NUMBER_COUNT];

    while (read_exactly(numbers, sizeof numbers)) {
        file_transfers = 0;
        write_i16(transfer_blocks());
        write_i16(file_transfers);
    }
}

static void run_save_read_blocks_cases(void) { run_block_transfer_cases(save_read_blocks); }
static void run_save_write_blocks_cases(void) { run_block_transfer_cases(save_write_blocks); }

/* case: the number to return and three numbers the routine is not to read (16-bit each)
 * answer: what the routine returns (16-bit) */
static void run_return_arg2_1040_a4df_cases(void)
{
    i16 numbers[4];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_arg2_1040_a4df(numbers, numbers[0], numbers[1], numbers[2]));
}

static void run_return_arg2_1040_a509_cases(void)
{
    i16 numbers[4];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_arg2_1040_a509(numbers, numbers[0], numbers[1], numbers[2]));
}

static void run_return_arg2_1040_a572_cases(void)
{
    i16 numbers[4];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_arg2_1040_a572(numbers, numbers[0], numbers[1], numbers[2]));
}

static void run_return_arg2_1040_a587_cases(void)
{
    i16 numbers[4];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_arg2_1040_a587(numbers, numbers[0], numbers[1], numbers[2], numbers[3]));
}

static void run_return_arg2_1040_a59c_cases(void)
{
    i16 numbers[4];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(return_arg2_1040_a59c(numbers, numbers[0], numbers[1], numbers[2]));
}

static void run_write_in_color_cases(void)
{
    i16 numbers[4];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(write_in_color(numbers, numbers[0], numbers[1], numbers[2]));
}

/* case:   where a span starts, its width, and three numbers that are passed on (16-bit
 *         each)
 * answer: the routine's result (16-bit) */
static void run_center_and_draw_cases(void)
{
    i16 numbers[5];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(center_and_draw(numbers, numbers[0], numbers[1], numbers[2], numbers[3]));
}

static void run_center_and_draw2_cases(void)
{
    i16 numbers[5];

    while (read_exactly(numbers, sizeof numbers))
        write_i16(center_and_draw2(numbers, numbers[0], numbers[1], numbers[2], numbers[3],
                                   numbers[4]));
}

const struct oracle_runner fixed_answers_runners[] = {
    { "return_zero_1008_b239", run_return_zero_1008_b239_cases },
    { "return_zero_1040_74b9", run_return_zero_1040_74b9_cases },
    { "return_zero_1040_7d05", run_return_zero_1040_7d05_cases },
    { "return_zero_1040_7d19", run_return_zero_1040_7d19_cases },
    { "return_zero_1040_a4b7", run_return_zero_1040_a4b7_cases },
    { "return_zero_1040_a4cb", run_return_zero_1040_a4cb_cases },
    { "return_one_1038_cf4b", run_return_one_1038_cf4b_cases },
    { "save_read_blocks", run_save_read_blocks_cases },
    { "save_write_blocks", run_save_write_blocks_cases },
    { "return_arg2_1040_a4df", run_return_arg2_1040_a4df_cases },
    { "return_arg2_1040_a509", run_return_arg2_1040_a509_cases },
    { "return_arg2_1040_a572", run_return_arg2_1040_a572_cases },
    { "return_arg2_1040_a587", run_return_arg2_1040_a587_cases },
    { "return_arg2_1040_a59c", run_return_arg2_1040_a59c_cases },
    { "write_in_color", run_write_in_color_cases },
    { "center_and_draw", run_center_and_draw_cases },
    { "center_and_draw2", run_center_and_draw2_cases },
};
const unsigned fixed_answers_runner_count =
    sizeof fixed_answers_runners / sizeof fixed_answers_runners[0];
