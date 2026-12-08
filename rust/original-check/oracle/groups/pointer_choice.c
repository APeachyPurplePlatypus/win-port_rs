/* pointer_choice.c -- oracle runners for the routines that choose one of two numbers by
 * where it is kept.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The original's int is 16 bits and the oracle's is 32, so each number is handed over at
 * the oracle's width with its sign kept.
 * case: the two numbers (16-bit each)
 * answer: one byte, 0 when the first is chosen and 1 when the second is */
static void run_choice_cases(int *(*choose)(int *, int *))
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        int kept[2];

        kept[0] = numbers[0];
        kept[1] = numbers[1];
        write_truth(choose(&kept[0], &kept[1]) == &kept[1]);
    }
}

/* This one is declared with 16-bit numbers.
 * case and answer: as above */
static void run_max_ptr_1050_97d1_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers))
        write_truth(max_ptr_1050_97d1(&numbers[0], &numbers[1]) == &numbers[1]);
}

static void run_max_ptr_1018_b55a_cases(void) { run_choice_cases(max_ptr_1018_b55a); }
static void run_max_ptr_1020_e7e6_cases(void) { run_choice_cases(max_ptr_1020_e7e6); }
static void run_max_ptr_1028_e5ff_cases(void) { run_choice_cases(max_ptr_1028_e5ff); }
static void run_max_ptr_1030_f4a6_cases(void) { run_choice_cases(max_ptr_1030_f4a6); }
static void run_max_ptr_1038_8d92_cases(void) { run_choice_cases(max_ptr_1038_8d92); }
static void run_max_ptr_1040_b582_cases(void) { run_choice_cases(max_ptr_1040_b582); }
static void run_max_ptr_1048_efef_cases(void) { run_choice_cases(max_ptr_1048_efef); }
static void run_min_ptr_1010_f2b7_cases(void) { run_choice_cases(min_ptr_1010_f2b7); }
static void run_min_ptr_1020_b325_cases(void) { run_choice_cases(min_ptr_1020_b325); }
static void run_min_ptr_1020_e818_cases(void) { run_choice_cases(min_ptr_1020_e818); }
static void run_min_ptr_1028_e5cd_cases(void) { run_choice_cases(min_ptr_1028_e5cd); }
static void run_min_ptr_1030_f474_cases(void) { run_choice_cases(min_ptr_1030_f474); }
static void run_min_ptr_1038_8dc4_cases(void) { run_choice_cases(min_ptr_1038_8dc4); }
static void run_min_ptr_1048_f021_cases(void) { run_choice_cases(min_ptr_1048_f021); }
static void run_min_ptr_1050_979f_cases(void) { run_choice_cases(min_ptr_1050_979f); }

/* case: the two numbers (one signed byte each)
 * answer: one byte, 0 when the first is chosen and 1 when the second is */
static void run_small_choice_cases(char *(*choose)(char *, char *))
{
    signed char numbers[2];

    while (read_exactly(numbers, sizeof numbers))
        write_truth(choose((char *)&numbers[0], (char *)&numbers[1]) == (char *)&numbers[1]);
}

static void run_min_char_ptr_1020_b2f3_cases(void) { run_small_choice_cases(min_char_ptr_1020_b2f3); }
static void run_min_char_ptr_1030_f50a_cases(void) { run_small_choice_cases(min_char_ptr_1030_f50a); }
static void run_min_char_ptr_1048_efbd_cases(void) { run_small_choice_cases(min_char_ptr_1048_efbd); }

const struct oracle_runner pointer_choice_runners[] = {
    { "min_char_ptr_1020_b2f3", run_min_char_ptr_1020_b2f3_cases },
    { "min_char_ptr_1030_f50a", run_min_char_ptr_1030_f50a_cases },
    { "min_char_ptr_1048_efbd", run_min_char_ptr_1048_efbd_cases },
    { "max_ptr_1018_b55a", run_max_ptr_1018_b55a_cases },
    { "max_ptr_1020_e7e6", run_max_ptr_1020_e7e6_cases },
    { "max_ptr_1028_e5ff", run_max_ptr_1028_e5ff_cases },
    { "max_ptr_1030_f4a6", run_max_ptr_1030_f4a6_cases },
    { "max_ptr_1038_8d92", run_max_ptr_1038_8d92_cases },
    { "max_ptr_1040_b582", run_max_ptr_1040_b582_cases },
    { "max_ptr_1048_efef", run_max_ptr_1048_efef_cases },
    { "max_ptr_1050_97d1", run_max_ptr_1050_97d1_cases },
    { "min_ptr_1010_f2b7", run_min_ptr_1010_f2b7_cases },
    { "min_ptr_1020_b325", run_min_ptr_1020_b325_cases },
    { "min_ptr_1020_e818", run_min_ptr_1020_e818_cases },
    { "min_ptr_1028_e5cd", run_min_ptr_1028_e5cd_cases },
    { "min_ptr_1030_f474", run_min_ptr_1030_f474_cases },
    { "min_ptr_1038_8dc4", run_min_ptr_1038_8dc4_cases },
    { "min_ptr_1048_f021", run_min_ptr_1048_f021_cases },
    { "min_ptr_1050_979f", run_min_ptr_1050_979f_cases },
};
const unsigned pointer_choice_runner_count =
    sizeof pointer_choice_runners / sizeof pointer_choice_runners[0];
