//! Taking down the windows the colony and Europe screens show to name what the mouse points
//! at.

use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::window_making_copies::{game_win_dtor_1010_2daa, game_win_dtor_1048_dbef};

/// What a screen's label names when it names nothing.
pub const NOTHING_LABELLED: i16 = -1;

/// The original's `label_remove_label`: deletes the colony screen's label, if it shows one,
/// and notes that it names nothing.
pub fn label_remove_label(game: &mut Game, host: &mut (impl Drawing + WindowSystem)) {
    game.labelled_building = NOTHING_LABELLED;
    game.labelled_goods = NOTHING_LABELLED;
    game.labelled_cell = NOTHING_LABELLED;
    if let Some(mut label) = game.colony_label.take() {
        game_win_dtor_1010_2daa(host, &mut label);
    }
}

/// The original's `europe_remove_label`: deletes the Europe screen's label, if it shows one,
/// and notes that it names nothing.
pub fn europe_remove_label(game: &mut Game, host: &mut (impl Drawing + WindowSystem)) {
    game.europe_labelled = NOTHING_LABELLED;
    if let Some(mut label) = game.europe_label.take() {
        game_win_dtor_1048_dbef(host, &mut label);
    }
}
