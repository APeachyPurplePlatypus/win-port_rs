//! The orders menu of the main window, and the menu a right click on it opens.

use crate::game::Game;
use crate::host::WindowSystem;
use crate::window_object::{track_popup_submenu, Menu};
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::{msenable_item_1048_e2dd, msmodify_menu_1048_e300};

pub const ORDER_COUNT: usize = 17;

/// The number the menu keeps its first order under; each next order's is one more.
const FIRST_ORDER_ITEM: u32 = 400;
const BUILD_COLONY_ITEM: i32 = 405;
const PLOW_FIELDS_ITEM: i32 = 406;
const GO_TO_PORT_ITEM: i32 = 411;

/// The original's `MainWin_MenuReleaseOrders`: lets every order on the orders menu be
/// given, and gives the three orders whose words change with the unit their first words
/// back.
pub fn main_win_menu_release_orders(game: &mut Game, system: &mut impl WindowSystem, menu: &Menu) {
    for order in 0..ORDER_COUNT as u32 {
        msenable_item_1048_e2dd(system, menu, FIRST_ORDER_ITEM + order, 1);
    }
    game.order_flags = [1; ORDER_COUNT];
    msmodify_menu_1048_e300(system, menu, BUILD_COLONY_ITEM, b"Build Colony\tB");
    msmodify_menu_1048_e300(system, menu, PLOW_FIELDS_ITEM, b"Plow Fields\tP");
    msmodify_menu_1048_e300(system, menu, GO_TO_PORT_ITEM, b"&Go to Port\tG");
}

/// The original's `MainWin_RightMouseClick`: a right click on the main window opens the
/// first menu that opens from its menu, where the click was. The original finds the
/// window as the one whose event is being handled.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn main_win_right_mouse_click(
    game: &Game,
    system: &mut impl WindowSystem,
    screen: &Screen,
    menu: &Menu,
    x: i16,
    y: i16,
) {
    assert!(
        game.event_window != WindowRef::NONE,
        "MainWin_RightMouseClick reads the window whose event is handled, and there is none"
    );
    track_popup_submenu(system, screen, menu, x, y);
}
