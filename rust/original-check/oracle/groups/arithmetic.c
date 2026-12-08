/* arithmetic.c -- oracle runners for the small numeric helpers.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The shared header does not declare these. */
extern int max_abs(int dx, int dy);
extern int minimax(int value, int lo, int hi);
extern int bearing_adjacent(int dir, int last_dir);

/* case: the routine's two arguments (16-bit each)
 * answer: its result (16-bit) */
static void run_two_number_cases(int (*combine)(int, int))
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments))
        write_i16(combine(arguments[0], arguments[1]));
}

static void run_min_int_1018_b329_cases(void) { run_two_number_cases(min_int_1018_b329); }
static void run_min_int_1010_e5d0_cases(void) { run_two_number_cases(min_int_1010_e5d0); }
static void run_min_int_1048_db44_cases(void) { run_two_number_cases(min_int_1048_db44); }
static void run_min_int_1038_8680_cases(void) { run_two_number_cases(min_int_1038_8680); }
static void run_min_int_1030_eb20_cases(void) { run_two_number_cases(min_int_1030_eb20); }
static void run_min_int_1020_a8ad_cases(void) { run_two_number_cases(min_int_1020_a8ad); }
static void run_max_int_1030_ead6_cases(void) { run_two_number_cases(max_int_1030_ead6); }
static void run_max_int_1018_b34f_cases(void) { run_two_number_cases(max_int_1018_b34f); }
static void run_max_int_1038_86a6_cases(void) { run_two_number_cases(max_int_1038_86a6); }
static void run_max_int_1020_a887_cases(void) { run_two_number_cases(max_int_1020_a887); }
static void run_max_int_1028_e350_cases(void) { run_two_number_cases(max_int_1028_e350); }
static void run_max_int_1048_dd61_cases(void) { run_two_number_cases(max_int_1048_dd61); }
static void run_min_int_1028_e376_cases(void) { run_two_number_cases(min_int_1028_e376); }
static void run_min_int_1040_4483_cases(void) { run_two_number_cases(min_int_1040_4483); }
static void run_min_int_1058_be68_cases(void) { run_two_number_cases(min_int_1058_be68); }
static void run_min_int_1038_e446_cases(void) { run_two_number_cases(min_int_1038_e446); }
static void run_max_int_1010_e632_cases(void) { run_two_number_cases(max_int_1010_e632); }
static void run_max_int_1040_445d_cases(void) { run_two_number_cases(max_int_1040_445d); }
static void run_max_int_1060_63f4_cases(void) { run_two_number_cases(max_int_1060_63f4); }
static void run_max_int_1008_ce9c_cases(void) { run_two_number_cases(max_int_1008_ce9c); }
static void run_max_int_1038_e46c_cases(void) { run_two_number_cases(max_int_1038_e46c); }
static void run_max_int_1040_aab7_cases(void) { run_two_number_cases(max_int_1040_aab7); }
static void run_max_int_1058_c226_cases(void) { run_two_number_cases(max_int_1058_c226); }
static void run_min_int_1008_ce76_cases(void) { run_two_number_cases(min_int_1008_ce76); }
static void run_min_int_1060_641a_cases(void) { run_two_number_cases(min_int_1060_641a); }
static void run_max_int_1050_836b_cases(void) { run_two_number_cases(max_int_1050_836b); }
static void run_min_int_1020_e715_cases(void) { run_two_number_cases(min_int_1020_e715); }
static void run_min_int_1040_aadd_cases(void) { run_two_number_cases(min_int_1040_aadd); }
static void run_min_int_1050_91c4_cases(void) { run_two_number_cases(min_int_1050_91c4); }
static void run_max_abs_cases(void) { run_two_number_cases(max_abs); }
static void run_bearing_adjacent_cases(void) { run_two_number_cases(bearing_adjacent); }
static void run_xy_dist_cases(void) { run_two_number_cases(xy_dist); }

/* case: a number, the lowest and the highest it may be (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_minimax_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments))
        write_i16(minimax(arguments[0], arguments[1], arguments[2]));
}

/* case: a number (16-bit)
 * answer: the routine's result (16-bit) */
static void run_swap_word_identity_cases(void)
{
    i16 word;

    while (read_exactly(&word, sizeof word))
        write_i16(swap_word_identity(word));
}

#define SORT_CAPACITY 8

/* The original sorts lists of its own 16-bit `int`; here `int` is wider, so the lists are
 * widened for the call and narrowed again for the answer.
 * case: the count to sort, SORT_CAPACITY payloads, SORT_CAPACITY keys (16-bit each)
 * answer: the SORT_CAPACITY payloads, then the SORT_CAPACITY keys, after the call (16-bit each) */
static void run_sort_16x16_cases(void)
{
    i16 count;
    i16 narrow_lists[2][SORT_CAPACITY];
    int payloads[SORT_CAPACITY];
    int keys[SORT_CAPACITY];
    int index;

    while (read_exactly(&count, sizeof count) && read_exactly(narrow_lists, sizeof narrow_lists)) {
        for (index = 0; index < SORT_CAPACITY; index++) {
            payloads[index] = narrow_lists[0][index];
            keys[index] = narrow_lists[1][index];
        }
        sort_16x16(count, payloads, keys);
        for (index = 0; index < SORT_CAPACITY; index++)
            write_i16(payloads[index]);
        for (index = 0; index < SORT_CAPACITY; index++)
            write_i16(keys[index]);
    }
}

/* case:   a byte, a byte left unread, and the number added to it (16-bit)
 * answer: the byte afterwards */
static void run_plus_cases(void)
{
    struct {
        unsigned char byte;
        unsigned char unread;
        i16 added;
    } given;

    while (read_exactly(&given, sizeof given)) {
        plus(&given.byte, given.added);
        write_exactly(&given.byte, 1);
    }
}

const struct oracle_runner arithmetic_runners[] = {
    { "min_int_1018_b329", run_min_int_1018_b329_cases },
    { "min_int_1010_e5d0", run_min_int_1010_e5d0_cases },
    { "min_int_1048_db44", run_min_int_1048_db44_cases },
    { "min_int_1038_8680", run_min_int_1038_8680_cases },
    { "min_int_1030_eb20", run_min_int_1030_eb20_cases },
    { "min_int_1020_a8ad", run_min_int_1020_a8ad_cases },
    { "max_int_1030_ead6", run_max_int_1030_ead6_cases },
    { "max_int_1018_b34f", run_max_int_1018_b34f_cases },
    { "max_int_1038_86a6", run_max_int_1038_86a6_cases },
    { "max_int_1020_a887", run_max_int_1020_a887_cases },
    { "max_int_1028_e350", run_max_int_1028_e350_cases },
    { "max_int_1048_dd61", run_max_int_1048_dd61_cases },
    { "min_int_1028_e376", run_min_int_1028_e376_cases },
    { "min_int_1040_4483", run_min_int_1040_4483_cases },
    { "min_int_1058_be68", run_min_int_1058_be68_cases },
    { "min_int_1038_e446", run_min_int_1038_e446_cases },
    { "max_int_1010_e632", run_max_int_1010_e632_cases },
    { "max_int_1040_445d", run_max_int_1040_445d_cases },
    { "max_int_1060_63f4", run_max_int_1060_63f4_cases },
    { "swap_word_identity", run_swap_word_identity_cases },
    { "max_int_1008_ce9c", run_max_int_1008_ce9c_cases },
    { "max_int_1038_e46c", run_max_int_1038_e46c_cases },
    { "max_int_1040_aab7", run_max_int_1040_aab7_cases },
    { "max_int_1058_c226", run_max_int_1058_c226_cases },
    { "min_int_1008_ce76", run_min_int_1008_ce76_cases },
    { "min_int_1060_641a", run_min_int_1060_641a_cases },
    { "max_int_1050_836b", run_max_int_1050_836b_cases },
    { "min_int_1020_e715", run_min_int_1020_e715_cases },
    { "min_int_1040_aadd", run_min_int_1040_aadd_cases },
    { "min_int_1050_91c4", run_min_int_1050_91c4_cases },
    { "max_abs", run_max_abs_cases },
    { "bearing_adjacent", run_bearing_adjacent_cases },
    { "xy_dist", run_xy_dist_cases },
    { "minimax", run_minimax_cases },
    { "sort_16x16", run_sort_16x16_cases },
    { "plus", run_plus_cases },
};
const unsigned arithmetic_runner_count = sizeof arithmetic_runners / sizeof arithmetic_runners[0];
