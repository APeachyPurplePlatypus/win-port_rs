//! Putting the windows of the main screen back where a game starts them.

use crate::control_chain::Controls;
use crate::drawing::{port_height_1048_d7c5, port_width_1048_d4f6};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::pedia_window::{pedia_win_done, PediaWindowParts};
use crate::screen_area::{rect_height_1048_d6ba, rect_width_1048_d69b, Rect};
use crate::window_classes::{report_win_done, ReportWindowParts};
use crate::window_making::GameWindowParts;
use crate::window_object::{win_client_height_1048_e5aa, win_client_width_1048_e585};
use crate::window_system::{mshide_window_of_1048_d4d5, show_window_1048_dd42, win_move_to_rect};

/// A desktop as wide as this, or as tall as the next, is small: the small map is shortened
/// there to keep the panel inside the main window.
const SMALL_DESKTOP_WIDTH: i16 = 640;
const SMALL_DESKTOP_HEIGHT: i16 = 480;

/// The windows of the main screen that are laid out anew.
pub struct MainScreenWindows<'a> {
    pub map: &'a GameWindowParts,
    pub small_map: &'a GameWindowParts,
    /// The panel that tells about the selected unit or square.
    pub panel: &'a GameWindowParts,
    pub report: &'a mut ReportWindowParts,
    pub pedia: PediaWindowParts<'a>,
}

/// Where the main screen's windows go inside the main window.
struct MainScreenPlaces {
    map: Rect,
    small_map: Rect,
    panel: Rect,
}

/// The original's `MainWin_DefaultDesktop`: closes the report and the encyclopedia, and
/// puts the map in the main window's left part and the small map above the panel in a
/// column on its right, as wide as the panel.
pub fn main_win_default_desktop(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    windows: MainScreenWindows,
) {
    report_win_done(game, host, controls, windows.report);
    pedia_win_done(game, host, windows.pedia);
    for window in [windows.panel, windows.small_map, windows.map] {
        mshide_window_of_1048_d4d5(host, &window.screen);
    }
    let places = main_screen_places(game, host, windows.panel);
    win_move_to_rect(host, &windows.map.screen, Some(&places.map));
    win_move_to_rect(host, &windows.small_map.screen, Some(&places.small_map));
    win_move_to_rect(host, &windows.panel.screen, Some(&places.panel));
    for window in [windows.panel, windows.small_map, windows.map] {
        show_window_1048_dd42(host, controls, &window.screen, &window.dialog);
    }
}

/// Where the windows go: the column on the right is as wide as the panel and holds the
/// small map, as tall as it is wide, above the panel. Where the two are taller than the
/// main window and the desktop is small, the small map is shortened by the difference.
fn main_screen_places(
    game: &Game,
    system: &mut impl WindowSystem,
    panel: &GameWindowParts,
) -> MainScreenPlaces {
    let main_window = game.main_window;
    let main_width = win_client_width_1048_e585(system, &main_window);
    let main_height = win_client_height_1048_e5aa(system, &main_window);
    let column_width = port_width_1048_d4f6(&panel.port);
    let panel_height = port_height_1048_d7c5(&panel.port);
    let column_left = main_width.wrapping_sub(column_width);
    let map = Rect {
        left: 0,
        top: 0,
        right: column_left,
        bottom: main_height,
    };
    let desktop = system.desktop_size();
    let is_desktop_small = rect_width_1048_d69b(&desktop) <= SMALL_DESKTOP_WIDTH
        || rect_height_1048_d6ba(&desktop) <= SMALL_DESKTOP_HEIGHT;
    let column_height = column_width.wrapping_add(panel_height);
    let small_map_height = if column_height > main_height && is_desktop_small {
        let overflow = column_height.wrapping_sub(main_height);
        column_width.wrapping_sub(overflow)
    } else {
        column_width
    };
    MainScreenPlaces {
        map,
        small_map: Rect {
            left: column_left,
            top: 0,
            right: main_width,
            bottom: small_map_height,
        },
        panel: Rect {
            left: column_left,
            top: small_map_height,
            right: main_width,
            bottom: small_map_height.wrapping_add(panel_height),
        },
    }
}
