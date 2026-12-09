/* dialog_buttons.c -- oracle runners for the buttons that end the dialogs shown before a
 * game and the one that plays music.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * The headers this file reads do not lay the dialogs out. A dialog here is
 * DIALOG_OBJECT_BYTES bytes, more than any takes, every byte UNTOUCHED_BYTE before a case,
 * and it is the window whose event is being handled. What a routine wrote is found as the
 * bytes that changed.
 */
#include "oracle_support.h"
#include "records.h"
#include "classes.h"

#define DIALOG_OBJECT_BYTES 0x8000
#define UNTOUCHED_BYTE 0x5a

static char dialog[DIALOG_OBJECT_BYTES];
static i16 button_given;

/* case:   the button clicked (16-bit)
 * answer: how many bytes of the dialog changed, and the two 16-bit numbers that begin at
 *         the first of them (16-bit each) */
static void run_click_cases(void (*click)(void))
{
    i16 numbers[2];
    int changed_bytes;
    int first_changed;
    int position;

    while (read_exactly(&button_given, sizeof button_given)) {
        __builtin_memset(dialog, UNTOUCHED_BYTE, sizeof dialog);
        g_current_window = dialog + PORT_DIALOG_BASE;
        click();
        changed_bytes = 0;
        first_changed = 0;
        for (position = sizeof dialog - 1; position >= 0; position--) {
            if (dialog[position] == (char)UNTOUCHED_BYTE)
                continue;
            changed_bytes++;
            first_changed = position;
        }
        __builtin_memcpy(numbers, dialog + first_changed, sizeof numbers);
        write_i16(changed_bytes);
        write_i16(numbers[0]);
        write_i16(numbers[1]);
    }
}

static void click_Customize_OkButtonClick(void) { Customize_OkButtonClick(button_given); }
static void run_Customize_OkButtonClick_cases(void) { run_click_cases(click_Customize_OkButtonClick); }
static void click_SetDifficulty_OkButtonClick(void) { SetDifficulty_OkButtonClick(button_given); }
static void run_SetDifficulty_OkButtonClick_cases(void) { run_click_cases(click_SetDifficulty_OkButtonClick); }
static void click_SetNations_OkButtonClick(void) { SetNations_OkButtonClick(button_given); }
static void run_SetNations_OkButtonClick_cases(void) { run_click_cases(click_SetNations_OkButtonClick); }
static void click_CDControlWin_OnOkClick(void) { CDControlWin_OnOkClick(); }
static void run_CDControlWin_OnOkClick_cases(void) { run_click_cases(click_CDControlWin_OnOkClick); }

const struct oracle_runner dialog_buttons_runners[] = {
    { "Customize_OkButtonClick", run_Customize_OkButtonClick_cases },
    { "SetDifficulty_OkButtonClick", run_SetDifficulty_OkButtonClick_cases },
    { "SetNations_OkButtonClick", run_SetNations_OkButtonClick_cases },
    { "CDControlWin_OnOkClick", run_CDControlWin_OnOkClick_cases },
};
const unsigned dialog_buttons_runner_count =
    sizeof dialog_buttons_runners / sizeof dialog_buttons_runners[0];
