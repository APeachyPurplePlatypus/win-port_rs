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

const struct oracle_runner control_chain_runners[] = {
    { "DialogWin_AddControl", run_DialogWin_AddControl_cases },
    { "DialogWin_RemoveControl", run_DialogWin_RemoveControl_cases },
};
const unsigned control_chain_runner_count =
    sizeof control_chain_runners / sizeof control_chain_runners[0];
