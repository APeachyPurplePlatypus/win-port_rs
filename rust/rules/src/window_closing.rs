//! What the game's windows do as they are closed.

use crate::game::Game;
use crate::host::WindowSystem;
use crate::window_ref::{event_win_end_modal, EventWindow, Screen, WindowRef};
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
