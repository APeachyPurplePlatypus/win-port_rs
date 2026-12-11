//! The window that covers the desktop behind the game's dialogs while no screen of the game
//! is open.

use crate::game::Game;
use crate::host::WindowSystem;
use crate::window_making::event_win_dtor_1008_d632;
use crate::window_ref::{set_popup_parent, WindowRef, MAIN_WINDOW_OBJECT};

/// The original's `CloseBackdrop`: deletes the window that covers the desktop, if it is
/// open, has popups open over the main window again, and shows the menu bar.
pub fn close_backdrop(game: &mut Game, system: &mut impl WindowSystem) {
    if game.backdrop_window == WindowRef::NONE {
        return;
    }
    let mut backdrop = game.backdrop.take().unwrap_or_else(|| {
        panic!(
            "CloseBackdrop deletes the backdrop at {:#010x}, which is not kept",
            game.backdrop_window.0
        )
    });
    event_win_dtor_1008_d632(system, &mut backdrop.screen, &mut backdrop.table);
    game.backdrop_window = WindowRef::NONE;
    set_popup_parent(game, MAIN_WINDOW_OBJECT);
    system.show_menu_bar();
}
