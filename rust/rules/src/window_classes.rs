//! Making and letting go of the window objects of the game's own classes, each made of the
//! parts every window object has and parts of its own.

use crate::event_table::EventTable;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::window_making::{game_win_ctor_1008_d8ee, game_win_dtor_1008_d965, GameWindowParts};
use crate::window_making_copies::{
    event_win_ctor_1020_af50, event_win_ctor_1038_8a1d, event_win_ctor_1060_6a56,
    event_win_dtor_1050_9013, game_win_ctor_1020_aa4a, game_win_ctor_1038_89a6,
    game_win_ctor_1060_69df, game_win_dtor_1050_8044,
};
use crate::window_ref::{EventWindow, Screen};

/// The original's `DebugWin_ctor`: a window object for the debugging window, which has
/// nothing besides a game window's parts.
pub fn debug_win_ctor(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `DebugWin_dtor`: lets go of the debugging window's object.
pub fn debug_win_dtor(host: &mut (impl Drawing + WindowSystem), window: &mut GameWindowParts) {
    game_win_dtor_1008_d965(host, window);
}

/// The parts of a window object that shows a picture over a window as large as the desktop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuperWindowParts {
    /// The window the picture is shown in.
    pub window: GameWindowParts,
    /// The window as large as the desktop that the picture is shown over.
    pub backdrop_screen: Screen,
    pub backdrop_table: EventTable,
    pub backdrop_events: EventWindow,
}

/// The original's `SuperWin_ctor_1020_ac8d`: module 1020's way of making a window object
/// that shows a picture over the desktop.
pub fn super_win_ctor_1020_ac8d(window: &mut SuperWindowParts) {
    game_win_ctor_1020_aa4a(&mut window.window);
    event_win_ctor_1020_af50(
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
        &mut window.backdrop_events,
    );
}

/// The original's `SuperWin_ctor_1038_879e`: module 1038's way of making a window object
/// that shows a picture over the desktop.
pub fn super_win_ctor_1038_879e(window: &mut SuperWindowParts) {
    game_win_ctor_1038_89a6(&mut window.window);
    event_win_ctor_1038_8a1d(
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
        &mut window.backdrop_events,
    );
}

/// The original's `SuperWin_ctor_1060_6068`: module 1060's way of making a window object
/// that shows a picture over the desktop.
pub fn super_win_ctor_1060_6068(window: &mut SuperWindowParts) {
    game_win_ctor_1060_69df(&mut window.window);
    event_win_ctor_1060_6a56(
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
        &mut window.backdrop_events,
    );
}

/// The original's `SuperWin_dtor`: the picture over the desktop is no longer open; lets go
/// of the window as large as the desktop, then of the window the picture is shown in.
pub fn super_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    game: &mut Game,
    window: &mut SuperWindowParts,
) {
    game.is_super_window_open = false;
    event_win_dtor_1050_9013(
        host,
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
    );
    game_win_dtor_1050_8044(host, &mut window.window);
}
