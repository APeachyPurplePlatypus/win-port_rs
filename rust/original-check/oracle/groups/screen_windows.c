/* screen_windows.c -- oracle runners for the messages written on the colony screen and on
 * Europe's screen.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * The headers this file reads do not lay the two screens out. A screen here is
 * SCREEN_OBJECT_BYTES bytes, more than either takes, and where it keeps what it shows is
 * found by closing one: the closing routine writes there and nowhere else in the screen.
 *
 * The stored texts are the same for every case: text number n is two letters, a capital
 * that goes round the alphabet with n and a small one that counts the rounds.
 */
#include "oracle_support.h"
#include "records.h"
#include "classes.h"

#define SCREEN_OBJECT_BYTES 0x8000
#define UNTOUCHED_BYTE 0x5a
#define OWN_MESSAGE_BYTES 0xa0
#define COLONY_MESSAGE_WORDS 19
#define LISTED_COLONIES 4
#define TEXT_COUNT 64
#define BYTES_PER_TEXT 3
#define LETTER_COUNT 26

static char screen[SCREEN_OBJECT_BYTES];

static int place_of_what_a_screen_shows(void (*close_screen)(void *screen))
{
    int position;

    __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
    close_screen(screen);
    for (position = 0; position < (int)sizeof screen; position++)
        if (screen[position] != UNTOUCHED_BYTE)
            return position;
    return -1;
}

static void close_colony(void *closed) { ColonyWin_Done(closed); }
static void close_europe(void *closed) { EuropeWin_Done(closed); }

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

/* Before each case colony 1 and power 2 are current.
 * case:   the screen's message in OWN_MESSAGE_BYTES bytes; what the screen shows, the word
 *         asked for, the text of that word, the text of every other word, and how many
 *         colonies there are (16-bit each)
 * answer: the message's bytes afterwards; the colony asked for last, the record that is
 *         current for it, and the power that is current (16-bit each) */
struct word_case {
    char message[OWN_MESSAGE_BYTES];
    i16 shown;
    i16 word;
    i16 text_number;
    i16 other_text_number;
    i16 colony_count;
} __attribute__((packed));

static void run_word_cases(void (*close_screen)(void *), void (*add_word)(void *, int))
{
    static struct word_case given;
    ColChild *child = (ColChild *)screen;
    int place_shown = place_of_what_a_screen_shows(close_screen);
    int word;

    store_the_texts();
    while (read_exactly(&given, sizeof given)) {
        __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
        __builtin_memcpy(child->own_msg, given.message, OWN_MESSAGE_BYTES);
        __builtin_memcpy(screen + place_shown, &given.shown, sizeof given.shown);
        for (word = 0; word < COLONY_MESSAGE_WORDS; word++)
            g_colony_message_words[word] = given.other_text_number;
        g_colony_message_words[given.word] = given.text_number;
        g_game.colony_count = given.colony_count;
        set_colony(1);
        set_europe(2);
        add_word(screen, given.word);
        write_exactly(child->own_msg, OWN_MESSAGE_BYTES);
        write_i16(g_cur_colony_idx);
        write_i16((int)(g_cur_colony_rec - g_colonies));
        write_i16(g_cur_nation);
    }
}

static void add_colony_word(void *shown_on, int word) { ColonyWin_ColonyMessage(shown_on, word); }
static void add_europe_word(void *shown_on, int word) { EuropeWin_EuropeMessage(shown_on, word); }

static void run_ColonyWin_ColonyMessage_cases(void)
{
    run_word_cases(close_colony, add_colony_word);
}

static void run_EuropeWin_EuropeMessage_cases(void)
{
    run_word_cases(close_europe, add_europe_word);
}

const struct oracle_runner screen_windows_runners[] = {
    { "ColonyWin_ColonyMessage", run_ColonyWin_ColonyMessage_cases },
    { "EuropeWin_EuropeMessage", run_EuropeWin_EuropeMessage_cases },
};
const unsigned screen_windows_runner_count =
    sizeof screen_windows_runners / sizeof screen_windows_runners[0];
