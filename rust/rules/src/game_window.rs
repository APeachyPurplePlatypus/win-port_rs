//! Drawing a game window afresh.

use crate::drawing::Port;
use crate::game::Game;
use crate::host::{Drawing, Handlers, WindowSystem};
use crate::window_object::{call_relayout_handler, GameWindow};
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::copy_all_to_screen_1060_ae72;

/// The original's `GameWin_Redraw`: makes a game window the one whose event is being
/// handled, has it lay itself out again, and copies all of its drawing port onto its
/// window. `window_object` is where the original keeps the window object.
pub fn game_win_redraw(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    window_object: WindowRef,
    window: &GameWindow,
    port: &Port,
    screen: &Screen,
) {
    game.event_window = window_object;
    call_relayout_handler(host, window);
    copy_all_to_screen_1060_ae72(host, port, screen);
}
