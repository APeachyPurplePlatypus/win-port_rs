//! Marks the windows leave in the game's state for one another.

use crate::game::Game;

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
