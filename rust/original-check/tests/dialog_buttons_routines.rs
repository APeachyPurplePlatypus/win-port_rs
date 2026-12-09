//! The buttons that end the dialogs shown before a game, and the one that plays music,
//! leave in their dialogs what the original ones do.

use colonization_rules::dialog_buttons::*;
use colonization_rules::game::Game;
use colonization_rules::window_ref::WindowRef;
use original_check::assert_matches_original;

/// Matches `oracle/groups/dialog_buttons.c`: every byte of a dialog is this beforehand.
const UNTOUCHED: i16 = 0x5a5a;
const THE_DIALOG: WindowRef = WindowRef(0x1040_0026);

fn game_handling_the_dialogs_event() -> Game {
    let mut game = Game::blank();
    game.event_window = THE_DIALOG;
    game
}

fn changed_bytes(numbers: [i16; 2]) -> i16 {
    numbers
        .into_iter()
        .flat_map(i16::to_le_bytes)
        .zip(UNTOUCHED.to_le_bytes().into_iter().cycle())
        .filter(|(after, before)| after != before)
        .count() as i16
}

type ChoiceRoutine = fn(&Game, &mut ChoiceDialog, i16);

const CHOICE_ROUTINES: [(&str, ChoiceRoutine); 3] = [
    ("Customize_OkButtonClick", customize_ok_button_click),
    (
        "SetDifficulty_OkButtonClick",
        set_difficulty_ok_button_click,
    ),
    ("SetNations_OkButtonClick", set_nations_ok_button_click),
];

/// The OK button, the cancel button, the numbers on either side of the cancel button's,
/// nought, a negative number and one whose low byte is the cancel button's.
///
/// Left out: a click while no window's event is handled, where the original writes
/// through a pointer to nothing; the tests after this one show the port refuses.
#[test]
fn the_choice_dialogs_buttons_match_the_original() {
    const BUTTONS: [i16; 7] = [0x64, 0x65, 0x66, 0, 1, -1, 0x165];

    for (routine, ported_routine) in CHOICE_ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for button in BUTTONS {
            oracle_input.extend(button.to_le_bytes());

            let mut dialog = ChoiceDialog {
                done: UNTOUCHED,
                cancelled: UNTOUCHED,
            };
            ported_routine(&game_handling_the_dialogs_event(), &mut dialog, button);
            let numbers = [dialog.done, dialog.cancelled];
            ported_results.extend(changed_bytes(numbers).to_le_bytes());
            ported_results.extend(numbers.into_iter().flat_map(i16::to_le_bytes));
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// The routine is given nothing; the case's button is not read.
#[test]
fn cdcontrol_win_on_ok_click_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for button in [0i16, 0x65] {
        oracle_input.extend(button.to_le_bytes());

        let mut window = CdControlWindow {
            done: UNTOUCHED,
            ..CdControlWindow::default()
        };
        cdcontrol_win_on_ok_click(&game_handling_the_dialogs_event(), &mut window);
        let numbers = [window.done, UNTOUCHED];
        ported_results.extend(changed_bytes(numbers).to_le_bytes());
        ported_results.extend(numbers.into_iter().flat_map(i16::to_le_bytes));
    }
    assert_matches_original("CDControlWin_OnOkClick", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "Customize_OkButtonClick ends the dialog of no window")]
fn a_click_in_the_customize_dialog_while_no_event_is_handled_is_refused() {
    customize_ok_button_click(&Game::blank(), &mut ChoiceDialog::default(), 0x64);
}

#[test]
#[should_panic(expected = "CDControlWin_OnOkClick ends the dialog of no window")]
fn a_click_in_the_music_window_while_no_event_is_handled_is_refused() {
    cdcontrol_win_on_ok_click(&Game::blank(), &mut CdControlWindow::default());
}
