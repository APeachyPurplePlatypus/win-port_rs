/* window_closing.c -- oracle runners for what windows do as they are closed, for the name
 * the encyclopedia shows, and for small routines beside them that give a fixed answer or do
 * nothing.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"
#include "classes.h"
#include "labels.h"

typedef unsigned int far_ref;

/* Where the 1995 program keeps its sixteen-point font: the number of its segment above its
 * place in that segment. The oracle's own address for the font stands for it. */
#define FONT16_IN_1995 ((34u << 16) | 9448u)

#define DISPLAY_NAME_BYTES 80
#define TEXT_COUNT 64
#define BYTES_PER_TEXT 3
#define LETTER_COUNT 26

__attribute__((weak)) Font g_font16;
__attribute__((weak)) Font *g_popup_font;
__attribute__((weak)) int g_map_load_error;
__attribute__((weak)) char g_display_name_buf[DISPLAY_NAME_BYTES];

/* case:   the window whose event is being handled (32-bit)
 * answer: what the routine gives (16-bit), the window whose event is being handled
 *         afterwards (32-bit) */
static void run_PediaWin_Close_cases(void)
{
    far_ref window;

    while (read_exactly(&window, sizeof window)) {
        g_current_window = (void *)window;
        write_i16(PediaWin_Close());
        window = (far_ref)g_current_window;
        write_exactly(&window, sizeof window);
    }
}

/* case:   the colony screen the routine is handed, which it is not to read (32-bit)
 * answer: what the routine gives (16-bit) */
static void run_ColonyWin_DoExit_cases(void)
{
    far_ref screen;

    while (read_exactly(&screen, sizeof screen))
        write_i16(ColonyWin_DoExit((void *)screen));
}

/* A stand-in for the 1995 runtime library's routine that closes a file, which counts its
 * calls and keeps the last file it was given. */
i16 files_closed;
FILE *last_file_closed;
__attribute__((weak)) int FCLOSE(FILE *file)
{
    files_closed++;
    last_file_closed = file;
    return 0;
}

/* case:   which step of loading a map failed (16-bit)
 * answer: what the routine gives, which step failed afterwards, and how many files the
 *         routine closed (16-bit each) */
static void run_close_log_file_cases(void)
{
    i16 failed_step;

    while (read_exactly(&failed_step, sizeof failed_step)) {
        g_map_load_error = failed_step;
        files_closed = 0;
        write_i16(close_log_file());
        write_i16(g_map_load_error);
        write_i16(files_closed);
    }
}

/* case:   the font popups are written in (32-bit)
 * answer: the font afterwards (32-bit), FONT16_IN_1995 for the sixteen-point font */
static void run_reset_popup_font_cases(void)
{
    far_ref font;

    while (read_exactly(&font, sizeof font)) {
        g_popup_font = (Font *)font;
        reset_popup_font();
        font = g_popup_font == &g_font16 ? FONT16_IN_1995 : (far_ref)g_popup_font;
        write_exactly(&font, sizeof font);
    }
}

/* The window whose event is being handled is the hall of fame.
 * case:   the modal window (32-bit), whether the hall of fame's modal loop runs (16-bit)
 * answer: the modal window afterwards (32-bit), whether the loop runs, and whether the
 *         hall of fame is still the window whose event is being handled (16-bit each) */
static void run_fame_OnLMouseDown_cases(void)
{
    static EventWin hall_of_fame;
    struct {
        far_ref modal_window;
        i16 running;
    } __attribute__((packed)) given;

    while (read_exactly(&given, sizeof given)) {
        fill_with_pattern(&hall_of_fame, sizeof hall_of_fame, 51);
        hall_of_fame.running = given.running;
        g_modal_win = (EventWin *)given.modal_window;
        g_current_window = &hall_of_fame;
        fame_OnLMouseDown();
        given.modal_window = (far_ref)g_modal_win;
        write_exactly(&given.modal_window, sizeof given.modal_window);
        write_i16(hall_of_fame.running);
        write_i16(g_current_window == (void *)&hall_of_fame);
    }
}

/* The stored texts are the same for every case: text number n is two letters, a capital
 * that goes round the alphabet with n and a small one that counts the rounds. */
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

/* case:   the DISPLAY_NAME_BYTES bytes kept for the name; the text of the entry's name,
 *         the list the entry is in, its place in that list, and the word for a forest
 *         (16-bit each)
 * answer: the bytes kept for the name afterwards, and how long the name the routine gives
 *         is (16-bit) */
static void run_PediaWin_PediaName_cases(void)
{
    PediaEntry entry;
    i16 numbers[4];
    char *name;
    int length;

    store_the_texts();
    while (read_exactly(g_display_name_buf, DISPLAY_NAME_BYTES) &&
           read_exactly(numbers, sizeof numbers)) {
        entry.name = numbers[0];
        entry.category = numbers[1];
        entry.index = numbers[2];
        g_feature_words[FEATURE_FOREST] = numbers[3];
        name = PediaWin_PediaName(0, &entry);
        write_exactly(g_display_name_buf, DISPLAY_NAME_BYTES);
        for (length = 0; name[length] != 0; length++)
            ;
        write_i16(length);
    }
}

/* case:   two numbers (16-bit each)
 * answer: one byte, 1, once the routine has come back */
#define COMES_BACK_RUNNER(routine, ...) \
    static void run_##routine##_cases(void) \
    { \
        i16 numbers[2]; \
\
        while (read_exactly(numbers, sizeof numbers)) { \
            unsigned char came_back = 1; \
\
            routine(__VA_ARGS__); \
            write_exactly(&came_back, 1); \
        } \
    }
COMES_BACK_RUNNER(report_error_1040_a948, 0, "message", "name")
COMES_BACK_RUNNER(report_error_1028_e4db, 0, "message", ((long)numbers[0] << 16) | (unsigned short)numbers[1])
COMES_BACK_RUNNER(ReportWin_OnLaborMouseMove)

const struct oracle_runner window_closing_runners[] = {
    { "PediaWin_Close", run_PediaWin_Close_cases },
    { "ColonyWin_DoExit", run_ColonyWin_DoExit_cases },
    { "close_log_file", run_close_log_file_cases },
    { "reset_popup_font", run_reset_popup_font_cases },
    { "fame_OnLMouseDown", run_fame_OnLMouseDown_cases },
    { "PediaWin_PediaName", run_PediaWin_PediaName_cases },
    { "report_error_1040_a948", run_report_error_1040_a948_cases },
    { "report_error_1028_e4db", run_report_error_1028_e4db_cases },
    { "ReportWin_OnLaborMouseMove", run_ReportWin_OnLaborMouseMove_cases },
};
const unsigned window_closing_runner_count =
    sizeof window_closing_runners / sizeof window_closing_runners[0];
