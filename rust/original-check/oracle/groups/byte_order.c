/* byte_order.c -- oracle runners for the byte-order pass over a saved game's numbers.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define TRIBE_COUNT 8
#define UNIT_TABLE_CAPACITY 301
#define COLONY_TABLE_CAPACITY 48
#define SETTLEMENT_TABLE_CAPACITY 84

/* case: a number (16-bit)
 * answer: the routine's result (16-bit) */
static void run_swap_word_identity_1038_e4e2_cases(void)
{
    i16 word;

    while (read_exactly(&word, sizeof word))
        write_i16(swap_word_identity_1038_e4e2(word));
}

/* case: a number (32-bit)
 * answer: the routine's result (32-bit) */
static void run_identity_ptr_1008_d74e_cases(void)
{
    i32 number;

    while (read_exactly(&number, sizeof number)) {
        i32 result = (i32)identity_ptr_1008_d74e(number);

        write_exactly(&result, sizeof result);
    }
}

/* case: the game header's bytes
 * answer: the bytes afterwards */
static void run_globals_swap_words_cases(void)
{
    while (read_exactly(&g_game, sizeof g_game)) {
        globals_swap_words(0);
        write_exactly(&g_game, sizeof g_game);
    }
}

/* case: the four powers' records
 * answer: the bytes afterwards */
static void run_nations_swap_words_cases(void)
{
    static Nation nations[EUROPEAN_NATION_COUNT];

    while (read_exactly(nations, sizeof nations)) {
        nations_swap_words(nations);
        write_exactly(nations, sizeof nations);
    }
}

/* case: the four powers' triples of numbers
 * answer: the bytes afterwards */
static void run_rec6_swap_words_cases(void)
{
    static Rec6 triples[EUROPEAN_NATION_COUNT];

    while (read_exactly(triples, sizeof triples)) {
        rec6_swap_words(triples);
        write_exactly(triples, sizeof triples);
    }
}

/* case: the four powers' name records
 * answer: the bytes afterwards */
static void run_nation52_swap_word_at_32_cases(void)
{
    static NationText nation_texts[EUROPEAN_NATION_COUNT];

    while (read_exactly(nation_texts, sizeof nation_texts)) {
        nation52_swap_word_at_32(nation_texts);
        write_exactly(nation_texts, sizeof nation_texts);
    }
}

/* case: the eight tribes' records
 * answer: the bytes afterwards */
static void run_records_swap_words_cases(void)
{
    static Tribe tribes[TRIBE_COUNT];

    while (read_exactly(tribes, sizeof tribes)) {
        records_swap_words(tribes);
        write_exactly(tribes, sizeof tribes);
    }
}

/* case: the unit table's bytes, the count of units to pass over (16-bit)
 * answer: the bytes afterwards */
static void run_units_swap_words_cases(void)
{
    static Unit units[UNIT_TABLE_CAPACITY];
    i16 count;

    while (read_exactly(units, sizeof units) && read_exactly(&count, sizeof count)) {
        units_swap_words(units, count);
        write_exactly(units, sizeof units);
    }
}

/* case: the colony table's bytes, the count of colonies to pass over (16-bit)
 * answer: the bytes afterwards */
static void run_colonies_swap_words_cases(void)
{
    static Colony colonies[COLONY_TABLE_CAPACITY];
    i16 count;

    while (read_exactly(colonies, sizeof colonies) && read_exactly(&count, sizeof count)) {
        colonies_swap_words(colonies, count);
        write_exactly(colonies, sizeof colonies);
    }
}

/* case: the settlement table's bytes, the count of settlements to pass over (16-bit)
 * answer: the bytes afterwards */
static void run_records18_swap_words_cases(void)
{
    static Settlement settlements[SETTLEMENT_TABLE_CAPACITY];
    i16 count;

    while (read_exactly(settlements, sizeof settlements) && read_exactly(&count, sizeof count)) {
        records18_swap_words(settlements, count);
        write_exactly(settlements, sizeof settlements);
    }
}

const struct oracle_runner byte_order_runners[] = {
    { "swap_word_identity_1038_e4e2", run_swap_word_identity_1038_e4e2_cases },
    { "identity_ptr_1008_d74e", run_identity_ptr_1008_d74e_cases },
    { "globals_swap_words", run_globals_swap_words_cases },
    { "nations_swap_words", run_nations_swap_words_cases },
    { "nation52_swap_word_at_32", run_nation52_swap_word_at_32_cases },
    { "records_swap_words", run_records_swap_words_cases },
    { "rec6_swap_words", run_rec6_swap_words_cases },
    { "units_swap_words", run_units_swap_words_cases },
    { "colonies_swap_words", run_colonies_swap_words_cases },
    { "records18_swap_words", run_records18_swap_words_cases },
};
const unsigned byte_order_runner_count = sizeof byte_order_runners / sizeof byte_order_runners[0];
