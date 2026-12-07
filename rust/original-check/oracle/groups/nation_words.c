/* nation_words.c -- oracle runners for the routines that give the word for a nation.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define TRIBE_COUNT 8
#define TRIBE_WORDS_PATTERN_SALT 17
#define NATION_ADJECTIVE_PATTERN_SALT 29
#define MISC_WORDS_PATTERN_SALT 43

/* The tribes' words, the European adjectives and the miscellaneous words hold their
 * patterns.
 * case: the game's flags, the player's nation, the mother country, the nation asked about
 *       (16-bit each)
 * answer: the word (16-bit) */
static void run_word_cases(int (*word_for)(int))
{
    i16 arguments[4];

    fill_with_pattern(g_tribe, TRIBE_COUNT * sizeof(TribeName), TRIBE_WORDS_PATTERN_SALT);
    fill_with_pattern(g_nation_adjective, sizeof g_nation_adjective,
                      NATION_ADJECTIVE_PATTERN_SALT);
    fill_with_pattern(g_misc_words, sizeof g_misc_words, MISC_WORDS_PATTERN_SALT);
    while (read_exactly(arguments, sizeof arguments)) {
        g_game.game_flags = arguments[0];
        g_game.player_nation = arguments[1];
        g_game.mother_country_idx = arguments[2];
        write_i16(word_for(arguments[3]));
    }
}

static void run_get_name_cases(void) { run_word_cases(get_name); }
static void run_get_adjective_cases(void) { run_word_cases(get_adjective); }
static void run_get_true_adjective_cases(void) { run_word_cases(get_true_adjective); }
static void run_get_true_name_cases(void) { run_word_cases(get_true_name); }

const struct oracle_runner nation_words_runners[] = {
    { "get_name", run_get_name_cases },
    { "get_adjective", run_get_adjective_cases },
    { "get_true_adjective", run_get_true_adjective_cases },
    { "get_true_name", run_get_true_name_cases },
};
const unsigned nation_words_runner_count =
    sizeof nation_words_runners / sizeof nation_words_runners[0];
