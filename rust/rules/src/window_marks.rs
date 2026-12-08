//! Marks the windows leave in the game's state for one another.

use crate::game::Game;
use crate::window_ref::event_win_end_modal;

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
