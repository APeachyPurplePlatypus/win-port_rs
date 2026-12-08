/* control_look.c -- oracle runners for the fonts and colours the controls of every window
 * are drawn with, and for the marks that say a dialog is done or the game is to end.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

typedef unsigned int far_ref;

#define LOOK_POINTERS 7
#define LOOK_BYTES 8

/* What a case gives of the look, and what an answer gives back of it: the pointers in the
 * order of read_look below (32-bit each), then the bytes in that order. */
struct look {
    far_ref pointers[LOOK_POINTERS];
    unsigned char bytes[LOOK_BYTES];
} __attribute__((packed));

/* case: the look, then a pointer (32-bit) and four bytes a routine may be given
 * answer: the look afterwards */
struct look_case {
    struct look look;
    far_ref given_pointer;
    unsigned char given_bytes[4];
} __attribute__((packed));

static struct look_case given;

static int read_look(void)
{
    if (!read_exactly(&given, sizeof given))
        return 0;
    g_button_font = (void *)given.look.pointers[0];
    g_control_font = (void *)given.look.pointers[1];
    g_editbox_font = (void *)given.look.pointers[2];
    g_default_font_ref = (void *)given.look.pointers[3];
    g_popup_font = (void *)given.look.pointers[4];
    g_wrap_font = (void *)given.look.pointers[5];
    g_ptr_2504 = (void *)given.look.pointers[6];
    g_check_color_enabled = given.look.bytes[0];
    g_check_color_disabled = given.look.bytes[1];
    g_radio_color_enabled = given.look.bytes[2];
    g_radio_color_disabled = given.look.bytes[3];
    g_popup_text_color = given.look.bytes[4];
    g_popup_hilite_color = given.look.bytes[5];
    g_popup_m2 = given.look.bytes[6];
    g_popup_m3 = given.look.bytes[7];
    return 1;
}

static void write_look(void)
{
    struct look look;

    look.pointers[0] = (far_ref)g_button_font;
    look.pointers[1] = (far_ref)g_control_font;
    look.pointers[2] = (far_ref)g_editbox_font;
    look.pointers[3] = (far_ref)g_default_font_ref;
    look.pointers[4] = (far_ref)g_popup_font;
    look.pointers[5] = (far_ref)g_wrap_font;
    look.pointers[6] = (far_ref)g_ptr_2504;
    look.bytes[0] = g_check_color_enabled;
    look.bytes[1] = g_check_color_disabled;
    look.bytes[2] = g_radio_color_enabled;
    look.bytes[3] = g_radio_color_disabled;
    look.bytes[4] = g_popup_text_color;
    look.bytes[5] = g_popup_hilite_color;
    look.bytes[6] = g_popup_m2;
    look.bytes[7] = g_popup_m3;
    write_exactly(&look, sizeof look);
}

#define POINTER_RUNNER(routine, pointer_type) \
    static void run_##routine##_cases(void) \
    { \
        while (read_look()) { \
            routine((pointer_type)given.given_pointer); \
            write_look(); \
        } \
    }
#define BYTE_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_look()) { \
            routine(given.given_bytes[0]); \
            write_look(); \
        } \
    }

POINTER_RUNNER(set_button_font_1008_d033, void *)
POINTER_RUNNER(set_button_font_1010_ea9e, void *)
POINTER_RUNNER(set_button_font_1050_85b5, void *)
POINTER_RUNNER(set_control_font_1050_8598, void *)
POINTER_RUNNER(set_editbox_font_1050_85ef, void *)
POINTER_RUNNER(set_default_font_ref, Font *)
POINTER_RUNNER(set_popup_font, Font *)
POINTER_RUNNER(set_wrap_font, void *)
POINTER_RUNNER(set_ptr_2504, char *)
BYTE_RUNNER(set_check_color_off)
BYTE_RUNNER(set_check_color_off_1010_e43e)
BYTE_RUNNER(set_check_color_on)
BYTE_RUNNER(set_check_color_on_1010_e423)
BYTE_RUNNER(set_radio_color_off)
BYTE_RUNNER(set_radio_color_on)

static void run_set_four_bytes_cases(void)
{
    while (read_look()) {
        set_four_bytes(given.given_bytes[0], given.given_bytes[1], given.given_bytes[2],
                       given.given_bytes[3]);
        write_look();
    }
}

/* case: the mark that a dialog is done and the mark that the game is to end (16-bit each)
 * answer: what the routine gives (16-bit; nought where it gives nothing), then the two
 *         marks afterwards (16-bit each) */
static int read_marks(void)
{
    i16 marks[2];

    if (!read_exactly(marks, sizeof marks))
        return 0;
    g_done_flag = marks[0];
    g_quit_flag = marks[1];
    return 1;
}

static void write_marks(int result)
{
    write_i16(result);
    write_i16(g_done_flag);
    write_i16(g_quit_flag);
}

static void run_set_done_flag_1008_b362_cases(void)
{
    while (read_marks()) {
        set_done_flag_1008_b362();
        write_marks(0);
    }
}

static void run_set_done_flag_1008_b37c_cases(void)
{
    while (read_marks()) {
        set_done_flag_1008_b37c();
        write_marks(0);
    }
}

static void run_set_quit_flag_cases(void)
{
    while (read_marks())
        write_marks(set_quit_flag());
}

const struct oracle_runner control_look_runners[] = {
    { "set_button_font_1008_d033", run_set_button_font_1008_d033_cases },
    { "set_button_font_1010_ea9e", run_set_button_font_1010_ea9e_cases },
    { "set_button_font_1050_85b5", run_set_button_font_1050_85b5_cases },
    { "set_control_font_1050_8598", run_set_control_font_1050_8598_cases },
    { "set_editbox_font_1050_85ef", run_set_editbox_font_1050_85ef_cases },
    { "set_default_font_ref", run_set_default_font_ref_cases },
    { "set_popup_font", run_set_popup_font_cases },
    { "set_wrap_font", run_set_wrap_font_cases },
    { "set_ptr_2504", run_set_ptr_2504_cases },
    { "set_check_color_off", run_set_check_color_off_cases },
    { "set_check_color_off_1010_e43e", run_set_check_color_off_1010_e43e_cases },
    { "set_check_color_on", run_set_check_color_on_cases },
    { "set_check_color_on_1010_e423", run_set_check_color_on_1010_e423_cases },
    { "set_radio_color_off", run_set_radio_color_off_cases },
    { "set_radio_color_on", run_set_radio_color_on_cases },
    { "set_four_bytes", run_set_four_bytes_cases },
    { "set_done_flag_1008_b362", run_set_done_flag_1008_b362_cases },
    { "set_done_flag_1008_b37c", run_set_done_flag_1008_b37c_cases },
    { "set_quit_flag", run_set_quit_flag_cases },
};
const unsigned control_look_runner_count =
    sizeof control_look_runners / sizeof control_look_runners[0];
