/* control_chain.c -- oracle runners for the chain of controls a dialog window keeps.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * A chain travels as CHAIN_BYTES bytes: which of CONTROL_COUNT controls is the window's
 * first, which comes after each control (one signed byte each, NO_CONTROL for none), then
 * each control's id (16-bit each).
 */
#include "oracle_support.h"
#include "classes.h"

#define CONTROL_COUNT 5
#define NO_CONTROL -1

extern void DialogWin_AddControl(DialogWin *window, DlgControl *control);
extern void DialogWin_RemoveControl(DialogWin *window, int id);

struct chain {
    signed char first;
    signed char next[CONTROL_COUNT];
    i16 ids[CONTROL_COUNT];
};

static DialogWin window;
static DlgControl controls[CONTROL_COUNT];

static DlgControl *control_numbered(int number)
{
    return number == NO_CONTROL ? 0 : &controls[number];
}

static signed char number_of(const DlgControl *control)
{
    return control == 0 ? NO_CONTROL : (signed char)(control - controls);
}

static int read_chain(void)
{
    struct chain chain;
    int number;

    if (!read_exactly(&chain, sizeof chain))
        return 0;
    fill_with_pattern(&window, sizeof window, 61);
    fill_with_pattern(controls, sizeof controls, 62);
    window.first_ctl = control_numbered(chain.first);
    for (number = 0; number < CONTROL_COUNT; number++) {
        controls[number].next = control_numbered(chain.next[number]);
        controls[number].id = chain.ids[number];
    }
    return 1;
}

static void write_chain(void)
{
    struct chain chain;
    int number;

    chain.first = number_of(window.first_ctl);
    for (number = 0; number < CONTROL_COUNT; number++) {
        chain.next[number] = number_of(controls[number].next);
        chain.ids[number] = controls[number].id;
    }
    write_exactly(&chain, sizeof chain);
}

/* DialogWin_AddControl
 * case:   a chain, then which control to add (16-bit)
 * answer: the chain afterwards */
static void run_DialogWin_AddControl_cases(void)
{
    i16 added;

    while (read_chain() && read_exactly(&added, sizeof added)) {
        DialogWin_AddControl(&window, &controls[added]);
        write_chain();
    }
}

/* DialogWin_RemoveControl
 * case:   a chain, then the id of the control to take out (16-bit)
 * answer: the chain afterwards */
static void run_DialogWin_RemoveControl_cases(void)
{
    i16 id;

    while (read_chain() && read_exactly(&id, sizeof id)) {
        DialogWin_RemoveControl(&window, id);
        write_chain();
    }
}

/* find_control
 * case:   a chain, then for each control whether it takes the keyboard first (one byte
 *         each) and a byte left unread
 * answer: which control the routine gives (one signed byte) */
extern DlgControl *find_control(DialogWin *window);
static void run_find_control_cases(void)
{
    signed char focus[CONTROL_COUNT + 1];
    signed char found;
    int number;

    while (read_chain() && read_exactly(focus, sizeof focus)) {
        for (number = 0; number < CONTROL_COUNT; number++)
            controls[number].initial_focus = focus[number];
        found = number_of(find_control(&window));
        write_exactly(&found, 1);
    }
}

/* controls_unlink_all
 * case:   a chain
 * answer: the chain afterwards */
extern void controls_unlink_all(DialogWin *window);
static void run_controls_unlink_all_cases(void)
{
    while (read_chain()) {
        controls_unlink_all(&window);
        write_chain();
    }
}

/* case:   a chain, then which control to set up, its kind, its id and the four edges of
 *         its area (16-bit each)
 * answer: the chain afterwards, then of the control set up: its kind, whether its window
 *         is the chain's (16-bit each), its area's four edges, its handle in the system
 *         (16-bit each) and whether it takes the keyboard first (one byte) */
struct setup {
    i16 control;
    i16 kind;
    i16 id;
    RECT area;
};

#define SETUP_RUNNER(routine) \
    extern void routine(DlgControl *control, void *window, int kind, int id, RECT *area); \
    static void run_##routine##_cases(void) \
    { \
        struct setup setup; \
\
        while (read_chain() && read_exactly(&setup, sizeof setup)) { \
            DlgControl *control = &controls[setup.control]; \
\
            routine(control, &window, setup.kind, setup.id, &setup.area); \
            write_chain(); \
            write_i16(control->kind); \
            write_i16(control->win == (void *)&window); \
            write_exactly(&control->rect, sizeof control->rect); \
            write_i16(control->hwnd); \
            write_exactly(&control->initial_focus, 1); \
        } \
    }

SETUP_RUNNER(dlg_control_init_1010_edf9)
SETUP_RUNNER(dlg_control_init_1030_ec80)
SETUP_RUNNER(dlg_control_init_1040_b207)
SETUP_RUNNER(dlg_control_init_1048_e633)
SETUP_RUNNER(dlg_control_init_1050_9418)
SETUP_RUNNER(dlg_control_init_1058_c3f6)
SETUP_RUNNER(dlg_control_init_1060_6b92)
SETUP_RUNNER(dlg_control_init_1060_aa64)
SETUP_RUNNER(dlg_control_init_1068_e478)

#define TITLE_SHOWN 16
#define COLOUR_BEFORE 0x5a5a
#define ENABLED_BEFORE 0x7777
#define ACTION_BEFORE 0x11223344

/* The button a case sets up stands in the chain in place of one of its controls, because
 * a button is longer than a control. */
static SButton button;
static unsigned short handle_answer;
static struct {
    i16 calls;
    RECT area;
    i16 is_the_button;
    i16 shown;
    char title[TITLE_SHOWN];
} __attribute__((packed)) button_made;

/* Where another group's runner has a routine make buttons, it hears of each here and
 * answers in place of this group. */
unsigned (*init_button_listener)(RECT *area, SButton *made_for, const char *title, int shown);

/* The system makes a push button: noted, and answered with the case's handle. */
__attribute__((weak)) unsigned MSInitButton(RECT *area, SButton *made_for, const char *title,
                                            int shown)
{
    int position;

    if (init_button_listener != 0)
        return init_button_listener(area, made_for, title, shown);

    button_made.calls++;
    button_made.area = *area;
    button_made.is_the_button = made_for == &button;
    button_made.shown = shown;
    for (position = 0; position < TITLE_SHOWN - 1 && title[position] != 0; position++)
        button_made.title[position] = title[position];
    return handle_answer;
}

struct button_setup {
    i16 control;
    i16 id;
    RECT area;
    i16 colour;
    unsigned short handle;
    char title[TITLE_SHOWN];
} __attribute__((packed));

static void swap_in_chain(DlgControl *from, DlgControl *to)
{
    int number;

    if (window.first_ctl == from)
        window.first_ctl = to;
    for (number = 0; number < CONTROL_COUNT; number++)
        if (controls[number].next == from)
            controls[number].next = to;
    if (button.next == from)
        button.next = to;
}

static int read_button_case(struct button_setup *setup)
{
    if (!read_chain() || !read_exactly(setup, sizeof *setup))
        return 0;
    __builtin_memcpy(&button, &controls[setup->control], sizeof(DlgControl));
    button.colour = COLOUR_BEFORE;
    button.enabled = ENABLED_BEFORE;
    button.action = ACTION_BEFORE;
    swap_in_chain(&controls[setup->control], (DlgControl *)&button);
    __builtin_memset(&button_made, 0, sizeof button_made);
    handle_answer = setup->handle;
    return 1;
}

static void write_button_answer(const struct button_setup *setup)
{
    DlgControl *control = &controls[setup->control];
    unsigned int action = (unsigned int)button.action;

    swap_in_chain((DlgControl *)&button, control);
    __builtin_memcpy(control, &button, sizeof(DlgControl));
    write_chain();
    write_i16(control->kind);
    write_i16(control->win == (void *)&window);
    write_exactly(&control->rect, sizeof control->rect);
    write_i16(control->hwnd);
    write_exactly(&control->initial_focus, 1);
    write_i16(button.enabled);
    write_exactly(&action, sizeof action);
    write_i16(button.colour);
    write_exactly(&button_made, sizeof button_made);
}

/* case:   a chain, then which control the button stands for, its id, the four edges of
 *         its area, a colour, which only the routines that take one read, the handle the
 *         system answers (16-bit each) and the title, ended by a zero byte, in TITLE_SHOWN
 *         bytes
 * answer: as for the routines that set a control up; then whether the button is enabled
 *         (16-bit), its routine (32-bit) and its colour (16-bit); then how often the
 *         system was asked for a button (16-bit) and of the last time: the area's edges,
 *         whether it was for this button, whether to show it (16-bit each) and the title
 *         in TITLE_SHOWN bytes */
#define BUTTON_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        struct button_setup setup; \
\
        while (read_button_case(&setup)) { \
            routine(&button, (void *)&window, setup.id, &setup.area, setup.title); \
            write_button_answer(&setup); \
        } \
    }

#define COLOURED_BUTTON_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        struct button_setup setup; \
\
        while (read_button_case(&setup)) { \
            routine(&button, (void *)&window, setup.id, &setup.area, setup.colour, setup.title); \
            write_button_answer(&setup); \
        } \
    }

BUTTON_RUNNER(sbutton_init_1010_eeac)
BUTTON_RUNNER(ctl_init_button_1030_e55b)
BUTTON_RUNNER(ctl_init_button_1048_e831)
BUTTON_RUNNER(ctl_init_button_1050_8ac8)
BUTTON_RUNNER(sbutton_init_1058_c11b)
COLOURED_BUTTON_RUNNER(sbutton_init_f20)
COLOURED_BUTTON_RUNNER(ctl_init_button_1048_e04d)

const struct oracle_runner control_chain_runners[] = {
    { "sbutton_init_1010_eeac", run_sbutton_init_1010_eeac_cases },
    { "ctl_init_button_1030_e55b", run_ctl_init_button_1030_e55b_cases },
    { "ctl_init_button_1048_e831", run_ctl_init_button_1048_e831_cases },
    { "ctl_init_button_1050_8ac8", run_ctl_init_button_1050_8ac8_cases },
    { "sbutton_init_1058_c11b", run_sbutton_init_1058_c11b_cases },
    { "sbutton_init_f20", run_sbutton_init_f20_cases },
    { "ctl_init_button_1048_e04d", run_ctl_init_button_1048_e04d_cases },
    { "DialogWin_AddControl", run_DialogWin_AddControl_cases },
    { "DialogWin_RemoveControl", run_DialogWin_RemoveControl_cases },
    { "find_control", run_find_control_cases },
    { "controls_unlink_all", run_controls_unlink_all_cases },
    { "dlg_control_init_1010_edf9", run_dlg_control_init_1010_edf9_cases },
    { "dlg_control_init_1030_ec80", run_dlg_control_init_1030_ec80_cases },
    { "dlg_control_init_1040_b207", run_dlg_control_init_1040_b207_cases },
    { "dlg_control_init_1048_e633", run_dlg_control_init_1048_e633_cases },
    { "dlg_control_init_1050_9418", run_dlg_control_init_1050_9418_cases },
    { "dlg_control_init_1058_c3f6", run_dlg_control_init_1058_c3f6_cases },
    { "dlg_control_init_1060_6b92", run_dlg_control_init_1060_6b92_cases },
    { "dlg_control_init_1060_aa64", run_dlg_control_init_1060_aa64_cases },
    { "dlg_control_init_1068_e478", run_dlg_control_init_1068_e478_cases },
};
const unsigned control_chain_runner_count =
    sizeof control_chain_runners / sizeof control_chain_runners[0];
