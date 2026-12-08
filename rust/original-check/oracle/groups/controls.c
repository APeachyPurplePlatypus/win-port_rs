/* controls.c -- oracle runners for what the controls of a window keep.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

typedef unsigned int far_ref;

static void write_result(int result)
{
    write_exactly(&result, sizeof result);
}

static void write_far_result(const void *result)
{
    far_ref ref = (far_ref)result;

    write_exactly(&ref, sizeof ref);
}

/* What a case gives of a control, and what an answer gives back of it. */
struct control_facts {
    i16 kind;
    i16 id;
    far_ref window;
    i16 system_window;
    far_ref next;
    signed char initial_focus;
} __attribute__((packed));

static DlgControl control;

static int read_control(void)
{
    struct control_facts facts;

    if (!read_exactly(&facts, sizeof facts))
        return 0;
    fill_with_pattern(&control, sizeof control, 7);
    control.kind = facts.kind;
    control.id = facts.id;
    control.win = (void *)facts.window;
    control.hwnd = facts.system_window;
    control.next = (struct DlgControl *)facts.next;
    control.initial_focus = facts.initial_focus;
    return 1;
}

static void write_control(void)
{
    struct control_facts facts;

    facts.kind = control.kind;
    facts.id = control.id;
    facts.window = (far_ref)control.win;
    facts.system_window = control.hwnd;
    facts.next = (far_ref)control.next;
    facts.initial_focus = control.initial_focus;
    write_exactly(&facts, sizeof facts);
}

/* case: a control's facts
 * answer: what the routine gives (32-bit), then the control's facts afterwards */
#define CONTROL_NUMBER_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_control()) { \
            write_result(routine(&control)); \
            write_control(); \
        } \
    }
#define CONTROL_POINTER_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_control()) { \
            write_far_result(routine(&control)); \
            write_control(); \
        } \
    }

CONTROL_POINTER_RUNNER(ctl_next_1060_abe3)
CONTROL_NUMBER_RUNNER(ctl_id_1060_abca)
CONTROL_NUMBER_RUNNER(ctl_kind_1060_ac19)
CONTROL_NUMBER_RUNNER(ctl_hwnd_1060_ac4a)
CONTROL_POINTER_RUNNER(ctl_window_1060_ab51)
CONTROL_POINTER_RUNNER(ctl_window_1050_948e)
CONTROL_NUMBER_RUNNER(get_initial_focus)

/* case: a control's facts
 * answer: the control's facts afterwards */
static void run_set_initial_focus_cases(void)
{
    while (read_control()) {
        set_initial_focus(&control);
        write_control();
    }
}

/* case: the routine a button calls (32-bit), whether it can be pressed (16-bit), the
 *       routine the setter is given (32-bit)
 * answer: what a getter gives (32-bit; a setter has none), then the button's routine
 *         (32-bit) and whether it can be pressed (16-bit) afterwards */
struct button_case {
    far_ref action;
    i16 enabled;
    far_ref given;
} __attribute__((packed));

static SButton button;
static struct button_case button_given;

static int read_button(void)
{
    if (!read_exactly(&button_given, sizeof button_given))
        return 0;
    fill_with_pattern(&button, sizeof button, 9);
    button.action = button_given.action;
    button.enabled = button_given.enabled;
    return 1;
}

static void write_button(void)
{
    far_ref action = (far_ref)button.action;

    write_exactly(&action, sizeof action);
    write_i16(button.enabled);
}

#define BUTTON_ACTION_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_button()) { \
            routine(&button, (void *)button_given.given); \
            write_button(); \
        } \
    }

BUTTON_ACTION_RUNNER(set_button_action_1058_c17f)
BUTTON_ACTION_RUNNER(set_button_action_1030_e5bf)
BUTTON_ACTION_RUNNER(set_button_action_1010_eaf5)
BUTTON_ACTION_RUNNER(set_button_action_1048_e087)
BUTTON_ACTION_RUNNER(set_button_action_1050_8b2c)

static void run_get_button_enabled_1060_ac31_cases(void)
{
    while (read_button()) {
        write_result(get_button_enabled_1060_ac31(&button));
        write_button();
    }
}

/* case: whether a check box is checked, whether it can be changed, what the setter is
 *       given (16-bit each)
 * answer: what a getter gives (32-bit; a setter has none), then whether the box is
 *         checked and whether it can be changed afterwards (16-bit each) */
static SCheckBox check_box;
static i16 check_given[3];

static int read_check_box(void)
{
    if (!read_exactly(check_given, sizeof check_given))
        return 0;
    fill_with_pattern(&check_box, sizeof check_box, 11);
    check_box.checked = check_given[0];
    check_box.enabled = check_given[1];
    return 1;
}

static void write_check_box(void)
{
    write_i16(check_box.checked);
    write_i16(check_box.enabled);
}

static void run_get_check_enabled_1060_ac63_cases(void)
{
    while (read_check_box()) {
        write_result(get_check_enabled_1060_ac63(&check_box));
        write_check_box();
    }
}

static void run_get_checked_1050_8d83_cases(void)
{
    while (read_check_box()) {
        write_result(get_checked_1050_8d83(&check_box));
        write_check_box();
    }
}

static void run_set_checked_1050_87a2_cases(void)
{
    while (read_check_box()) {
        set_checked_1050_87a2(&check_box, check_given[2]);
        write_check_box();
    }
}

/* case: the routine the control calls, then the routine the setter is given (32-bit each)
 * answer: the routine the control calls afterwards (32-bit) */
#define ONE_ACTION_RUNNER(routine, control_type, action_field) \
    static void run_##routine##_cases(void) \
    { \
        control_type object; \
        far_ref actions[2]; \
        far_ref after; \
\
        while (read_exactly(actions, sizeof actions)) { \
            fill_with_pattern(&object, sizeof object, 13); \
            object.action_field = actions[0]; \
            routine(&object, (void *)actions[1]); \
            after = (far_ref)object.action_field; \
            write_exactly(&after, sizeof after); \
        } \
    }

ONE_ACTION_RUNNER(set_control_action_1048_d65a, SImageButton, on_click)
ONE_ACTION_RUNNER(set_control_action_1010_eb0f, SImageButton, on_click)
ONE_ACTION_RUNNER(set_control_action_1040_aecc, SImageButton, on_click)
ONE_ACTION_RUNNER(set_control_action_1058_bb68, SImageButton, on_click)
ONE_ACTION_RUNNER(set_control_action_1060_6584, SImageButton, on_click)
ONE_ACTION_RUNNER(set_control_action_1060_6685, SScrollBar, on_change)
ONE_ACTION_RUNNER(set_region_click_1010_e93f, SRegion, on_click)
ONE_ACTION_RUNNER(set_region_click_1048_e033, SRegion, on_click)
ONE_ACTION_RUNNER(set_region_click_1050_89cd, SRegion, on_click)

/* case: the routine a radio set calls for a double click (32-bit), which button is chosen
 *       (16-bit), where the buttons are kept (32-bit), then the routine (32-bit) and the
 *       button (16-bit) a setter is given
 * answer: what a getter gives (32-bit; a setter has none), then the first three afterwards */
struct radio_case {
    far_ref on_double_click;
    i16 current_item;
    far_ref items;
    far_ref given_action;
    i16 given_item;
} __attribute__((packed));

static SRadioSet radios;
static struct radio_case radio_given;

static int read_radios(void)
{
    if (!read_exactly(&radio_given, sizeof radio_given))
        return 0;
    fill_with_pattern(&radios, sizeof radios, 15);
    radios.on_dblclk = radio_given.on_double_click;
    radios.cur_item = radio_given.current_item;
    radios.items = (void *)radio_given.items;
    return 1;
}

static void write_radios(void)
{
    far_ref on_double_click = (far_ref)radios.on_dblclk;

    write_exactly(&on_double_click, sizeof on_double_click);
    write_i16(radios.cur_item);
    write_far_result(radios.items);
}

static void run_get_cur_item_1050_848f_cases(void)
{
    while (read_radios()) {
        write_result(get_cur_item_1050_848f(&radios));
        write_radios();
    }
}

static void run_get_items_1060_ac7c_cases(void)
{
    while (read_radios()) {
        write_far_result(get_items_1060_ac7c(&radios));
        write_radios();
    }
}

static void run_set_cur_item_1050_88f0_cases(void)
{
    while (read_radios()) {
        set_cur_item_1050_88f0(&radios, radio_given.given_item);
        write_radios();
    }
}

static void run_set_radio_dblclk_1050_88d6_cases(void)
{
    while (read_radios()) {
        set_radio_dblclk_1050_88d6(&radios, (void *)radio_given.given_action);
        write_radios();
    }
}

const struct oracle_runner controls_runners[] = {
    { "ctl_next_1060_abe3", run_ctl_next_1060_abe3_cases },
    { "ctl_id_1060_abca", run_ctl_id_1060_abca_cases },
    { "ctl_kind_1060_ac19", run_ctl_kind_1060_ac19_cases },
    { "ctl_hwnd_1060_ac4a", run_ctl_hwnd_1060_ac4a_cases },
    { "ctl_window_1060_ab51", run_ctl_window_1060_ab51_cases },
    { "ctl_window_1050_948e", run_ctl_window_1050_948e_cases },
    { "get_initial_focus", run_get_initial_focus_cases },
    { "set_initial_focus", run_set_initial_focus_cases },
    { "set_button_action_1058_c17f", run_set_button_action_1058_c17f_cases },
    { "set_button_action_1030_e5bf", run_set_button_action_1030_e5bf_cases },
    { "set_button_action_1010_eaf5", run_set_button_action_1010_eaf5_cases },
    { "set_button_action_1048_e087", run_set_button_action_1048_e087_cases },
    { "set_button_action_1050_8b2c", run_set_button_action_1050_8b2c_cases },
    { "get_button_enabled_1060_ac31", run_get_button_enabled_1060_ac31_cases },
    { "get_check_enabled_1060_ac63", run_get_check_enabled_1060_ac63_cases },
    { "get_checked_1050_8d83", run_get_checked_1050_8d83_cases },
    { "set_checked_1050_87a2", run_set_checked_1050_87a2_cases },
    { "set_control_action_1048_d65a", run_set_control_action_1048_d65a_cases },
    { "set_control_action_1010_eb0f", run_set_control_action_1010_eb0f_cases },
    { "set_control_action_1040_aecc", run_set_control_action_1040_aecc_cases },
    { "set_control_action_1058_bb68", run_set_control_action_1058_bb68_cases },
    { "set_control_action_1060_6584", run_set_control_action_1060_6584_cases },
    { "set_control_action_1060_6685", run_set_control_action_1060_6685_cases },
    { "get_cur_item_1050_848f", run_get_cur_item_1050_848f_cases },
    { "set_cur_item_1050_88f0", run_set_cur_item_1050_88f0_cases },
    { "get_items_1060_ac7c", run_get_items_1060_ac7c_cases },
    { "set_radio_dblclk_1050_88d6", run_set_radio_dblclk_1050_88d6_cases },
    { "set_region_click_1010_e93f", run_set_region_click_1010_e93f_cases },
    { "set_region_click_1048_e033", run_set_region_click_1048_e033_cases },
    { "set_region_click_1050_89cd", run_set_region_click_1050_89cd_cases },
};
const unsigned controls_runner_count = sizeof controls_runners / sizeof controls_runners[0];
