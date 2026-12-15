//! Marks the windows leave in the game's state for one another.

use crate::event_table::Handler;
use crate::game::Game;
use crate::window_ref::{event_win_end_modal, EventWindow, WindowRef};

/// Where the original keeps [`set_done_flag_1008_b362`], as a window names its handlers.
pub const SET_DONE_FLAG_1008_B362: Handler = Handler(0x1008_b362);
/// Where the original keeps [`set_done_flag_1008_b37c`], as a window names its handlers.
pub const SET_DONE_FLAG_1008_B37C: Handler = Handler(0x1008_b37c);

/// The original's `super_win_set_open`: notes that the super window is up, when told so.
/// Told otherwise, it leaves the note as it was.
pub fn super_win_set_open(game: &mut Game, is_open: i16) {
    if is_open != 0 {
        game.is_super_window_open = true;
    }
}

/// The original's `flag_4bee_set`: raises a mark that nothing in the 1995 program reads.
pub fn flag_4bee_set(game: &mut Game) {
    game.is_mark_4bee_raised = true;
}

/// The original's `set_done_flag_1008_b362`: a button of a dialog notes that the dialog is
/// done, which the routine that opened it waits for.
pub fn set_done_flag_1008_b362(game: &mut Game) {
    game.is_dialog_done = true;
}

/// The original's `set_done_flag_1008_b37c`: a button of a dialog notes that the dialog is
/// done, which the routine that opened it waits for.
pub fn set_done_flag_1008_b37c(game: &mut Game) {
    game.is_dialog_done = true;
}

const QUIT_WAS_NOTED: i16 = 1;

/// The original's `set_quit_flag`: notes that the game is to end, and says that it did.
pub fn set_quit_flag(game: &mut Game) -> i16 {
    game.is_quitting = true;
    QUIT_WAS_NOTED
}

/// Where the original keeps [`opening_dismiss_1040_7d80`], as a window names its handlers.
pub const OPENING_DISMISS_1040_7D80: Handler = Handler(0x1040_7d80);
/// Where the original keeps [`opening_dismiss_1040_7d94`], as a window names its handlers.
pub const OPENING_DISMISS_1040_7D94: Handler = Handler(0x1040_7d94);

/// The original's `opening_dismiss_1040_7d80`: notes that the player has sent the opening
/// film away.
pub fn opening_dismiss_1040_7d80(game: &mut Game) {
    game.is_opening_dismissed = true;
}

/// The original's `opening_dismiss_1040_7d94`: notes that the player has sent the opening
/// film away.
pub fn opening_dismiss_1040_7d94(game: &mut Game) {
    game.is_opening_dismissed = true;
}

const DISMISSAL_WAS_NOTED: i16 = 1;

/// The original's `viewer_dismiss_handler`: notes that the player has sent the picture
/// viewer away, and says that it did.
pub fn viewer_dismiss_handler(game: &mut Game) -> i16 {
    game.is_viewer_dismissed = true;
    DISMISSAL_WAS_NOTED
}

/// The original's `work_buffer_dismiss_handler`: notes that the player has sent the work
/// buffer's dialog away, and says that it did.
pub fn work_buffer_dismiss_handler(game: &mut Game) -> i16 {
    game.is_work_buffer_dismissed = true;
    DISMISSAL_WAS_NOTED
}

fn dismiss_bordered_window(game: &mut Game) {
    game.is_bordered_window_dismissed = true;
    let mut window = game.bordered_window;
    event_win_end_modal(game, &mut window);
    game.bordered_window = window;
}

/// The original's `bordered_win_dismiss_1020_665a`: notes that the bordered window was
/// sent away, which nothing in the 1995 program reads, and ends its modal loop.
pub fn bordered_win_dismiss_1020_665a(game: &mut Game) {
    dismiss_bordered_window(game);
}

/// The original's `bordered_win_dismiss_1020_667c`: notes that the bordered window was
/// sent away, which nothing in the 1995 program reads, and ends its modal loop.
pub fn bordered_win_dismiss_1020_667c(game: &mut Game) {
    dismiss_bordered_window(game);
}

/// The step at which the window about the game has shown all its pictures but the last.
const ABOUT_STEP_WITH_THE_LAST_PICTURE_LEFT: i16 = 0xf;
const ABOUT_STEP_AFTER_THE_LAST_PICTURE: i16 = 0x10;

/// A key or a click in the window about the game: skips to the end of its pictures, or
/// sends the window away once they are all but shown.
fn hurry_about_window(game: &mut Game) {
    if game.about_step < ABOUT_STEP_WITH_THE_LAST_PICTURE_LEFT {
        game.about_step = ABOUT_STEP_AFTER_THE_LAST_PICTURE;
    } else {
        game.is_about_done = true;
    }
}

/// Where the original keeps [`about_win_keys`], as a window names its handlers.
pub const ABOUT_WIN_KEYS: Handler = Handler(0x1060_7f10);

/// The original's `AboutWin_Keys`: a key pressed in the window about the game skips to
/// the end of its pictures, or sends the window away once they are all but shown.
pub fn about_win_keys(game: &mut Game) {
    hurry_about_window(game);
}

/// Where the original keeps [`about_win_mouse`], as a window names its handlers.
pub const ABOUT_WIN_MOUSE: Handler = Handler(0x1060_7eed);

/// The original's `AboutWin_Mouse`: a click in the window about the game skips to the end
/// of its pictures, or sends the window away once they are all but shown.
pub fn about_win_mouse(game: &mut Game) {
    hurry_about_window(game);
}

/// The original's `ClosingWin_Keys`: notes that the player has sent the closing pictures
/// away with a key.
pub fn closing_win_keys(game: &mut Game) {
    game.is_closing_dismissed = true;
}

/// The original's `ClosingWin_Mouse`: notes that the player has sent the closing pictures
/// away with a click.
pub fn closing_win_mouse(game: &mut Game) {
    game.is_closing_dismissed = true;
}

/// A key or a click sends away the window that waits for one, unless the super window is
/// up.
fn dismiss_unless_super_window_is_open(game: &mut Game) {
    if !game.is_super_window_open {
        game.is_modal_done = true;
    }
}

/// The original's `SuperWin_KeyDown`: a key sends away the window that waits for one,
/// unless the super window is up.
pub fn super_win_key_down(game: &mut Game) {
    dismiss_unless_super_window_is_open(game);
}

/// The original's `SuperWin_LeftMouseDown`: a click of the left button sends away the
/// window that waits for one, unless the super window is up.
pub fn super_win_left_mouse_down(game: &mut Game) {
    dismiss_unless_super_window_is_open(game);
}

/// The original's `SuperWin_RightMouseDown`: a click of the right button sends away the
/// window that waits for one, unless the super window is up.
pub fn super_win_right_mouse_down(game: &mut Game) {
    dismiss_unless_super_window_is_open(game);
}

/// The original's `fame_OnLMouseDown`: a click on the hall of fame ends its modal loop.
/// The original finds the hall of fame as the window whose event is being handled.
///
/// Panics while no window's event is being handled, where the original would write
/// through a pointer to nothing.
pub fn fame_on_lmouse_down(game: &mut Game, hall_of_fame: &mut EventWindow) {
    assert!(
        game.event_window != WindowRef::NONE,
        "fame_OnLMouseDown ends the modal loop of no window"
    );
    event_win_end_modal(game, hall_of_fame);
}
