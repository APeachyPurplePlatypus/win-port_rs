//! The window that shows a picture behind a screen of the game.

use crate::drawing::Port;
use crate::game::Game;
use crate::game_window::game_win_resize_port;
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::Rect;
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::mshide_window_of_1050_8cd8;

/// What the backdrop window keeps besides what every game window does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BackdropWindow {
    /// Which half of its picture the window shows, [`HIDDEN`] while it shows none.
    pub shown_half: i16,
}

/// What `shown_half` holds while the window is hidden.
pub const HIDDEN: i16 = -1;

/// What the drawing port of a hidden backdrop is made anew over.
const HIDDEN_AREA: Rect = Rect {
    left: 0,
    top: 0,
    right: 1,
    bottom: 1,
};

/// The original's `win_hide_1050_6e73`: hides the backdrop window, makes its drawing port
/// anew over one dot, and notes that it shows neither half of its picture.
pub fn win_hide_1050_6e73(
    host: &mut (impl Drawing + WindowSystem),
    backdrop: &mut BackdropWindow,
    port: &mut Port,
    screen: &Screen,
) {
    mshide_window_of_1050_8cd8(host, screen);
    game_win_resize_port(host, port, screen, &HIDDEN_AREA);
    backdrop.shown_half = HIDDEN;
}

/// The original's `hide_owner_window`: hides the backdrop window while its event is being
/// handled, and gives nought.
pub fn hide_owner_window(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    backdrop: &mut BackdropWindow,
    port: &mut Port,
    screen: &Screen,
) -> i16 {
    if game.event_window != WindowRef::NONE {
        win_hide_1050_6e73(host, backdrop, port, screen);
    }
    0
}
