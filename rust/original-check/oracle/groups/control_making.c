/* control_making.c -- oracle runners for the constructors of the dialog controls.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

#define LARGEST_CONTROL_BYTES 64

/* The call on Windows that DlgControl's constructor makes, as Windows does it. */
__attribute__((weak)) void SetRect(RECT *area, int left, int top, int right, int bottom)
{
    area->left = left;
    area->top = top;
    area->right = right;
    area->bottom = bottom;
}

extern void make_control(void *control) __asm__("_ZN10DlgControlC1Ev");
extern void make_button(void *control) __asm__("_ZN7SButtonC1Ev");
extern void make_check_box(void *control) __asm__("_ZN9SCheckBoxC1Ev");
extern void make_edit_box(void *control) __asm__("_ZN8SEditBoxC1Ev");
extern void make_list_box(void *control) __asm__("_ZN8SListBoxC1Ev");
extern void make_radio_set(void *control) __asm__("_ZN9SRadioSetC1Ev");
extern void make_region(void *control) __asm__("_ZN7SRegionC1Ev");
extern void make_scroll_bar(void *control) __asm__("_ZN10SScrollBarC1Ev");

/* case:   the byte every byte of the control holds before (one byte)
 * answer: the control's bytes afterwards, as many as its class has */
#define CONTROL_RUNNER(routine, make, class_bytes) \
    static void run_##routine##_cases(void) \
    { \
        unsigned char before; \
        unsigned char control[LARGEST_CONTROL_BYTES]; \
\
        while (read_exactly(&before, 1)) { \
            __builtin_memset(control, before, sizeof control); \
            make(control); \
            write_exactly(control, class_bytes); \
        } \
    }

CONTROL_RUNNER(DlgControl_ctor_1008_ec05, make_control, sizeof(DlgControl))
CONTROL_RUNNER(SButton_ctor_1008_e799, make_button, sizeof(SButton))
CONTROL_RUNNER(SCheckBox_ctor, make_check_box, sizeof(SCheckBox))
CONTROL_RUNNER(SEditBox_ctor_1050_89e7, make_edit_box, sizeof(SEditBox))
CONTROL_RUNNER(SListBox_ctor, make_list_box, sizeof(SListBox))
CONTROL_RUNNER(SRadioSet_ctor_1050_87d1, make_radio_set, sizeof(SRadioSet))
CONTROL_RUNNER(SRegion_ctor_1008_e757, make_region, sizeof(SRegion))
CONTROL_RUNNER(SScrollBar_ctor, make_scroll_bar, sizeof(SScrollBar))

const struct oracle_runner control_making_runners[] = {
    { "DlgControl_ctor_1008_ec05", run_DlgControl_ctor_1008_ec05_cases },
    { "SButton_ctor_1008_e799", run_SButton_ctor_1008_e799_cases },
    { "SCheckBox_ctor", run_SCheckBox_ctor_cases },
    { "SEditBox_ctor_1050_89e7", run_SEditBox_ctor_1050_89e7_cases },
    { "SListBox_ctor", run_SListBox_ctor_cases },
    { "SRadioSet_ctor_1050_87d1", run_SRadioSet_ctor_1050_87d1_cases },
    { "SRegion_ctor_1008_e757", run_SRegion_ctor_1008_e757_cases },
    { "SScrollBar_ctor", run_SScrollBar_ctor_cases },
};
const unsigned control_making_runner_count =
    sizeof control_making_runners / sizeof control_making_runners[0];
