/* named_lines.c -- oracle runners for the routines that add the name of something in the
 * game to a line of text.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * The stored texts are the same for every case: text number n is two letters, a capital that
 * goes round the alphabet with n and a small one that counts the rounds.
 */
#include "oracle_support.h"
#include "misc.h"
#include "labels.h"

extern int any_spec(int job);

#define LINE_BYTES 24
#define TEXT_COUNT 64
#define BYTES_PER_TEXT 3
#define LETTER_COUNT 26
#define SPECIALTY_COUNT 28
#define TERRAIN_COUNT 29
#define FOUNDING_FREEDOM 5

/* A stand-in for the 1995 runtime library's routine, for the characters 0 to 127. */
__attribute__((weak)) int tolower_rtl(int character)
{
    if (character >= 'A' && character <= 'Z')
        return character - 'A' + 'a';
    return character;
}

static void store_the_texts(void)
{
    static char pool[TEXT_COUNT * BYTES_PER_TEXT];
    int number;

    for (number = 0; number < TEXT_COUNT; number++) {
        pool[number * BYTES_PER_TEXT] = (char)('A' + number % LETTER_COUNT);
        pool[number * BYTES_PER_TEXT + 1] = (char)('a' + number / LETTER_COUNT);
        pool[number * BYTES_PER_TEXT + 2] = 0;
    }
    g_text_pool.ptr = pool;
    g_text_count = TEXT_COUNT;
    g_str_null[0] = 0;
}

/* Terrain kind k has text k for its name.
 * case: the line buffer's LINE_BYTES bytes; the kind of terrain, the word for a lake, the
 *       word for a forest (16-bit each)
 * answer: the line buffer's bytes afterwards */
static void run_say_terrain_cases(void)
{
    char line[LINE_BYTES];
    i16 arguments[3];
    int kind;

    store_the_texts();
    for (kind = 0; kind < TERRAIN_COUNT; kind++)
        g_terrain_rows[kind].name = (unsigned short)kind;
    while (read_exactly(line, sizeof line) && read_exactly(arguments, sizeof arguments)) {
        g_misc_words[MISC_LAKE] = arguments[1];
        g_feature_words[FEATURE_FOREST] = arguments[2];
        say_terrain(line, arguments[0]);
        write_exactly(line, sizeof line);
    }
}

/* case: the line buffer's LINE_BYTES bytes; the nation, whether the capital is kept, the
 *       word "The", then the name of each European power's country (16-bit each)
 * answer: the line buffer's bytes afterwards */
static void run_say_country_cases(void)
{
    char line[LINE_BYTES];
    i16 arguments[3 + EUROPEAN_NATION_COUNT];
    int nation;

    store_the_texts();
    while (read_exactly(line, sizeof line) && read_exactly(arguments, sizeof arguments)) {
        g_misc_words[MISC_THE] = arguments[2];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_name[nation] = arguments[3 + nation];
        say_country(arguments[0], arguments[1], line);
        write_exactly(line, sizeof line);
    }
}

/* Speciality j has text j for its name, except the one the case names. The unit is unit 0.
 * case: the line buffer's LINE_BYTES bytes; the unit's kind and its speciality (one byte
 *       each); whether someone untrained is named, a speciality and the name to give it,
 *       the word "veteran", the word "expert" (16-bit each)
 * answer: the line buffer's bytes afterwards */
static void run_say_special_cases(void)
{
    char line[LINE_BYTES];
    unsigned char unit_bytes[2];
    i16 arguments[5];
    int specialty;

    store_the_texts();
    while (read_exactly(line, sizeof line) && read_exactly(unit_bytes, sizeof unit_bytes)
           && read_exactly(arguments, sizeof arguments)) {
        for (specialty = 0; specialty < SPECIALTY_COUNT; specialty++)
            g_spec_recs[specialty].name = (i16)specialty;
        g_spec_recs[arguments[1]].name = arguments[2];
        g_misc_words[MISC_VETERAN] = arguments[3];
        g_misc_words[MISC_EXPERT] = arguments[4];
        g_units[0].type = unit_bytes[0];
        g_units[0].spec = (signed char)unit_bytes[1];
        say_special(line, 0, arguments[0]);
        write_exactly(line, sizeof line);
    }
}

/* case: the line buffer's LINE_BYTES bytes; the number, the fathers' screen's word (16-bit
 *       each)
 * answer: the line buffer's bytes afterwards */
static void run_freedom_name_cases(void)
{
    char line[LINE_BYTES];
    i16 arguments[2];

    store_the_texts();
    while (read_exactly(line, sizeof line) && read_exactly(arguments, sizeof arguments)) {
        g_founding_word[FOUNDING_FREEDOM] = arguments[1];
        freedom_name(arguments[0], line);
        write_exactly(line, sizeof line);
    }
}

/* case: the game's flags, the player's nation, the mother country, the nation asked about
 *       (16-bit each)
 * answer: where the name is, counted in bytes from the start of the table of the powers'
 *         names (16-bit) */
static void run_get_america_name_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        g_game.game_flags = arguments[0];
        g_game.player_nation = arguments[1];
        g_game.mother_country_idx = arguments[2];
        write_i16((int)(get_america_name(arguments[3]) - (char *)g_nation_text));
    }
}

#define NAME_SLOT_COUNT 7
#define NAME_SLOT_BYTES 80
#define COUNTRY_SLOTS_PATTERN_SALT 61

/* Before each case the name slots hold their pattern.
 * case: the slot, the nation, whether the capital is kept, the word "The", then the name
 *       of each European power's country (16-bit each)
 * answer: every byte of the name slots */
static void run_popup_country_cases(void)
{
    i16 arguments[4 + EUROPEAN_NATION_COUNT];
    int nation;

    store_the_texts();
    while (read_exactly(arguments, sizeof arguments)) {
        g_misc_words[MISC_THE] = arguments[3];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_name[nation] = arguments[4 + nation];
        fill_with_pattern(g_name_slots, NAME_SLOT_COUNT * NAME_SLOT_BYTES,
                          COUNTRY_SLOTS_PATTERN_SALT);
        popup_country(arguments[0], arguments[2], arguments[1]);
        write_exactly(g_name_slots, NAME_SLOT_COUNT * NAME_SLOT_BYTES);
    }
}

const struct oracle_runner named_lines_runners[] = {
    { "popup_country", run_popup_country_cases },
    { "say_terrain", run_say_terrain_cases },
    { "say_country", run_say_country_cases },
    { "say_special", run_say_special_cases },
    { "freedom_name", run_freedom_name_cases },
    { "get_america_name", run_get_america_name_cases },
};
const unsigned named_lines_runner_count =
    sizeof named_lines_runners / sizeof named_lines_runners[0];
