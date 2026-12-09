//! Drawing a game window afresh.

use crate::drawing::{port_height_1060_af15, port_width_1060_aef6, Port};
use crate::game::Game;
use crate::host::{Drawing, Handlers, WindowSystem};
use crate::screen_area::{rect_height_1060_aeaf, rect_width_1060_ae90, Rect};
use crate::window_object::{
    call_relayout_handler, get_ctable_1060_af34, win_set_client_size_1060_aecf, GameWindow,
};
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

const PORT_MADE: i16 = 1;
const PORT_NOT_MADE: i16 = 0;

/// The original's `GRPort_ResizePort`: makes a drawing port anew over an area, and gives
/// what the system gives for that: 1 when the port was made.
pub fn grport_resize_port(host: &mut impl Drawing, port: &mut Port, area: Option<&Rect>) -> i16 {
    host.init_port(port, area)
}

/// The original's `GameWin_ResizePort`: makes a game window's drawing port anew over an
/// area and, when the system gives 1 for that, makes the inside of the window as wide and
/// as high as the area. Gives 1 then, and 0 otherwise.
pub fn game_win_resize_port(
    host: &mut (impl Drawing + WindowSystem),
    port: &mut Port,
    screen: &Screen,
    area: &Rect,
) -> i16 {
    if grport_resize_port(host, port, Some(area)) != PORT_MADE {
        return PORT_NOT_MADE;
    }
    win_set_client_size_1060_aecf(
        host,
        screen,
        rect_width_1060_ae90(area),
        rect_height_1060_aeaf(area),
    );
    PORT_MADE
}

/// The original's `GameWin_Resize`: where a game window's drawing port is not already
/// `width` wide and `height` high, makes the port anew at that size, has it take the
/// window's colours, and draws the window afresh as [`game_win_redraw`] does, whether or
/// not the system had a surface for the port. `window_object` is where the original
/// keeps the window object.
#[allow(clippy::too_many_arguments)]
pub fn game_win_resize(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    window_object: WindowRef,
    window: &GameWindow,
    port: &mut Port,
    screen: &Screen,
    width: i16,
    height: i16,
) {
    let is_that_size_already =
        port_width_1060_aef6(port) == width && port_height_1060_af15(port) == height;
    if is_that_size_already {
        return;
    }
    let area = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    game_win_resize_port(host, port, screen, &area);
    host.sync_port_colors(port, get_ctable_1060_af34(screen));
    game_win_redraw(game, host, window_object, window, port, screen);
}
