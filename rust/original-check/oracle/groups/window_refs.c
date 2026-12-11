/* window_refs.c -- oracle runners for which window the game is attending to, and for the
 * words added to the map window's and the colony window's messages.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

#define OWN_MESSAGE_BYTES 0xa0
#define TEXT_POOL_BYTES 32
#define MISC_WORDS 221
#define COLONY_MESSAGE_WORDS 19
static const char BEYOND_COUNT_TEXT[] = "none";

#define STRINGIFIED(symbol) #symbol
#define EXPANDED(symbol) STRINGIFIED(symbol)

extern EventWin *g_backdrop_win;
__attribute__((weak)) MapWin g_map_window;
/* The C headers declare the colony window as one byte, so its storage takes the name
 * through the linker, at the colony window's size. */
#define COLONY_WINDOW_OBJECT_BYTES 0xa14
__attribute__((weak)) union {
    ColChild child;
    char bytes[COLONY_WINDOW_OBJECT_BYTES];
} colony_window_object __asm__(EXPANDED(__USER_LABEL_PREFIX__) "g_colony_window");

typedef unsigned int window_ref;

struct attended_windows {
    window_ref current;
    window_ref modal;
    window_ref popup_owner;
    window_ref backdrop;
} __attribute__((packed));

static int read_attended_windows(void)
{
    struct attended_windows windows;

    if (!read_exactly(&windows, sizeof windows))
        return 0;
    g_current_window = (void *)windows.current;
    g_modal_win = (EventWin *)windows.modal;
    g_popup_owner = (EventWin *)windows.popup_owner;
    g_backdrop_win = (EventWin *)windows.backdrop;
    return 1;
}

static void write_window_ref(const void *window)
{
    window_ref ref = (window_ref)window;

    write_exactly(&ref, sizeof ref);
}

static void write_attended_windows(void)
{
    write_window_ref(g_current_window);
    write_window_ref(g_modal_win);
    write_window_ref(g_popup_owner);
    write_window_ref(g_backdrop_win);
}

/* case: the window being handled, the modal window, the window popups open over and the
 *       backdrop window (32-bit each)
 * answer: the window the routine gives, then the four windows afterwards (32-bit each) */
static void run_window_asked_cases(void *(*ask)(void))
{
    while (read_attended_windows()) {
        write_window_ref(ask());
        write_attended_windows();
    }
}

static void *ask_IsBackdrop(void) { return IsBackdrop(); }

static void run_GetEventWindow_cases(void) { run_window_asked_cases(GetEventWindow); }
static void run_popup_owner_get_cases(void) { run_window_asked_cases(popup_owner_get); }
static void run_IsBackdrop_cases(void) { run_window_asked_cases(ask_IsBackdrop); }

/* case: the four windows as above, then the window the routine is given (32-bit)
 * answer: the window the routine gives, then the four windows afterwards (32-bit each) */
static void run_SetEventWindow_cases(void)
{
    window_ref given;

    while (read_attended_windows() && read_exactly(&given, sizeof given)) {
        write_window_ref(SetEventWindow((void *)given));
        write_attended_windows();
    }
}

/* case: the four windows as above, then the window the routine is given (32-bit)
 * answer: the four windows afterwards (32-bit each) */
static void run_SetPopupParent_cases(void)
{
    window_ref given;

    while (read_attended_windows() && read_exactly(&given, sizeof given)) {
        SetPopupParent((EventWin *)given);
        write_attended_windows();
    }
}

/* case: the four windows as above, then whether the window's modal loop runs (16-bit)
 * answer: the four windows afterwards (32-bit each), whether the loop runs (16-bit) */
static void run_EventWin_EndModal_cases(void)
{
    static EventWin window;
    i16 running;

    while (read_attended_windows() && read_exactly(&running, sizeof running)) {
        fill_with_pattern(&window, sizeof window, 3);
        window.running = running;
        EventWin_EndModal(&window);
        write_attended_windows();
        write_i16(window.running);
    }
}

/* case: the system's window and the colour table a window object keeps (32-bit each)
 * answer: the window the routine gives (32-bit) */
static void run_screen_window_cases(void *(*window_of)(Screen *))
{
    window_ref kept[2];
    Screen screen;

    while (read_exactly(kept, sizeof kept)) {
        fill_with_pattern(&screen, sizeof screen, 5);
        screen.win = (void *)kept[0];
        screen.ctable = (void *)kept[1];
        write_window_ref(window_of(&screen));
    }
}

static void run_get_win_1008_e4e5_cases(void) { run_screen_window_cases(get_win_1008_e4e5); }
static void run_get_win_1030_ed1f_cases(void) { run_screen_window_cases(get_win_1030_ed1f); }
static void run_get_win_1038_e372_cases(void) { run_screen_window_cases(get_win_1038_e372); }
static void run_get_win_1040_aee6_cases(void) { run_screen_window_cases(get_win_1040_aee6); }
static void run_get_win_1048_e6d0_cases(void) { run_screen_window_cases(get_win_1048_e6d0); }
static void run_get_win_1050_94fb_cases(void) { run_screen_window_cases(get_win_1050_94fb); }
static void run_get_win_1060_ab6e_cases(void) { run_screen_window_cases(get_win_1060_ab6e); }

/* case: the message both windows hold in OWN_MESSAGE_BYTES bytes, which word is asked
 *       for, the number of the stored text that word stands for, the number every other
 *       word stands for, the count of stored texts (16-bit each), the text pool's
 *       TEXT_POOL_BYTES bytes
 * answer: the map window's message, then the colony window's, OWN_MESSAGE_BYTES each */
struct word_case {
    char message[OWN_MESSAGE_BYTES];
    i16 word;
    i16 text_number;
    i16 other_text_number;
    i16 text_count;
    char pool[TEXT_POOL_BYTES];
} __attribute__((packed));

static void run_word_cases(void (*add_word)(int), i16 *words, int word_count)
{
    static struct word_case given;
    ColChild *map_window = (ColChild *)&g_map_window;
    int word;

    g_text_pool.ptr = given.pool;
    __builtin_memcpy(g_str_null, BEYOND_COUNT_TEXT, sizeof BEYOND_COUNT_TEXT);
    while (read_exactly(&given, sizeof given)) {
        for (word = 0; word < MISC_WORDS; word++)
            g_misc_words[word] = given.other_text_number;
        for (word = 0; word < COLONY_MESSAGE_WORDS; word++)
            g_colony_message_words[word] = given.other_text_number;
        if (given.word < word_count)
            words[given.word] = given.text_number;
        g_text_count = given.text_count;
        __builtin_memcpy(map_window->own_msg, given.message, OWN_MESSAGE_BYTES);
        __builtin_memcpy(colony_window_object.child.own_msg, given.message, OWN_MESSAGE_BYTES);
        add_word(given.word);
        write_exactly(map_window->own_msg, OWN_MESSAGE_BYTES);
        write_exactly(colony_window_object.child.own_msg, OWN_MESSAGE_BYTES);
    }
}

static void run_viceroy_message_cases(void)
{
    run_word_cases(viceroy_message, g_misc_words, MISC_WORDS);
}

static void run_colony_message_cases(void)
{
    run_word_cases(colony_message, g_colony_message_words, COLONY_MESSAGE_WORDS);
}

const struct oracle_runner window_refs_runners[] = {
    { "GetEventWindow", run_GetEventWindow_cases },
    { "SetEventWindow", run_SetEventWindow_cases },
    { "IsBackdrop", run_IsBackdrop_cases },
    { "SetPopupParent", run_SetPopupParent_cases },
    { "popup_owner_get", run_popup_owner_get_cases },
    { "EventWin_EndModal", run_EventWin_EndModal_cases },
    { "get_win_1008_e4e5", run_get_win_1008_e4e5_cases },
    { "get_win_1030_ed1f", run_get_win_1030_ed1f_cases },
    { "get_win_1038_e372", run_get_win_1038_e372_cases },
    { "get_win_1040_aee6", run_get_win_1040_aee6_cases },
    { "get_win_1048_e6d0", run_get_win_1048_e6d0_cases },
    { "get_win_1050_94fb", run_get_win_1050_94fb_cases },
    { "get_win_1060_ab6e", run_get_win_1060_ab6e_cases },
    { "viceroy_message", run_viceroy_message_cases },
    { "colony_message", run_colony_message_cases },
};
const unsigned window_refs_runner_count =
    sizeof window_refs_runners / sizeof window_refs_runners[0];
