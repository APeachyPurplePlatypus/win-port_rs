//! The buttons that end the dialogs shown before a game and the one that plays music.
//! The original finds a dialog as the window whose event is being handled.

use crate::game::Game;
use crate::window_ref::WindowRef;

/// The button that cancels a dialog, as its click names it.
const CANCEL_BUTTON: i16 = 0x65;
const DIALOG_IS_DONE: i16 = 1;
const DIALOG_WAS_CANCELLED: i16 = 1;

/// What a dialog that asks for a choice keeps about how it ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChoiceDialog {
    pub done: i16,
    pub cancelled: i16,
}

/// What the window that plays music keeps of its own: whether it has ended, and the
/// state of the disc as its buttons left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CdControlWindow {
    pub done: i16,
    /// Not nought while the track is paused.
    pub paused: i16,
    /// The number of the track being played.
    pub track: i16,
    /// Not nought while no track is being played.
    pub stopped: i16,
    /// Which way the tray button works next: not nought where its next press stops the
    /// disc and opens the tray, nought where it closes the tray.
    pub tray_open: i16,
}

fn refuse_without_event_window(game: &Game, routine: &str) {
    assert!(
        game.event_window != WindowRef::NONE,
        "{routine} ends the dialog of no window"
    );
}

fn end_choice_dialog(game: &Game, dialog: &mut ChoiceDialog, button: i16, routine: &str) {
    refuse_without_event_window(game, routine);
    dialog.done = DIALOG_IS_DONE;
    if button == CANCEL_BUTTON {
        dialog.cancelled = DIALOG_WAS_CANCELLED;
    }
}

/// The original's `Customize_OkButtonClick`: a click on either button of the dialog that names the colonists ends it,
/// and the cancel button marks it cancelled.
///
/// Panics while no window's event is being handled, where the original would write
/// through a pointer to nothing.
pub fn customize_ok_button_click(game: &Game, dialog: &mut ChoiceDialog, button: i16) {
    end_choice_dialog(game, dialog, button, "Customize_OkButtonClick");
}

/// The original's `SetDifficulty_OkButtonClick`: a click on either button of the dialog that asks how hard the game is to be ends it,
/// and the cancel button marks it cancelled.
///
/// Panics while no window's event is being handled, where the original would write
/// through a pointer to nothing.
pub fn set_difficulty_ok_button_click(game: &Game, dialog: &mut ChoiceDialog, button: i16) {
    end_choice_dialog(game, dialog, button, "SetDifficulty_OkButtonClick");
}

/// The original's `SetNations_OkButtonClick`: a click on either button of the dialog that asks which power to play ends it,
/// and the cancel button marks it cancelled.
///
/// Panics while no window's event is being handled, where the original would write
/// through a pointer to nothing.
pub fn set_nations_ok_button_click(game: &Game, dialog: &mut ChoiceDialog, button: i16) {
    end_choice_dialog(game, dialog, button, "SetNations_OkButtonClick");
}

/// The original's `CDControlWin_OnOkClick`: a click on the OK button of the window that plays music ends it.
///
/// Panics while no window's event is being handled, where the original would write
/// through a pointer to nothing.
pub fn cdcontrol_win_on_ok_click(game: &Game, window: &mut CdControlWindow) {
    refuse_without_event_window(game, "CDControlWin_OnOkClick");
    window.done = DIALOG_IS_DONE;
}
