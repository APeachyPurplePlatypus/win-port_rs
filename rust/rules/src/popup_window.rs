//! Making the window a popup is shown in.

use crate::desktop_backdrop::{BACKDROP_OBJECT, GAME_PALETTE_AT};
use crate::event_table::{set_on_keydown_after_1050_8544, Handler};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::popup::Popup;
use crate::screen_area::{rect_height_1050_832b, rect_width_1050_830c, ScreenBox};
use crate::text::terminated_text;
use crate::window_classes::ReportWindowParts;
use crate::window_making::game_win_init;
use crate::window_making_copies::game_win_ctor_1050_84a8;
use crate::window_object::{set_relayout_handler_1050_857d, WindowMaking};
use crate::window_ref::{
    popup_owner_get, Screen, WindowRef, MAIN_WINDOW_OBJECT, REPORT_WINDOW_DIALOG,
};
use crate::window_system::win_center_1050_851f;

const ROUTINE: &str = "Popup_make_window";

/// Where the port keeps the window object a popup makes, which the original makes on its
/// heap: a segment far above those of the original's own data.
pub const POPUP_WINDOW_OBJECT: WindowRef = WindowRef(0x8400_0000);
const POPUP_WINDOW_STYLE: i16 = 0xc01;

/// The original's `key_click`, which a popup's window calls after a key is pressed.
pub const KEY_CLICK: Handler = Handler(0x1050_2dcb);
/// The original's `port_update`, which lays a popup's window out again.
pub const PORT_UPDATE: Handler = Handler(0x1050_3319);

/// What `Popup_make_window` gives: whether it made the popup's window.
pub const WINDOW_MADE: i16 = 1;
pub const WINDOW_KEPT: i16 = 0;

/// The largest desktop on which a popup's window is left where the popup placed it.
const LARGEST_DESKTOP_LEFT_IN_PLACE: (i16, i16) = (0x280, 0x1e0);

/// The original's `Popup_make_window`: makes the window the popup is shown in, where the
/// popup has none yet, titled with the popup's title, at the place and size the popup
/// worked out, over the window popups open over; centres it on a desktop larger than 640
/// by 480, and has its keys and its laying out go to the popup. Gives `WINDOW_KEPT` where
/// the popup has its window already. The original's heap never runs out in the port, so
/// the window is always made.
pub fn popup_make_window(
    game: &Game,
    host: &mut (impl WindowSystem + Drawing),
    report: &ReportWindowParts,
    popup: &mut Popup,
) -> i16 {
    if popup.window_object.is_some() {
        return WINDOW_KEPT;
    }
    popup.window_object = Some(POPUP_WINDOW_OBJECT);
    game_win_ctor_1050_84a8(&mut popup.window);
    let title = match popup.title {
        Some(place) => terminated_text(popup.arena.locked_memory(ROUTINE), place, ROUTINE).to_vec(),
        None => Vec::new(),
    };
    let desktop = host.desktop_size();
    let making = WindowMaking {
        title: &title,
        style: POPUP_WINDOW_STYLE,
        place: ScreenBox {
            x: popup.window_left,
            y: popup.window_top,
            width: popup.window_width,
            height: popup.window_height,
        },
    };
    game_win_init(
        host,
        &mut popup.window,
        POPUP_WINDOW_OBJECT,
        &making,
        GAME_PALETTE_AT,
        &game.game_palette,
        &popup_owner_screen(game, report),
    );
    let (widest, highest) = LARGEST_DESKTOP_LEFT_IN_PLACE;
    if rect_width_1050_830c(&desktop) > widest || rect_height_1050_832b(&desktop) > highest {
        win_center_1050_851f(host, &popup.window.screen);
    }
    set_on_keydown_after_1050_8544(&mut popup.window.table, KEY_CLICK);
    set_relayout_handler_1050_857d(&mut popup.window.game, PORT_UPDATE);
    WINDOW_MADE
}

/// The window objects popups may open over.
enum PopupOwner {
    MainWindow,
    Backdrop,
    ReportWindow,
}

/// Which window object popups open over: the main window, the backdrop while it is open, or
/// the report window.
fn popup_owner(game: &Game, routine: &str) -> PopupOwner {
    match popup_owner_get(game) {
        MAIN_WINDOW_OBJECT => PopupOwner::MainWindow,
        REPORT_WINDOW_DIALOG => PopupOwner::ReportWindow,
        BACKDROP_OBJECT if game.backdrop.is_some() => PopupOwner::Backdrop,
        BACKDROP_OBJECT => panic!("{routine} finds popups opening over the backdrop, which is not open"),
        other => panic!(
            "{routine} finds popups opening over the window object at {:#010x}, which the port does not keep",
            other.0
        ),
    }
}

fn popup_owner_screen(game: &Game, report: &ReportWindowParts) -> Screen {
    match popup_owner(game, ROUTINE) {
        PopupOwner::MainWindow => game.main_window,
        PopupOwner::Backdrop => game.backdrop.as_ref().expect(BACKDROP_IS_OPEN).screen,
        PopupOwner::ReportWindow => report.child.window.screen,
    }
}

/// The window object popups open over, to be changed by `routine`.
pub(crate) fn popup_owner_screen_mut<'windows>(
    game: &'windows mut Game,
    report: &'windows mut ReportWindowParts,
    routine: &str,
) -> &'windows mut Screen {
    match popup_owner(game, routine) {
        PopupOwner::MainWindow => &mut game.main_window,
        PopupOwner::Backdrop => &mut game.backdrop.as_mut().expect(BACKDROP_IS_OPEN).screen,
        PopupOwner::ReportWindow => &mut report.child.window.screen,
    }
}

const BACKDROP_IS_OPEN: &str = "popups open over the backdrop only while it is open";
