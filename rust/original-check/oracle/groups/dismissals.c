/* dismissals.c -- oracle runners for the marks that say a window was sent away, for the
 * setters of a popup, and for four small routines over a radio set, a check box, the
 * turn's phase and a drawing port.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"
#include "classes.h"

typedef unsigned int far_ref;

__attribute__((weak)) GameWin g_win;
extern int g_opening_dismissed;

static void write_far_ref(const void *pointer)
{
    far_ref ref = (far_ref)pointer;

    write_exactly(&ref, sizeof ref);
}

/* case: how many buttons a radio set has and which is chosen (16-bit each)
 * answer: what the routine gives (16-bit) */
static void run_radio_count_1060_ac99_cases(void)
{
    SRadioSet radios;
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        fill_with_pattern(&radios, sizeof radios, 27);
        radios.count = numbers[0];
        radios.cur_item = numbers[1];
        write_i16(radio_count_1060_ac99(&radios));
    }
}

/* case: whether a check box is checked and whether it can be changed (16-bit each)
 * answer: the same two afterwards (16-bit each) */
static void run_checkbox_disable_cases(void)
{
    SCheckBox check;
    i16 numbers[2];

    while (read_exactly(numbers, sizeof numbers)) {
        fill_with_pattern(&check, sizeof check, 29);
        check.checked = numbers[0];
        check.enabled = numbers[1];
        checkbox_disable(&check);
        write_i16(check.checked);
        write_i16(check.enabled);
    }
}

/* case: the six numbers the turn routines keep, then the second number the routine is
 *       handed (16-bit each)
 * answer: the six numbers afterwards (16-bit each) */
static void run_panel_clear_4_cases(void)
{
    GameBrains brains;
    i16 handed;

    while (read_exactly(&brains, sizeof brains) && read_exactly(&handed, sizeof handed)) {
        panel_clear_4(&brains, handed);
        write_exactly(&brains, sizeof brains);
    }
}

/* case: a drawing port's width and height (16-bit each) and its window (32-bit)
 * answer: the window the routine gives (32-bit) */
struct port_case {
    i16 width;
    i16 height;
    far_ref window;
} __attribute__((packed));

static void run_GRPort_GetWin_1038_e355_cases(void)
{
    struct port_case given;
    GRPort port;

    while (read_exactly(&given, sizeof given)) {
        fill_with_pattern(&port, sizeof port, 31);
        port.w = given.width;
        port.h = given.height;
        port.win = (void *)given.window;
        write_far_ref(GRPort_GetWin_1038_e355(&port));
    }
}

/* case: a popup's least height, columns, answer and width (16-bit each), the routines it
 *       calls for a click and to draw a picture (32-bit each), then the number (16-bit)
 *       and the routine (32-bit) a setter is given
 * answer: the first six afterwards */
struct popup_facts {
    i16 min_height;
    i16 columns;
    i16 result;
    i16 width;
    far_ref on_click;
    far_ref draw_sprite;
} __attribute__((packed));

struct popup_case {
    struct popup_facts facts;
    i16 given_number;
    far_ref given_handler;
} __attribute__((packed));

static Popup popup;
static struct popup_case popup_given;

static int read_popup(void)
{
    if (!read_exactly(&popup_given, sizeof popup_given))
        return 0;
    fill_with_pattern(&popup, sizeof popup, 33);
    popup.min_height = popup_given.facts.min_height;
    popup.cols = popup_given.facts.columns;
    popup.result = popup_given.facts.result;
    popup.width = popup_given.facts.width;
    popup.on_click = popup_given.facts.on_click;
    popup.draw_sprite = popup_given.facts.draw_sprite;
    return 1;
}

static void write_popup(void)
{
    struct popup_facts facts;

    facts.min_height = popup.min_height;
    facts.columns = popup.cols;
    facts.result = popup.result;
    facts.width = popup.width;
    facts.on_click = (far_ref)popup.on_click;
    facts.draw_sprite = (far_ref)popup.draw_sprite;
    write_exactly(&facts, sizeof facts);
}

#define POPUP_NUMBER_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_popup()) { \
            routine(&popup, popup_given.given_number); \
            write_popup(); \
        } \
    }
#define POPUP_HANDLER_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_popup()) { \
            routine(&popup, (void *)popup_given.given_handler); \
            write_popup(); \
        } \
    }

POPUP_NUMBER_RUNNER(Popup_set_columns)
POPUP_HANDLER_RUNNER(Popup_set_draw_sprite)
POPUP_HANDLER_RUNNER(Popup_set_on_click)
POPUP_NUMBER_RUNNER(Popup_set_result)
POPUP_NUMBER_RUNNER(Popup_set_width)
POPUP_NUMBER_RUNNER(Popup_set_height)

/* case: a popup's window (32-bit)
 * answer: what the routine gives (16-bit) */
static void run_Popup_item_x_size_cases(void)
{
    far_ref window;

    while (read_exactly(&window, sizeof window)) {
        fill_with_pattern(&popup, sizeof popup, 34);
        popup.win = (void *)window;
        write_i16(Popup_item_x_size(&popup));
    }
}

/* case: a popup's flags (16-bit)
 * answer: what the routine gives (16-bit) */
static void run_Popup_help_me_cases(void)
{
    i16 flags;

    while (read_exactly(&flags, sizeof flags)) {
        fill_with_pattern(&popup, sizeof popup, 34);
        popup.flags = flags;
        write_i16(Popup_help_me(&popup));
    }
}

/* case: the marks that the opening film, the picture viewer, the work buffer's dialog and
 *       the bordered window were sent away, whether the bordered window's modal loop runs
 *       (16-bit each), the modal window (32-bit)
 * answer: what the routine gives (16-bit; nought where it gives nothing), then the case's
 *         six values afterwards */
struct dismissal_marks {
    i16 opening;
    i16 viewer;
    i16 work_buffer;
    i16 bordered_window;
    i16 running;
    far_ref modal_window;
} __attribute__((packed));

static EventWin *bordered_window_events(void)
{
    return (EventWin *)((char *)&g_win + PORT_DIALOG_BASE);
}

static int read_dismissal_marks(void)
{
    struct dismissal_marks marks;

    if (!read_exactly(&marks, sizeof marks))
        return 0;
    g_opening_dismissed = marks.opening;
    g_viewer_dismissed = marks.viewer;
    g_work_buffer_dismissed = marks.work_buffer;
    g_4bec = marks.bordered_window;
    bordered_window_events()->running = marks.running;
    g_modal_win = (EventWin *)marks.modal_window;
    return 1;
}

static void write_dismissal_marks(int result)
{
    struct dismissal_marks marks;

    marks.opening = g_opening_dismissed;
    marks.viewer = g_viewer_dismissed;
    marks.work_buffer = g_work_buffer_dismissed;
    marks.bordered_window = g_4bec;
    marks.running = bordered_window_events()->running;
    marks.modal_window = (far_ref)g_modal_win;
    write_i16(result);
    write_exactly(&marks, sizeof marks);
}

#define SILENT_DISMISSAL_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_dismissal_marks()) { \
            routine(); \
            write_dismissal_marks(0); \
        } \
    }
#define ANSWERING_DISMISSAL_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_dismissal_marks()) \
            write_dismissal_marks(routine()); \
    }

SILENT_DISMISSAL_RUNNER(opening_dismiss_1040_7d80)
SILENT_DISMISSAL_RUNNER(opening_dismiss_1040_7d94)
ANSWERING_DISMISSAL_RUNNER(viewer_dismiss_handler)
ANSWERING_DISMISSAL_RUNNER(work_buffer_dismiss_handler)
SILENT_DISMISSAL_RUNNER(bordered_win_dismiss_1020_665a)
SILENT_DISMISSAL_RUNNER(bordered_win_dismiss_1020_667c)

const struct oracle_runner dismissals_runners[] = {
    { "radio_count_1060_ac99", run_radio_count_1060_ac99_cases },
    { "checkbox_disable", run_checkbox_disable_cases },
    { "panel_clear_4", run_panel_clear_4_cases },
    { "GRPort_GetWin_1038_e355", run_GRPort_GetWin_1038_e355_cases },
    { "Popup_set_columns", run_Popup_set_columns_cases },
    { "Popup_set_draw_sprite", run_Popup_set_draw_sprite_cases },
    { "Popup_set_on_click", run_Popup_set_on_click_cases },
    { "Popup_set_result", run_Popup_set_result_cases },
    { "Popup_set_width", run_Popup_set_width_cases },
    { "Popup_set_height", run_Popup_set_height_cases },
    { "Popup_help_me", run_Popup_help_me_cases },
    { "Popup_item_x_size", run_Popup_item_x_size_cases },
    { "opening_dismiss_1040_7d80", run_opening_dismiss_1040_7d80_cases },
    { "opening_dismiss_1040_7d94", run_opening_dismiss_1040_7d94_cases },
    { "viewer_dismiss_handler", run_viewer_dismiss_handler_cases },
    { "work_buffer_dismiss_handler", run_work_buffer_dismiss_handler_cases },
    { "bordered_win_dismiss_1020_665a", run_bordered_win_dismiss_1020_665a_cases },
    { "bordered_win_dismiss_1020_667c", run_bordered_win_dismiss_1020_667c_cases },
};
const unsigned dismissals_runner_count = sizeof dismissals_runners / sizeof dismissals_runners[0];
