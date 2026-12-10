/* window_objects.c -- oracle runners for what the game's window objects keep besides which
 * window they are.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "records.h"
#include "classes.h"

typedef unsigned int far_ref;

static void write_far_ref(const void *pointer)
{
    far_ref ref = (far_ref)pointer;

    write_exactly(&ref, sizeof ref);
}

/* case: the system's window and the colour table a window object keeps (32-bit each)
 * answer: the colour table the routine gives (32-bit) */
#define COLOR_TABLE_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        far_ref kept[2]; \
        Screen screen; \
\
        while (read_exactly(kept, sizeof kept)) { \
            fill_with_pattern(&screen, sizeof screen, 5); \
            screen.win = (void *)kept[0]; \
            screen.ctable = (void *)kept[1]; \
            write_far_ref(routine(&screen)); \
        } \
    }

COLOR_TABLE_RUNNER(get_ctable_1010_ee6f)
COLOR_TABLE_RUNNER(get_ctable_1040_b1ea)
COLOR_TABLE_RUNNER(get_ctable_1048_e5f6)
COLOR_TABLE_RUNNER(get_ctable_1058_c3d9)
COLOR_TABLE_RUNNER(get_ctable_1060_6b75)
COLOR_TABLE_RUNNER(get_ctable_1060_aa47)
COLOR_TABLE_RUNNER(get_ctable_1060_af34)

/* case: the least width and height and the greatest width and height a window may be
 *       dragged to (16-bit each), the routine it calls for a command (32-bit), then the
 *       width and height (16-bit each) and the routine (32-bit) a setter is given
 * answer: the width and height a getter gives (16-bit each; a setter gives none), then
 *         the first five afterwards */
struct event_window_case {
    i16 min_width;
    i16 min_height;
    i16 max_width;
    i16 max_height;
    far_ref command_handler;
    i16 given_width;
    i16 given_height;
    far_ref given_handler;
} __attribute__((packed));

static EventWin event_window;
static struct event_window_case event_given;

static int read_event_window(void)
{
    if (!read_exactly(&event_given, sizeof event_given))
        return 0;
    fill_with_pattern(&event_window, sizeof event_window, 17);
    event_window.min_track_w = event_given.min_width;
    event_window.min_track_h = event_given.min_height;
    event_window.max_track_w = event_given.max_width;
    event_window.max_track_h = event_given.max_height;
    event_window.command_handler = event_given.command_handler;
    return 1;
}

static void write_event_window(void)
{
    far_ref command_handler = (far_ref)event_window.command_handler;

    write_i16(event_window.min_track_w);
    write_i16(event_window.min_track_h);
    write_i16(event_window.max_track_w);
    write_i16(event_window.max_track_h);
    write_exactly(&command_handler, sizeof command_handler);
}

#define TRACK_SIZE_GETTER_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        int width; \
        int height; \
\
        while (read_event_window()) { \
            routine(&event_window, &width, &height); \
            write_i16(width); \
            write_i16(height); \
            write_event_window(); \
        } \
    }
#define TRACK_SIZE_SETTER_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_event_window()) { \
            routine(&event_window, event_given.given_width, event_given.given_height); \
            write_event_window(); \
        } \
    }
#define COMMAND_HANDLER_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_event_window()) { \
            routine(&event_window, (void *)event_given.given_handler); \
            write_event_window(); \
        } \
    }

TRACK_SIZE_GETTER_RUNNER(get_max_track_size_1060_af79)
TRACK_SIZE_GETTER_RUNNER(get_min_track_size_1060_af51)
TRACK_SIZE_SETTER_RUNNER(set_max_track_size_1038_e1f7)
TRACK_SIZE_SETTER_RUNNER(set_max_track_size_1050_0d1f)
TRACK_SIZE_SETTER_RUNNER(set_max_track_size_1060_6197)
TRACK_SIZE_SETTER_RUNNER(set_min_track_size_1038_e1d5)
TRACK_SIZE_SETTER_RUNNER(set_min_track_size_1048_e130)
TRACK_SIZE_SETTER_RUNNER(set_min_track_size_1060_6175)
COMMAND_HANDLER_RUNNER(set_command_handler_1038_e1ba)
COMMAND_HANDLER_RUNNER(set_command_handler_1048_e176)

/* case: whether the keys move between the window's controls, then what the setter is
 *       given (one byte each)
 * answer: whether they do afterwards (one byte) */
#define KEYBOARD_NAV_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        DialogWin window; \
        signed char bytes[2]; \
\
        while (read_exactly(bytes, sizeof bytes)) { \
            fill_with_pattern(&window, sizeof window, 19); \
            window.keyboard_nav = bytes[0]; \
            routine(&window, bytes[1]); \
            write_exactly(&window.keyboard_nav, 1); \
        } \
    }

KEYBOARD_NAV_RUNNER(set_keyboard_nav_1010_eb29)
KEYBOARD_NAV_RUNNER(set_keyboard_nav_1038_e047)
KEYBOARD_NAV_RUNNER(set_keyboard_nav_1048_deb3)
KEYBOARD_NAV_RUNNER(set_keyboard_nav_1058_b992)
KEYBOARD_NAV_RUNNER(set_keyboard_nav_1060_615c)

/* link_derived_to_ctl: LINKED_CONTROLS controls belong to one dialog window.
 * case:   which control is linked, then which is the window's OK button before, -1 for
 *         none (one byte each)
 * answer: which control is the OK button afterwards, -1 for none of them; whether the rest
 *         of the window is as it was (one byte each) */
#define LINKED_CONTROLS 3

static void run_link_derived_to_ctl_cases(void)
{
    static DialogWin window, window_before;
    static DlgControl controls[LINKED_CONTROLS];
    signed char bytes[2];
    signed char ok_button;
    unsigned char is_rest_unchanged;
    int which;

    while (read_exactly(bytes, sizeof bytes)) {
        fill_with_pattern(&window, sizeof window, 23);
        fill_with_pattern(controls, sizeof controls, 29);
        for (which = 0; which < LINKED_CONTROLS; which++)
            controls[which].win = &window;
        window.ok_btn = bytes[1] < 0 ? 0 : &controls[bytes[1]];
        window_before = window;
        link_derived_to_ctl(&controls[bytes[0]]);
        ok_button = -1;
        for (which = 0; which < LINKED_CONTROLS; which++)
            if (window.ok_btn == &controls[which])
                ok_button = which;
        window_before.ok_btn = window.ok_btn;
        is_rest_unchanged = __builtin_memcmp(&window, &window_before, sizeof window) == 0;
        write_exactly(&ok_button, 1);
        write_exactly(&is_rest_unchanged, 1);
    }
}

/* case: the routine the object calls, then the routine the setter is given (32-bit each)
 * answer: the routine the object calls afterwards (32-bit) */
#define ONE_HANDLER_RUNNER(routine, object_type, handler_field) \
    static void run_##routine##_cases(void) \
    { \
        static object_type object; \
        far_ref handlers[2]; \
\
        while (read_exactly(handlers, sizeof handlers)) { \
            fill_with_pattern(&object, sizeof object, 21); \
            object.handler_field = (void *)handlers[0]; \
            routine(&object, (void *)handlers[1]); \
            write_far_ref(object.handler_field); \
        } \
    }

ONE_HANDLER_RUNNER(set_relayout_handler_1048_d738, GameWin, relayout)
ONE_HANDLER_RUNNER(set_relayout_handler_1050_857d, GameWin, relayout)
ONE_HANDLER_RUNNER(set_repaint_handler_1038_e10b, ColChild, repaint)
ONE_HANDLER_RUNNER(set_repaint_handler_1058_ba08, ColChild, repaint)
ONE_HANDLER_RUNNER(set_handler_574, Flic, loop_hook)

/* case: the left, top, right and bottom edges of a child window's area (16-bit each)
 * answer: the four edges the routine gives (16-bit each) */
#define WINDOW_RECT_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        static ColChild window; \
        i16 edges[4]; \
        RECT area; \
\
        while (read_exactly(edges, sizeof edges)) { \
            fill_with_pattern(&window, sizeof window, 23); \
            window.rect.left = edges[0]; \
            window.rect.top = edges[1]; \
            window.rect.right = edges[2]; \
            window.rect.bottom = edges[3]; \
            routine(&window, &area); \
            write_i16(area.left); \
            write_i16(area.top); \
            write_i16(area.right); \
            write_i16(area.bottom); \
        } \
    }

WINDOW_RECT_RUNNER(get_window_rect_1058_bcd5)
WINDOW_RECT_RUNNER(get_window_rect_1060_61dd)

/* case: the number the record keeps (16-bit)
 * answer: the number the routine gives (16-bit) */
#define ONE_NUMBER_RUNNER(routine, record_type, number_field) \
    static void run_##routine##_cases(void) \
    { \
        static record_type record; \
        i16 number; \
\
        while (read_exactly(&number, sizeof number)) { \
            fill_with_pattern(&record, sizeof record, 25); \
            record.number_field = number; \
            write_i16(routine(&record)); \
        } \
    }

ONE_NUMBER_RUNNER(get_w_0, MenuClass, hmenu)
ONE_NUMBER_RUNNER(get_w_77a, ReportWin, kind)
ONE_NUMBER_RUNNER(get_w_6, GameBrains, awaiting_human)
ONE_NUMBER_RUNNER(get_w_a, GamePrefs, use_default_layout)

const struct oracle_runner window_objects_runners[] = {
    { "get_ctable_1010_ee6f", run_get_ctable_1010_ee6f_cases },
    { "get_ctable_1040_b1ea", run_get_ctable_1040_b1ea_cases },
    { "get_ctable_1048_e5f6", run_get_ctable_1048_e5f6_cases },
    { "get_ctable_1058_c3d9", run_get_ctable_1058_c3d9_cases },
    { "get_ctable_1060_6b75", run_get_ctable_1060_6b75_cases },
    { "get_ctable_1060_aa47", run_get_ctable_1060_aa47_cases },
    { "get_ctable_1060_af34", run_get_ctable_1060_af34_cases },
    { "get_max_track_size_1060_af79", run_get_max_track_size_1060_af79_cases },
    { "get_min_track_size_1060_af51", run_get_min_track_size_1060_af51_cases },
    { "set_max_track_size_1038_e1f7", run_set_max_track_size_1038_e1f7_cases },
    { "set_max_track_size_1050_0d1f", run_set_max_track_size_1050_0d1f_cases },
    { "set_max_track_size_1060_6197", run_set_max_track_size_1060_6197_cases },
    { "set_min_track_size_1038_e1d5", run_set_min_track_size_1038_e1d5_cases },
    { "set_min_track_size_1048_e130", run_set_min_track_size_1048_e130_cases },
    { "set_min_track_size_1060_6175", run_set_min_track_size_1060_6175_cases },
    { "set_command_handler_1038_e1ba", run_set_command_handler_1038_e1ba_cases },
    { "set_command_handler_1048_e176", run_set_command_handler_1048_e176_cases },
    { "link_derived_to_ctl", run_link_derived_to_ctl_cases },
    { "set_keyboard_nav_1010_eb29", run_set_keyboard_nav_1010_eb29_cases },
    { "set_keyboard_nav_1038_e047", run_set_keyboard_nav_1038_e047_cases },
    { "set_keyboard_nav_1048_deb3", run_set_keyboard_nav_1048_deb3_cases },
    { "set_keyboard_nav_1058_b992", run_set_keyboard_nav_1058_b992_cases },
    { "set_keyboard_nav_1060_615c", run_set_keyboard_nav_1060_615c_cases },
    { "set_relayout_handler_1048_d738", run_set_relayout_handler_1048_d738_cases },
    { "set_relayout_handler_1050_857d", run_set_relayout_handler_1050_857d_cases },
    { "set_repaint_handler_1038_e10b", run_set_repaint_handler_1038_e10b_cases },
    { "set_repaint_handler_1058_ba08", run_set_repaint_handler_1058_ba08_cases },
    { "get_window_rect_1058_bcd5", run_get_window_rect_1058_bcd5_cases },
    { "get_window_rect_1060_61dd", run_get_window_rect_1060_61dd_cases },
    { "set_handler_574", run_set_handler_574_cases },
    { "get_w_0", run_get_w_0_cases },
    { "get_w_77a", run_get_w_77a_cases },
    { "get_w_6", run_get_w_6_cases },
    { "get_w_a", run_get_w_a_cases },
};
const unsigned window_objects_runner_count =
    sizeof window_objects_runners / sizeof window_objects_runners[0];
