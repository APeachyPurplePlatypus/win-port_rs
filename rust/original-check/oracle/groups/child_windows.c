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

static void run_ColChild_AddNumberToMessage_cases(void)
{
    while (read_message_case()) {
        ColChild_AddNumberToMessage(&window, given.number);
        write_message();
    }
}

#define TEXT_POOL_BYTES 32
static const char BEYOND_COUNT_TEXT[] = "none";

/* case: a message case, whose number is the number of the stored text to add; the text
 *       pool's TEXT_POOL_BYTES bytes; the count of stored texts (16-bit)
 * answer: as for a message case */
static void run_ColChild_AddToMessage_cases(void)
{
    static char pool[TEXT_POOL_BYTES];
    i16 count;

    g_text_pool.ptr = pool;
    __builtin_memcpy(g_str_null, BEYOND_COUNT_TEXT, sizeof BEYOND_COUNT_TEXT);
    while (read_message_case() && read_exactly(pool, sizeof pool)
           && read_exactly(&count, sizeof count)) {
        g_text_count = count;
        ColChild_AddToMessage(&window, given.number);
        write_message();
    }
}

__attribute__((weak)) int g_view_w;
__attribute__((weak)) int g_view_h;

/* case: a message case, then the amount of gold to add (32-bit)
 * answer: as for a message case */
static void run_ColChild_AddBucksToMessage_cases(void)
{
    long amount;

    while (read_message_case() && read_exactly(&amount, sizeof amount)) {
        ColChild_AddBucksToMessage(&window, amount);
        write_message();
    }
}

/* case: a message case, then the number to add (32-bit)
 * answer: as for a message case */
static void run_ColChild_AddLongToMessage_cases(void)
{
    long number;

    while (read_message_case() && read_exactly(&number, sizeof number)) {
        ColChild_AddLongToMessage(&window, number);
        write_message();
    }
}

/* case: a message case, whose number is the power; then the gold of each of the four
 *       powers (32-bit each)
 * answer: as for a message case */
static void run_ColChild_AddMyBucksToMessage_cases(void)
{
    long gold[EUROPEAN_NATION_COUNT];
    int nation;

    while (read_message_case() && read_exactly(gold, sizeof gold)) {
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nations[nation].gold = gold[nation];
        ColChild_AddMyBucksToMessage(&window, given.number);
        write_message();
    }
}

/* case: a message case
 * answer: as for a message case, then what the routine gives (16-bit) */
static void run_ColChild_CancelIfActive_cases(void)
{
    int cancelled;

    while (read_message_case()) {
        cancelled = ColChild_CancelIfActive(&window);
        write_message();
        write_i16(cancelled);
    }
}

#define NOT_WRITTEN 0x5a5a

/* case: the kind of message (16-bit)
 * answer: the two numbers the routine gives, each NOT_WRITTEN beforehand (16-bit each) */
static void run_ColChild_GetMessageColors_cases(void)
{
    i16 kind;
    int first;
    int second;

    while (read_exactly(&kind, sizeof kind)) {
        first = NOT_WRITTEN;
        second = NOT_WRITTEN;
        ColChild_GetMessageColors(&window, kind, &first, &second);
        write_i16(first);
        write_i16(second);
    }
}

/* Wider than any count of squares a case reaches, so that the C port's own limit on the
 * square (its PORT: edit) never applies and the routine answers as the 1995 one. */
#define VIEW_WITHOUT_LIMIT 0x10000

/* case: the map window's zoom, the point's x and y, the first column and the first row the
 *       window shows (16-bit each)
 * answer: the column, the row and the routine's result (16-bit each) */
static void run_MapWin_WinPos2MapPos_cases(void)
{
    static MapWin map_window;
    i16 given_numbers[5];
    int column;
    int row;
    int part;

    g_view_w = VIEW_WITHOUT_LIMIT;
    g_view_h = VIEW_WITHOUT_LIMIT;
    while (read_exactly(given_numbers, sizeof given_numbers)) {
        map_window.zoom = given_numbers[0];
        g_view_x0 = given_numbers[3];
        g_view_y0 = given_numbers[4];
        part = MapWin_WinPos2MapPos(&map_window, given_numbers[1], given_numbers[2], &column, &row);
        write_i16(column);
        write_i16(row);
        write_i16(part);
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
    { "ColChild_AddNumberToMessage", run_ColChild_AddNumberToMessage_cases },
    { "ColChild_AddToMessage", run_ColChild_AddToMessage_cases },
    { "ColChild_AddBucksToMessage", run_ColChild_AddBucksToMessage_cases },
    { "ColChild_GetMessageColors", run_ColChild_GetMessageColors_cases },
    { "ColChild_AddLongToMessage", run_ColChild_AddLongToMessage_cases },
    { "ColChild_AddMyBucksToMessage", run_ColChild_AddMyBucksToMessage_cases },
    { "ColChild_CancelIfActive", run_ColChild_CancelIfActive_cases },
    { "MapWin_WinPos2MapPos", run_MapWin_WinPos2MapPos_cases },
    { "MapWin_GetZoom", run_MapWin_GetZoom_cases },
    { "MapWin_TileSize", run_MapWin_TileSize_cases },
};
const unsigned child_windows_runner_count =
    sizeof child_windows_runners / sizeof child_windows_runners[0];
