//! The windows of the colony screen and of Europe's screen: what each shows, the messages
//! written on them, and what closing them leaves behind.

use crate::child_window::{col_child_add_to_message, text_number_of_word, OwnMessage};
use crate::current::{set_colony, set_europe};
use crate::game::Game;
use crate::host::WindowSystem;
use crate::window_ref::Screen;
use crate::window_system::{
    mshide_window_of_1010_eb6e, msset_focus_of_1010_eb8f, msset_focus_of_1048_e0cd,
};

/// What a screen shows while it is closed.
const NOTHING_SHOWN: i16 = -1;

/// The Europe screen's own part of its window object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EuropeWindow {
    /// The power whose Europe the screen shows.
    pub nation: i16,
}

/// The colony screen's own part of its window object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColonyWindow {
    /// The colony the screen shows.
    pub colony: i16,
}

/// The original's `EuropeWin_Done`: the Europe screen shows no power's Europe any more,
/// and the main window has the keyboard again.
pub fn europe_win_done(
    game: &mut Game,
    system: &mut impl WindowSystem,
    europe_window: &mut EuropeWindow,
) {
    europe_window.nation = NOTHING_SHOWN;
    game.is_europe_screen_open = false;
    msset_focus_of_1048_e0cd(system, &game.main_window);
}

/// The original's `ColonyWin_Done`: hides the colony screen, which shows no colony any
/// more, and gives the main window the keyboard again.
pub fn colony_win_done(
    game: &Game,
    system: &mut impl WindowSystem,
    colony_window: &mut ColonyWindow,
    colony_screen: &Screen,
) {
    mshide_window_of_1010_eb6e(system, colony_screen);
    colony_window.colony = NOTHING_SHOWN;
    msset_focus_of_1010_eb8f(system, &game.main_window);
}

/// The original's `ColonyWin_ColonyMessage`: makes the colony the screen shows current,
/// and adds one of the colony screen's words to the screen's message, with a space after
/// it.
pub fn colony_win_colony_message(
    game: &mut Game,
    colony_window: &ColonyWindow,
    message: &mut OwnMessage,
    word: i16,
) {
    set_colony(game, colony_window.colony);
    let text_number =
        text_number_of_word(&game.colony_message_words, word, "ColonyWin_ColonyMessage");
    col_child_add_to_message(message, &game.text_pool, text_number);
}

/// The original's `EuropeWin_EuropeMessage`: makes the power whose Europe the screen shows
/// current, and adds one of the colony screen's words to the screen's message, with a
/// space after it.
pub fn europe_win_europe_message(
    game: &mut Game,
    europe_window: &EuropeWindow,
    message: &mut OwnMessage,
    word: i16,
) {
    set_europe(game, europe_window.nation);
    let text_number =
        text_number_of_word(&game.colony_message_words, word, "EuropeWin_EuropeMessage");
    col_child_add_to_message(message, &game.text_pool, text_number);
}
