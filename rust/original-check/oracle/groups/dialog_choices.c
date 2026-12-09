/* dialog_choices.c -- oracle runners for the routines that say which box of a dialog the
 * mouse is over.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"
#include "classes.h"

#define CUSTOMIZE_BOXES 12

/* The two dialogs with fixed boxes read nothing of the dialog they are handed.
 * case:   where the mouse is, across and down (16-bit each)
 * answer: the box it is over, from one, or nought (16-bit) */
static void run_SetDifficulty_TrackMouse_cases(void)
{
    i16 place[2];

    while (read_exactly(place, sizeof place))
        write_i16(SetDifficulty_TrackMouse(0, place[0], place[1]));
}

static void run_SetNations_TrackMouse_cases(void)
{
    i16 place[2];

    while (read_exactly(place, sizeof place))
        write_i16(SetNations_TrackMouse(0, place[0], place[1]));
}

/* The dialog's boxes follow the part of it every game window has.
 * case:   the left, top, right and bottom of each of the twelve boxes, then where the
 *         mouse is, across and down (16-bit each)
 * answer: the box it is over, from one, or nought (16-bit) */
static void run_Customize_TrackMouse_cases(void)
{
    static char dialog[PORT_SIZEOF_GAMEWIN + CUSTOMIZE_BOXES * sizeof(RECT)];
    struct {
        i16 boxes[CUSTOMIZE_BOXES][4];
        i16 place[2];
    } given;
    RECT *boxes = (RECT *)(dialog + PORT_SIZEOF_GAMEWIN);
    int number;

    while (read_exactly(&given, sizeof given)) {
        for (number = 0; number < CUSTOMIZE_BOXES; number++) {
            boxes[number].left = given.boxes[number][0];
            boxes[number].top = given.boxes[number][1];
            boxes[number].right = given.boxes[number][2];
            boxes[number].bottom = given.boxes[number][3];
        }
        write_i16(Customize_TrackMouse((void *)dialog, given.place[0], given.place[1]));
    }
}

const struct oracle_runner dialog_choices_runners[] = {
    { "SetDifficulty_TrackMouse", run_SetDifficulty_TrackMouse_cases },
    { "SetNations_TrackMouse", run_SetNations_TrackMouse_cases },
    { "Customize_TrackMouse", run_Customize_TrackMouse_cases },
};
const unsigned dialog_choices_runner_count =
    sizeof dialog_choices_runners / sizeof dialog_choices_runners[0];
