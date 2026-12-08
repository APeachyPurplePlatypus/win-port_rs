/* window_marks.c -- oracle runners for the marks the windows leave for one another, and
 * for the window that lists other windows.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"

#define LISTED_WINDOWS 8

__attribute__((weak)) int g_super_win_open;
__attribute__((weak)) int g_4bee;

/* case: the mark beforehand, what the routine is told (16-bit each)
 * answer: the mark afterwards (16-bit) */
static void run_super_win_set_open_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_super_win_open = arguments[0];
        super_win_set_open(0, arguments[1]);
        write_i16(g_super_win_open);
    }
}

/* case: the mark beforehand (16-bit)
 * answer: the mark afterwards (16-bit) */
static void run_flag_4bee_set_cases(void)
{
    i16 mark;

    while (read_exactly(&mark, sizeof mark)) {
        g_4bee = mark;
        flag_4bee_set();
        write_i16(g_4bee);
    }
}

/* case: how many windows are listed, the handle asked for, the handle of each of the
 *       LISTED_WINDOWS items (16-bit each)
 * answer: what the routine gives (16-bit) */
static void run_list_has_item_cases(void)
{
    static ListItem items[LISTED_WINDOWS];
    static ListWin list;
    i16 arguments[2];
    i16 handles[LISTED_WINDOWS];
    int item;

    list.items = items;
    while (read_exactly(arguments, sizeof arguments) && read_exactly(handles, sizeof handles)) {
        list.count = arguments[0];
        for (item = 0; item < LISTED_WINDOWS; item++)
            items[item].hwnd = handles[item];
        write_i16(list_has_item(&list, arguments[1]));
    }
}

/* case:   how far the pictures of the window about the game have come and whether the
 *         window is done (16-bit each)
 * answer: the same two afterwards (16-bit each) */
static void run_about_cases(void (*hurry)(void))
{
    i16 marks[2];

    while (read_exactly(marks, sizeof marks)) {
        g_about_step = marks[0];
        g_about_done = marks[1];
        hurry();
        write_i16(g_about_step);
        write_i16(g_about_done);
    }
}

static void run_AboutWin_Keys_cases(void) { run_about_cases(AboutWin_Keys); }
static void run_AboutWin_Mouse_cases(void) { run_about_cases(AboutWin_Mouse); }

/* case:   the mark beforehand (16-bit)
 * answer: the mark afterwards (16-bit) */
static void run_closing_cases(void (*dismiss)(void))
{
    i16 mark;

    while (read_exactly(&mark, sizeof mark)) {
        g_closing_flag = mark;
        dismiss();
        write_i16(g_closing_flag);
    }
}

static void run_ClosingWin_Keys_cases(void) { run_closing_cases(ClosingWin_Keys); }
static void run_ClosingWin_Mouse_cases(void) { run_closing_cases(ClosingWin_Mouse); }

/* case:   whether the super window is up and whether the waiting window was sent away
 *         (16-bit each)
 * answer: the same two afterwards (16-bit each) */
static void run_super_window_cases(void (*press)(void))
{
    i16 marks[2];

    while (read_exactly(marks, sizeof marks)) {
        g_super_win_open = marks[0];
        g_modal_done = marks[1];
        press();
        write_i16(g_super_win_open);
        write_i16(g_modal_done);
    }
}

static void run_SuperWin_KeyDown_cases(void) { run_super_window_cases(SuperWin_KeyDown); }
static void run_SuperWin_LeftMouseDown_cases(void)
{
    run_super_window_cases(SuperWin_LeftMouseDown);
}
static void run_SuperWin_RightMouseDown_cases(void)
{
    run_super_window_cases(SuperWin_RightMouseDown);
}

const struct oracle_runner window_marks_runners[] = {
    { "super_win_set_open", run_super_win_set_open_cases },
    { "flag_4bee_set", run_flag_4bee_set_cases },
    { "list_has_item", run_list_has_item_cases },
    { "AboutWin_Keys", run_AboutWin_Keys_cases },
    { "AboutWin_Mouse", run_AboutWin_Mouse_cases },
    { "ClosingWin_Keys", run_ClosingWin_Keys_cases },
    { "ClosingWin_Mouse", run_ClosingWin_Mouse_cases },
    { "SuperWin_KeyDown", run_SuperWin_KeyDown_cases },
    { "SuperWin_LeftMouseDown", run_SuperWin_LeftMouseDown_cases },
    { "SuperWin_RightMouseDown", run_SuperWin_RightMouseDown_cases },
};
const unsigned window_marks_runner_count =
    sizeof window_marks_runners / sizeof window_marks_runners[0];
