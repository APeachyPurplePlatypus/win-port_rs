/* check_marks.c -- oracle runners for the routines that keep the sixteen numbered marks of a
 * list of choices.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The next three keep the marks in a 16-bit number; here it is wider, so it is widened for
 * the call and its low 16 bits are the answer.
 * case: the marks beforehand (16-bit)
 * answer: the marks afterwards (16-bit) */
static void run_check_mask_reset_cases(void)
{
    i16 marks;

    while (read_exactly(&marks, sizeof marks)) {
        g_check_mask = marks;
        check_mask_reset();
        write_i16(g_check_mask);
    }
}

/* case: the marks, the mark asked about (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_test_check_mask_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_check_mask = arguments[0];
        write_i16(test_check_mask(arguments[1]));
    }
}

/* case: the marks beforehand, the mark, whether to set it (16-bit each)
 * answer: the marks afterwards (16-bit) */
static void run_set_flag_bit_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        g_check_mask = arguments[0];
        set_flag_bit(arguments[1], arguments[2]);
        write_i16(g_check_mask);
    }
}

const struct oracle_runner check_marks_runners[] = {
    { "check_mask_reset", run_check_mask_reset_cases },
    { "test_check_mask", run_test_check_mask_cases },
    { "set_flag_bit", run_set_flag_bit_cases },
};
const unsigned check_marks_runner_count =
    sizeof check_marks_runners / sizeof check_marks_runners[0];
