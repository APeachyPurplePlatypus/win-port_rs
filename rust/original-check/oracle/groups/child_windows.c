/* child_windows.c -- oracle runners for what the game's child windows keep besides their
 * picture: their own message, and the map window's zoom.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

#define OWN_MESSAGE_BYTES 0xa0
#define ADDITION_BYTES 16

__attribute__((weak)) char *STRCAT(char *destination, char *source)
{
    char *end = destination;

    while (*end != 0)
        end++;
    while ((*end++ = *source++) != 0) {
    }
    return destination;
}

__attribute__((weak)) unsigned STRLEN(const char *text)
{
    unsigned length = 0;

    while (text[length] != 0)
        length++;
    return length;
}

/* case: the window's own message in OWN_MESSAGE_BYTES bytes, whether it is active and its
 *       kind (one byte each), a number the routine is given (16-bit), a text the routine
 *       is given in ADDITION_BYTES bytes, ended by a zero byte
 * answer: the message's bytes, whether it is active and its kind afterwards */
struct message_case {
    char text[OWN_MESSAGE_BYTES];
    unsigned char active;
    unsigned char kind;
    i16 number;
    char addition[ADDITION_BYTES];
} __attribute__((packed));

static struct message_case given;
static ColChild window;

static int read_message_case(void)
{
    if (!read_exactly(&given, sizeof given))
        return 0;
    __builtin_memcpy(window.own_msg, given.text, OWN_MESSAGE_BYTES);
    window.active = given.active;
    window.kind = given.kind;
    return 1;
}

static void write_message(void)
{
    write_exactly(window.own_msg, OWN_MESSAGE_BYTES);
    write_exactly(&window.active, 1);
    write_exactly(&window.kind, 1);
}

static void run_ColChild_CancelMessage_cases(void)
{
    while (read_message_case()) {
        ColChild_CancelMessage(&window, given.number);
        write_message();
    }
}

static void run_ColChild_ActivateMessage_cases(void)
{
    while (read_message_case()) {
        ColChild_ActivateMessage(&window, given.number, 0);
        write_message();
    }
}

static void run_ColChild_AddStringToMessage_cases(void)
{
    while (read_message_case()) {
        ColChild_AddStringToMessage(&window, given.addition);
        write_message();
    }
}

static void run_ColChild_BackspaceMessage_cases(void)
{
    while (read_message_case()) {
        ColChild_BackspaceMessage(&window);
        write_message();
    }
}

/* case: the map window's zoom (16-bit)
 * answer: the routine's result (16-bit) */
static void run_zoom_cases(int (*measure)(MapWin *))
{
    static MapWin map_window;
    i16 zoom;

    while (read_exactly(&zoom, sizeof zoom)) {
        map_window.zoom = zoom;
        write_i16(measure(&map_window));
    }
}

static void run_MapWin_GetZoom_cases(void) { run_zoom_cases(MapWin_GetZoom); }
static void run_MapWin_TileSize_cases(void) { run_zoom_cases(MapWin_TileSize); }

const struct oracle_runner child_windows_runners[] = {
    { "ColChild_CancelMessage", run_ColChild_CancelMessage_cases },
    { "ColChild_ActivateMessage", run_ColChild_ActivateMessage_cases },
    { "ColChild_AddStringToMessage", run_ColChild_AddStringToMessage_cases },
    { "ColChild_BackspaceMessage", run_ColChild_BackspaceMessage_cases },
    { "MapWin_GetZoom", run_MapWin_GetZoom_cases },
    { "MapWin_TileSize", run_MapWin_TileSize_cases },
};
const unsigned child_windows_runner_count =
    sizeof child_windows_runners / sizeof child_windows_runners[0];
