//! The work buffer's dialog: the map's drawing port shown as it is, in a window of its own,
//! until that window is closed.

use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{port_height_1048_d86c, port_width_1048_d853, Port};
use crate::event_table::{set_on_close_1048_df3e, EventTable, Handler};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::{Rect, ScreenBox};
use crate::window_making::game_win_init;
use crate::window_making::GameWindowParts;
use crate::window_making_copies::{game_win_ctor_1048_dc74, game_win_dtor_1048_dbef};
use crate::window_object::{DialogWindow, GameWindow, WindowMaking};
use crate::window_ref::{EventWindow, Screen, WindowRef};
use crate::window_system::{show_window_1048_dd42, win_center_1048_d80b};

/// Where the original keeps [`crate::window_marks::work_buffer_dismiss_handler`], as a window
/// names its handlers.
pub const WORK_BUFFER_DISMISS_HANDLER: Handler = Handler(0x1048_ae31);

const TITLE: &[u8] = b"Work Buffer";
const STYLE: i16 = 0x269;

/// The original's `show_work_buffer_dialog`: opens a window over the main window as large
/// as the map's drawing port, centred, copies the port into it and waits, handling the
/// system's events, until the window is closed.
pub fn show_work_buffer_dialog(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    controls: &Controls,
) {
    let mut window = new_window();
    let map_port = game.map_drawing.port;
    let making = WindowMaking {
        title: TITLE,
        style: STYLE,
        place: ScreenBox {
            x: 0,
            y: 0,
            width: port_width_1048_d853(&map_port),
            height: port_height_1048_d86c(&map_port),
        },
    };
    let colors = game.game_palette;
    game_win_init(
        host,
        &mut window,
        WindowRef::ON_THE_STACK,
        &making,
        GAME_PALETTE_AT,
        &colors,
        &game.main_window,
    );
    win_center_1048_d80b(host, &window.screen);
    set_on_close_1048_df3e(&mut window.table, WORK_BUFFER_DISMISS_HANDLER);
    let whole_port = Rect {
        left: 0,
        top: 0,
        right: port_width_1048_d853(&map_port),
        bottom: port_height_1048_d86c(&map_port),
    };
    host.copy_to_port(&map_port, &window.port, &whole_port, &whole_port);
    show_window_1048_dd42(host, controls, &window.screen, &window.dialog);
    while !game.is_work_buffer_dismissed {
        host.do_dialog_task(game, &window.table);
    }
    game.is_work_buffer_dismissed = false;
    game_win_dtor_1048_dbef(host, &mut window);
}

fn new_window() -> GameWindowParts {
    let mut window = GameWindowParts {
        port: Port::default(),
        screen: Screen::default(),
        table: EventTable::EMPTY,
        events: EventWindow::default(),
        dialog: DialogWindow::default(),
        game: GameWindow::default(),
    };
    game_win_ctor_1048_dc74(&mut window);
    window
}
