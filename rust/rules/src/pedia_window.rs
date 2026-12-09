//! Closing the window of the game's encyclopedia.

use crate::drawing::Port;
use crate::drawn_text::PediaWindow;
use crate::game::Game;
use crate::game_window::{game_win_resize_port, grport_resize_port};
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::Rect;
use crate::window_ref::{event_win_end_modal, EventWindow, Screen, WindowRef};
use crate::window_system::{mshide_window_of_1060_691b, win_set_focus};

/// The encyclopedia's window as a routine that closes it takes it.
pub struct PediaWindowParts<'a> {
    pub window: &'a mut PediaWindow,
    pub screen: &'a Screen,
    pub event_window: &'a mut EventWindow,
    /// The drawing port of the window itself.
    pub window_port: &'a mut Port,
    /// The drawing port the list of entries is drawn on.
    pub list_port: &'a mut Port,
}

/// What the drawing ports of a hidden encyclopedia are made anew over.
const HIDDEN_AREA: Rect = Rect {
    left: 0,
    top: 0,
    right: 1,
    bottom: 1,
};
const NO_CATEGORY: i16 = -1;

/// The original's `PediaWin_Done`: closes the encyclopedia. Opened to be answered before
/// anything else, it ends its modal loop; otherwise it is hidden, its two drawing ports
/// are made anew over one dot, and the main window is given the keyboard. Either way it
/// shows no group of entries afterwards.
///
/// The original makes the list's port anew through the one routine it looks up in the
/// object; for a port that is not a window's that is `GRPort_ResizePort`.
pub fn pedia_win_done(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    pedia: PediaWindowParts,
) {
    let is_modal = pedia.window.modal != 0;
    if !is_modal {
        mshide_window_of_1060_691b(host, pedia.screen);
        game_win_resize_port(host, pedia.window_port, pedia.screen, &HIDDEN_AREA);
        grport_resize_port(host, pedia.list_port, Some(&HIDDEN_AREA));
    }
    pedia.window.category = NO_CATEGORY;
    if is_modal {
        pedia.window.initialised = 0;
        event_win_end_modal(game, pedia.event_window);
    } else {
        let main_window = game.main_window;
        win_set_focus(host, &main_window);
    }
}

/// The original's `PediaWin_OnOKClick`: a click on the encyclopedia's OK button closes
/// it. The original finds the encyclopedia as the window whose event is being handled,
/// and does nothing while there is none.
pub fn pedia_win_on_okclick(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    pedia: PediaWindowParts,
) {
    if game.event_window == WindowRef::NONE {
        return;
    }
    pedia_win_done(game, host, pedia);
}
