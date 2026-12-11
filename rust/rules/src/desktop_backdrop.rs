//! The window that covers the desktop behind the game's dialogs while no screen of the game
//! is open.

use crate::event_table::EventTable;
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::host::WindowSystem;
use crate::screen_area::{rect_height_1008_d5ee, rect_width_1008_d5cf, ScreenBox};
use crate::window_making::{
    event_win_ctor_1008_d500, event_win_dtor_1008_d632, event_win_init, EventWindowParts,
};
use crate::window_object::WindowMaking;
use crate::window_ref::{set_popup_parent, EventWindow, Screen, WindowRef, MAIN_WINDOW_OBJECT};
use crate::window_system::{win_set_back_color_1008_d60e, win_show};

/// Where the port keeps the backdrop's window object, which the original makes with `new` on
/// its heap: a segment far above those of the original's own data.
pub const BACKDROP_OBJECT: WindowRef = WindowRef(0x8100_0000);
/// Where the original keeps the game's own table of colours, as `import/addresses.json`
/// records it: the number of its segment above its place in that segment.
pub const GAME_PALETTE_AT: FarPointer = FarPointer((20 << 16) | 428);

const BACKDROP_STYLE: i16 = 0x801;
const BLACK: i16 = 0;

/// The original's `OpenBackdrop`: unless it is open already, hides the menu bar and opens a
/// black window as large as the desktop, drawn with the game's own colours, which popups
/// then open over.
pub fn open_backdrop(game: &mut Game, system: &mut impl WindowSystem) {
    if game.backdrop_window != WindowRef::NONE {
        return;
    }
    system.hide_menu_bar();
    let desktop = system.desktop_size();
    let mut backdrop = new_event_window();
    game.backdrop_window = BACKDROP_OBJECT;
    let making = WindowMaking {
        title: b"",
        style: BACKDROP_STYLE,
        place: ScreenBox {
            x: 0,
            y: 0,
            width: rect_width_1008_d5cf(&desktop),
            height: rect_height_1008_d5ee(&desktop),
        },
    };
    event_win_init(
        system,
        &mut backdrop.screen,
        &mut backdrop.table,
        BACKDROP_OBJECT,
        &making,
        GAME_PALETTE_AT,
        &game.game_palette,
    );
    win_set_back_color_1008_d60e(system, &backdrop.screen, BLACK);
    set_popup_parent(game, BACKDROP_OBJECT);
    win_show(system, &backdrop.screen);
    game.backdrop = Some(backdrop);
}

fn new_event_window() -> EventWindowParts {
    let mut window = EventWindowParts {
        screen: Screen::default(),
        table: EventTable::EMPTY,
        events: EventWindow::NOT_RUNNING,
    };
    event_win_ctor_1008_d500(&mut window.screen, &mut window.table, &mut window.events);
    window
}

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
