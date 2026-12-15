//! The orders menu of the main window, and the menu a right click on it opens.

use crate::colonist::CONVERT;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{is_colony, terrain_at, ARCTIC, FIRST_FOREST, SEA_LANE};
use crate::map_searches::find_colony;
use crate::map_unit_picture::selected_unit;
use crate::popup_text::PopupFonts;
use crate::terrain::{HILLS, MOUNTAINS};
use crate::unit_facts::{check_for_colonist, is_ship, job_of_unit};
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};
use crate::window_classes::ReportWindowParts;
use crate::window_object::{track_popup_submenu, Menu};
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::{msenable_item_1048_e2dd, msmodify_menu_1048_e300};

pub const ORDER_COUNT: usize = 17;

/// The number the menu keeps its first order under; each next order's is one more.
const FIRST_ORDER_ITEM: u32 = 400;
const BUILD_COLONY_ITEM: i32 = 405;
const PLOW_FIELDS_ITEM: i32 = 406;
const GO_TO_PORT_ITEM: i32 = 411;

/// The orders by their place on the menu, as far as the menu's checks tell them apart.
const BUILD_COLONY: usize = 5;
const PLOW_FIELDS: usize = 6;
const BUILD_ROAD: usize = 7;
/// Two orders that need holds and a colony on the square.
const FIRST_COLONY_CARGO_ORDER: usize = 8;
const SECOND_COLONY_CARGO_ORDER: usize = 9;
/// An order whose flag is always taken away, though the menu still offers it.
const ORDER_NEVER_FLAGGED: usize = 10;
/// An order that needs holds.
const HOLDS_ORDER: usize = 12;
/// An order that needs a ship on a sea lane.
const SEA_LANE_ORDER: usize = 13;
/// An order that needs cargo aboard.
const CARGO_ORDER: usize = 15;

const ROUTINE: &str = "MainWin_CheckMenuItems";
const GIVING_ORDERS: i16 = 0;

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

/// The original's `MainWin_CheckMenuItems`: while units are given orders, brings the
/// orders menu up to date for the selected unit, taking away the orders it cannot be given
/// and naming the others for where it stands.
pub fn main_win_check_menu_items(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    menu: &Menu,
    fonts: PopupFonts,
) {
    if game.header.view_mode() != GIVING_ORDERS {
        return;
    }
    let unit_index = game.header.selected_unit();
    main_win_menu_release_orders(game, host, menu);
    let unit = selected_unit(game, ROUTINE);
    let (column, row) = (i16::from(unit.x()), i16::from(unit.y()));
    let terrain = i16::from(terrain_at(game, column, row) as u8);
    let (mut is_colonist, mut is_pioneer) = (false, false);
    if job_of_unit(game, unit_index) >= 0 {
        check_for_colonist(game, unit_index, &mut is_colonist, &mut is_pioneer);
    }
    game.order_flags[ORDER_NEVER_FLAGGED] = 0;

    if !is_colonist {
        take_order_away(game, host, menu, BUILD_COLONY);
    } else if find_colony(game, host, controls, report, column, row, fonts) >= 0 {
        msmodify_menu_1048_e300(host, menu, BUILD_COLONY_ITEM, b"Join Colony\tB");
    } else if i16::from(unit.specialty().0) == CONVERT {
        take_order_away(game, host, menu, BUILD_COLONY);
    }

    if !is_pioneer {
        take_order_away(game, host, menu, PLOW_FIELDS);
        take_order_away(game, host, menu, BUILD_ROAD);
    }
    if (i16::from(FIRST_FOREST)..i16::from(ARCTIC)).contains(&terrain) {
        msmodify_menu_1048_e300(host, menu, PLOW_FIELDS_ITEM, b"Clear Forest\tP");
    }
    if terrain == MOUNTAINS || terrain == HILLS {
        take_order_away(game, host, menu, PLOW_FIELDS);
    }

    if is_ship(unit.kind()) {
        if terrain != i16::from(SEA_LANE) {
            take_order_away(game, host, menu, SEA_LANE_ORDER);
        }
    } else {
        take_order_away(game, host, menu, SEA_LANE_ORDER);
        msmodify_menu_1048_e300(host, menu, GO_TO_PORT_ITEM, b"Go To Place\tG");
    }

    let holds = unit_type_byte(&game.unit_types, unit.kind(), HOLDS_OFFSET, ROUTINE);
    if holds > 0 {
        if is_colony(game, column, row) < 0 {
            take_order_away(game, host, menu, FIRST_COLONY_CARGO_ORDER);
            take_order_away(game, host, menu, SECOND_COLONY_CARGO_ORDER);
        }
        if unit.cargo_count() == 0 {
            take_order_away(game, host, menu, CARGO_ORDER);
        }
    } else {
        for order in [
            FIRST_COLONY_CARGO_ORDER,
            SECOND_COLONY_CARGO_ORDER,
            HOLDS_ORDER,
            CARGO_ORDER,
        ] {
            take_order_away(game, host, menu, order);
        }
    }
}

/// Greys an order out on the menu and takes away its flag.
fn take_order_away(game: &mut Game, system: &mut impl WindowSystem, menu: &Menu, order: usize) {
    msenable_item_1048_e2dd(system, menu, FIRST_ORDER_ITEM + order as u32, 0);
    game.order_flags[order] = 0;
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
