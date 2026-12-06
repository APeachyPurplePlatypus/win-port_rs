/* arithmetic_more.c -- oracle runners for the remaining copies of the small numeric helpers.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* case: the routine's two arguments (16-bit each)
 * answer: its result (16-bit) */
static void run_two_number_cases(int (*combine)(int, int))
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments))
        write_i16(combine(arguments[0], arguments[1]));
}

static void run_min_int_1008_ce76_cases(void) { run_two_number_cases(min_int_1008_ce76); }
static void run_min_int_1020_e715_cases(void) { run_two_number_cases(min_int_1020_e715); }
static void run_min_int_1028_e376_cases(void) { run_two_number_cases(min_int_1028_e376); }
static void run_min_int_1038_e446_cases(void) { run_two_number_cases(min_int_1038_e446); }
static void run_min_int_1040_4483_cases(void) { run_two_number_cases(min_int_1040_4483); }
static void run_min_int_1040_aadd_cases(void) { run_two_number_cases(min_int_1040_aadd); }
static void run_min_int_1050_91c4_cases(void) { run_two_number_cases(min_int_1050_91c4); }
static void run_min_int_1058_be68_cases(void) { run_two_number_cases(min_int_1058_be68); }
static void run_min_int_1060_641a_cases(void) { run_two_number_cases(min_int_1060_641a); }
static void run_min_int_1068_9847_cases(void) { run_two_number_cases(min_int_1068_9847); }
static void run_min_int_1068_d7f4_cases(void) { run_two_number_cases(min_int_1068_d7f4); }
static void run_min_int_1070_ddd8_cases(void) { run_two_number_cases(min_int_1070_ddd8); }
static void run_max_int_1008_ce9c_cases(void) { run_two_number_cases(max_int_1008_ce9c); }
static void run_max_int_1010_e632_cases(void) { run_two_number_cases(max_int_1010_e632); }
static void run_max_int_1038_e46c_cases(void) { run_two_number_cases(max_int_1038_e46c); }
static void run_max_int_1040_445d_cases(void) { run_two_number_cases(max_int_1040_445d); }
static void run_max_int_1040_aab7_cases(void) { run_two_number_cases(max_int_1040_aab7); }
static void run_max_int_1050_836b_cases(void) { run_two_number_cases(max_int_1050_836b); }
static void run_max_int_1058_c226_cases(void) { run_two_number_cases(max_int_1058_c226); }
static void run_max_int_1060_63f4_cases(void) { run_two_number_cases(max_int_1060_63f4); }
static void run_max_int_1068_98e4_cases(void) { run_two_number_cases(max_int_1068_98e4); }
static void run_max_int_1068_d81a_cases(void) { run_two_number_cases(max_int_1068_d81a); }
static void run_max_abs_cases(void) { run_two_number_cases(max_abs); }

/* case: the routine's two arguments (32-bit each)
 * answer: its result (32-bit) */
static void run_two_long_cases(long (*combine)(long, long))
{
    long arguments[2];
    long result;

    while (read_exactly(arguments, sizeof arguments)) {
        result = combine(arguments[0], arguments[1]);
        write_exactly(&result, sizeof result);
    }
}

static void run_min_long_1018_b3a3_cases(void) { run_two_long_cases(min_long_1018_b3a3); }
static void run_min_long_1020_a997_cases(void) { run_two_long_cases(min_long_1020_a997); }
static void run_min_long_1028_e39c_cases(void) { run_two_long_cases(min_long_1028_e39c); }
static void run_min_long_1048_ddb5_cases(void) { run_two_long_cases(min_long_1048_ddb5); }
static void run_min_long_1070_de2b_cases(void) { run_two_long_cases(min_long_1070_de2b); }
static void run_max_long_1018_b375_cases(void) { run_two_long_cases(max_long_1018_b375); }
static void run_max_long_1030_ec52_cases(void) { run_two_long_cases(max_long_1030_ec52); }
static void run_max_long_1048_dd87_cases(void) { run_two_long_cases(max_long_1048_dd87); }

#define CHOSE_FIRST 0
#define CHOSE_SECOND 1
#define CHOSE_NEITHER 2

static void write_choice(const void *chosen, const void *first, const void *second)
{
    unsigned char choice = CHOSE_NEITHER;

    /* The second is asked about first, so that two pointers that are the same one count
     * as the second, like a tie. No case passes the same pointer twice. */
    if (chosen == second)
        choice = CHOSE_SECOND;
    else if (chosen == first)
        choice = CHOSE_FIRST;
    write_exactly(&choice, sizeof choice);
}

/* The original compares its own 16-bit `int` through the pointers; here `int` is wider, so
 * the numbers are widened for the call.
 * case: the number behind the first pointer, the number behind the second (16-bit each)
 * answer: one byte, CHOSE_FIRST or CHOSE_SECOND for the pointer returned, CHOSE_NEITHER for
 * any other */
static void run_number_pointer_cases(int *(*choose)(int *, int *))
{
    i16 narrow_numbers[2];
    int numbers[2];

    while (read_exactly(narrow_numbers, sizeof narrow_numbers)) {
        numbers[0] = narrow_numbers[0];
        numbers[1] = narrow_numbers[1];
        write_choice(choose(&numbers[0], &numbers[1]), &numbers[0], &numbers[1]);
    }
}

static void run_max_ptr_1018_b55a_cases(void) { run_number_pointer_cases(max_ptr_1018_b55a); }
static void run_max_ptr_1020_e7e6_cases(void) { run_number_pointer_cases(max_ptr_1020_e7e6); }
static void run_max_ptr_1028_e5ff_cases(void) { run_number_pointer_cases(max_ptr_1028_e5ff); }
static void run_max_ptr_1030_f4a6_cases(void) { run_number_pointer_cases(max_ptr_1030_f4a6); }
static void run_max_ptr_1038_8d92_cases(void) { run_number_pointer_cases(max_ptr_1038_8d92); }
static void run_max_ptr_1040_b582_cases(void) { run_number_pointer_cases(max_ptr_1040_b582); }
static void run_max_ptr_1048_efef_cases(void) { run_number_pointer_cases(max_ptr_1048_efef); }
static void run_min_ptr_1010_f2b7_cases(void) { run_number_pointer_cases(min_ptr_1010_f2b7); }
static void run_min_ptr_1020_b325_cases(void) { run_number_pointer_cases(min_ptr_1020_b325); }
static void run_min_ptr_1020_e818_cases(void) { run_number_pointer_cases(min_ptr_1020_e818); }
static void run_min_ptr_1028_e5cd_cases(void) { run_number_pointer_cases(min_ptr_1028_e5cd); }
static void run_min_ptr_1030_f474_cases(void) { run_number_pointer_cases(min_ptr_1030_f474); }
static void run_min_ptr_1038_8dc4_cases(void) { run_number_pointer_cases(min_ptr_1038_8dc4); }
static void run_min_ptr_1048_f021_cases(void) { run_number_pointer_cases(min_ptr_1048_f021); }
static void run_min_ptr_1050_979f_cases(void) { run_number_pointer_cases(min_ptr_1050_979f); }

/* This copy is declared with 16-bit numbers, so nothing is widened.
 * case and answer: as run_number_pointer_cases */
static void run_max_ptr_1050_97d1_cases(void)
{
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers))
        write_choice(max_ptr_1050_97d1(&numbers[0], &numbers[1]), &numbers[0], &numbers[1]);
}

/* case: the byte behind the first pointer, the byte behind the second
 * answer: as run_number_pointer_cases */
static void run_byte_pointer_cases(char *(*choose)(char *, char *))
{
    char bytes[2];

    while (read_exactly(bytes, sizeof bytes))
        write_choice(choose(&bytes[0], &bytes[1]), &bytes[0], &bytes[1]);
}

static void run_max_char_ptr_cases(void) { run_byte_pointer_cases(max_char_ptr); }
static void run_min_char_ptr_1020_b2f3_cases(void) { run_byte_pointer_cases(min_char_ptr_1020_b2f3); }
static void run_min_char_ptr_1030_f50a_cases(void) { run_byte_pointer_cases(min_char_ptr_1030_f50a); }
static void run_min_char_ptr_1048_efbd_cases(void) { run_byte_pointer_cases(min_char_ptr_1048_efbd); }

/* case: a number (16-bit)
 * answer: the routine's result (16-bit) */
static void run_one_number_cases(int (*pass)(int))
{
    i16 word;

    while (read_exactly(&word, sizeof word))
        write_i16(pass(word));
}

static void run_swap_word_identity_1038_e4e2_cases(void) { run_one_number_cases(swap_word_identity_1038_e4e2); }
static void run_swap_word_identity_1068_9518_cases(void) { run_one_number_cases(swap_word_identity_1068_9518); }

/* case: a number (32-bit)
 * answer: the routine's result (32-bit) */
static void run_one_long_cases(long (*pass)(long))
{
    long long_word;
    long result;

    while (read_exactly(&long_word, sizeof long_word)) {
        result = pass(long_word);
        write_exactly(&result, sizeof result);
    }
}

static void run_identity_ptr_1008_d74e_cases(void) { run_one_long_cases(identity_ptr_1008_d74e); }
static void run_identity_ptr_1068_9991_cases(void) { run_one_long_cases(identity_ptr_1068_9991); }

/* The pointers are never followed, so any 32 bits will do for one.
 * case: a pointer (32-bit)
 * answer: the pointer returned (32-bit) */
static void run_identity_ptr_1068_9625_cases(void)
{
    void *pointer;
    void *result;

    while (read_exactly(&pointer, sizeof pointer)) {
        result = identity_ptr_1068_9625(pointer);
        write_exactly(&result, sizeof result);
    }
}

/* case and answer: as run_identity_ptr_1068_9625_cases */
static void run_identity_ptr_1070_97ee_cases(void)
{
    void *pointer;
    Palette *result;

    while (read_exactly(&pointer, sizeof pointer)) {
        result = identity_ptr_1070_97ee(pointer);
        write_exactly(&result, sizeof result);
    }
}

/* case: the value, the lowest and the highest it may be (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_minimax_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments))
        write_i16(minimax(arguments[0], arguments[1], arguments[2]));
}

/* The original exchanges its own 16-bit `int`; here `int` is wider, so the numbers are
 * widened for the call and narrowed again for the answer.
 * case: the number behind the first pointer, the number behind the second (16-bit each)
 * answer: the same two after the call (16-bit each) */
static void run_swap_cases(void)
{
    i16 narrow_numbers[2];
    int numbers[2];

    while (read_exactly(narrow_numbers, sizeof narrow_numbers)) {
        numbers[0] = narrow_numbers[0];
        numbers[1] = narrow_numbers[1];
        swap(&numbers[0], &numbers[1]);
        write_i16(numbers[0]);
        write_i16(numbers[1]);
    }
}

/* case: a number (32-bit)
 * answer: the routine's result (32-bit) */
static void run_swap_long_cases(void)
{
    unsigned long long_word;
    unsigned long result;

    while (read_exactly(&long_word, sizeof long_word)) {
        result = swap_long(long_word);
        write_exactly(&result, sizeof result);
    }
}

const struct oracle_runner arithmetic_more_runners[] = {
    { "min_int_1008_ce76", run_min_int_1008_ce76_cases },
    { "min_int_1020_e715", run_min_int_1020_e715_cases },
    { "min_int_1028_e376", run_min_int_1028_e376_cases },
    { "min_int_1038_e446", run_min_int_1038_e446_cases },
    { "min_int_1040_4483", run_min_int_1040_4483_cases },
    { "min_int_1040_aadd", run_min_int_1040_aadd_cases },
    { "min_int_1050_91c4", run_min_int_1050_91c4_cases },
    { "min_int_1058_be68", run_min_int_1058_be68_cases },
    { "min_int_1060_641a", run_min_int_1060_641a_cases },
    { "min_int_1068_9847", run_min_int_1068_9847_cases },
    { "min_int_1068_d7f4", run_min_int_1068_d7f4_cases },
    { "min_int_1070_ddd8", run_min_int_1070_ddd8_cases },
    { "max_int_1008_ce9c", run_max_int_1008_ce9c_cases },
    { "max_int_1010_e632", run_max_int_1010_e632_cases },
    { "max_int_1038_e46c", run_max_int_1038_e46c_cases },
    { "max_int_1040_445d", run_max_int_1040_445d_cases },
    { "max_int_1040_aab7", run_max_int_1040_aab7_cases },
    { "max_int_1050_836b", run_max_int_1050_836b_cases },
    { "max_int_1058_c226", run_max_int_1058_c226_cases },
    { "max_int_1060_63f4", run_max_int_1060_63f4_cases },
    { "max_int_1068_98e4", run_max_int_1068_98e4_cases },
    { "max_int_1068_d81a", run_max_int_1068_d81a_cases },
    { "max_abs", run_max_abs_cases },
    { "min_long_1018_b3a3", run_min_long_1018_b3a3_cases },
    { "min_long_1020_a997", run_min_long_1020_a997_cases },
    { "min_long_1028_e39c", run_min_long_1028_e39c_cases },
    { "min_long_1048_ddb5", run_min_long_1048_ddb5_cases },
    { "min_long_1070_de2b", run_min_long_1070_de2b_cases },
    { "max_long_1018_b375", run_max_long_1018_b375_cases },
    { "max_long_1030_ec52", run_max_long_1030_ec52_cases },
    { "max_long_1048_dd87", run_max_long_1048_dd87_cases },
    { "max_ptr_1018_b55a", run_max_ptr_1018_b55a_cases },
    { "max_ptr_1020_e7e6", run_max_ptr_1020_e7e6_cases },
    { "max_ptr_1028_e5ff", run_max_ptr_1028_e5ff_cases },
    { "max_ptr_1030_f4a6", run_max_ptr_1030_f4a6_cases },
    { "max_ptr_1038_8d92", run_max_ptr_1038_8d92_cases },
    { "max_ptr_1040_b582", run_max_ptr_1040_b582_cases },
    { "max_ptr_1048_efef", run_max_ptr_1048_efef_cases },
    { "min_ptr_1010_f2b7", run_min_ptr_1010_f2b7_cases },
    { "min_ptr_1020_b325", run_min_ptr_1020_b325_cases },
    { "min_ptr_1020_e818", run_min_ptr_1020_e818_cases },
    { "min_ptr_1028_e5cd", run_min_ptr_1028_e5cd_cases },
    { "min_ptr_1030_f474", run_min_ptr_1030_f474_cases },
    { "min_ptr_1038_8dc4", run_min_ptr_1038_8dc4_cases },
    { "min_ptr_1048_f021", run_min_ptr_1048_f021_cases },
    { "min_ptr_1050_979f", run_min_ptr_1050_979f_cases },
    { "max_ptr_1050_97d1", run_max_ptr_1050_97d1_cases },
    { "max_char_ptr", run_max_char_ptr_cases },
    { "min_char_ptr_1020_b2f3", run_min_char_ptr_1020_b2f3_cases },
    { "min_char_ptr_1030_f50a", run_min_char_ptr_1030_f50a_cases },
    { "min_char_ptr_1048_efbd", run_min_char_ptr_1048_efbd_cases },
    { "swap_word_identity_1038_e4e2", run_swap_word_identity_1038_e4e2_cases },
    { "swap_word_identity_1068_9518", run_swap_word_identity_1068_9518_cases },
    { "identity_ptr_1008_d74e", run_identity_ptr_1008_d74e_cases },
    { "identity_ptr_1068_9991", run_identity_ptr_1068_9991_cases },
    { "identity_ptr_1068_9625", run_identity_ptr_1068_9625_cases },
    { "identity_ptr_1070_97ee", run_identity_ptr_1070_97ee_cases },
    { "minimax", run_minimax_cases },
    { "swap", run_swap_cases },
    { "swap_long", run_swap_long_cases },
};
const unsigned arithmetic_more_runner_count =
    sizeof arithmetic_more_runners / sizeof arithmetic_more_runners[0];
