/* screen_windows.c -- oracle runners for the messages written on the colony screen and on
 * Europe's screen, and for the parts of their pictures they show.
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

/* The copy from one drawing port to another is noted, not made. */
static struct {
    GRPort *from;
    unsigned int from_surface;
    unsigned int onto_surface;
    i16 source[4];
    i16 destination[4];
    i16 calls_made;
} __attribute__((packed)) copy_noted;

static void note_area(i16 *noted, RECT *area)
{
    noted[0] = area->left;
    noted[1] = area->top;
    noted[2] = area->right;
    noted[3] = area->bottom;
}

/* Another group that wants to hear of each copy puts its own routine here. */
void (*copy_to_port_listener)(GRPort *from, GRPort *onto, RECT *source, RECT *destination);

__attribute__((weak)) void GRPort_CopyToPort(GRPort *from, GRPort *onto, RECT *source,
                                             RECT *destination)
{
    if (copy_to_port_listener != 0) {
        copy_to_port_listener(from, onto, source, destination);
        return;
    }
    copy_noted.from = from;
    copy_noted.from_surface = (unsigned int)from->win;
    copy_noted.onto_surface = (unsigned int)onto->win;
    note_area(copy_noted.source, source);
    note_area(copy_noted.destination, destination);
    copy_noted.calls_made++;
}

__attribute__((weak)) void CopyRect(RECT *copy, RECT *area) { *copy = *area; }

/* A screen's own port is where the screen begins; where it keeps the port of its picture
 * is found by having it show a part of the picture once.
 * case:   where the picture is shown in the window (left, top, right, bottom); the
 *         surface of the window's port and of the picture's port (32-bit each); the
 *         part's x, y, width and height (16-bit unless said)
 * answer: the surface copied from and the one copied onto (32-bit each); the area copied
 *         from and the area copied onto; how many copies were made */
struct picture_case {
    i16 shown_at[4];
    unsigned int window_surface;
    unsigned int picture_surface;
    i16 part[4];
} __attribute__((packed));

static void run_picture_cases(void (*show_part)(void *, int, int, int, int))
{
    struct picture_case given;
    ColChild *child = (ColChild *)screen;
    GRPort *window_port = (GRPort *)screen;
    GRPort *picture;

    __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
    show_part(screen, 0, 0, 0, 0);
    picture = copy_noted.from;
    while (read_exactly(&given, sizeof given)) {
        __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
        __builtin_memset(&copy_noted, 0, sizeof copy_noted);
        child->rect.left = given.shown_at[0];
        child->rect.top = given.shown_at[1];
        child->rect.right = given.shown_at[2];
        child->rect.bottom = given.shown_at[3];
        window_port->win = (void *)given.window_surface;
        picture->win = (void *)given.picture_surface;
        show_part(screen, given.part[0], given.part[1], given.part[2], given.part[3]);
        write_exactly(&copy_noted.from_surface,
                      sizeof copy_noted - sizeof copy_noted.from);
    }
}

static void show_europe_part(void *shown_on, int x, int y, int width, int height)
{
    EuropeWin_UpdateEurope(shown_on, x, y, width, height);
}

static void show_colony_part(void *shown_on, int x, int y, int width, int height)
{
    ColonyWin_UpdateColony(shown_on, x, y, width, height);
}

static void run_EuropeWin_UpdateEurope_cases(void) { run_picture_cases(show_europe_part); }

/* case:   where the picture is shown in the window (left, top, right, bottom); the power
 *         whose Europe the screen shows; the surface of the window's port and of the
 *         picture's port (32-bit each) (16-bit unless said)
 * answer: the surface copied from and the one copied onto (32-bit each); the area copied
 *         from and the area copied onto; how many copies were made; the power that is
 *         current */
static void run_EuropeWin_EuropeClearBig_cases(void)
{
    struct {
        i16 shown_at[4];
        i16 nation;
        unsigned int window_surface;
        unsigned int picture_surface;
    } __attribute__((packed)) given;
    ColChild *child = (ColChild *)screen;
    GRPort *window_port = (GRPort *)screen;
    GRPort *picture;
    int place_shown = place_of_what_a_screen_shows(close_europe);

    __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
    show_europe_part(screen, 0, 0, 0, 0);
    picture = copy_noted.from;
    while (read_exactly(&given, sizeof given)) {
        __builtin_memset(screen, UNTOUCHED_BYTE, sizeof screen);
        __builtin_memset(&copy_noted, 0, sizeof copy_noted);
        child->rect.left = given.shown_at[0];
        child->rect.top = given.shown_at[1];
        child->rect.right = given.shown_at[2];
        child->rect.bottom = given.shown_at[3];
        __builtin_memcpy(screen + place_shown, &given.nation, sizeof given.nation);
        window_port->win = (void *)given.window_surface;
        picture->win = (void *)given.picture_surface;
        set_europe(2);
        EuropeWin_EuropeClearBig((void *)screen);
        write_exactly(&copy_noted.from_surface,
                      sizeof copy_noted - sizeof copy_noted.from);
        write_i16(g_cur_nation);
    }
}
static void run_ColonyWin_UpdateColony_cases(void) { run_picture_cases(show_colony_part); }

const struct oracle_runner screen_windows_runners[] = {
    { "ColonyWin_UpdateColony", run_ColonyWin_UpdateColony_cases },
    { "EuropeWin_UpdateEurope", run_EuropeWin_UpdateEurope_cases },
    { "EuropeWin_EuropeClearBig", run_EuropeWin_EuropeClearBig_cases },
    { "ColonyWin_ColonyMessage", run_ColonyWin_ColonyMessage_cases },
    { "EuropeWin_EuropeMessage", run_EuropeWin_EuropeMessage_cases },
};
const unsigned screen_windows_runner_count =
    sizeof screen_windows_runners / sizeof screen_windows_runners[0];
