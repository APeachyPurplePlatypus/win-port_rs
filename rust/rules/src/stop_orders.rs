//! The route editor changing what a stop of the current trade route unloads and loads.

use crate::cargo_choosing::choose_cargo;
use crate::control_chain::Controls;
use crate::drawing::sprite_width_1058_c203;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::set_name_slot_1058_c2a5;
use crate::popup_text::PopupFonts;
use crate::record::table_byte;
use crate::route::{
    dest_name, get_num_orders, get_order, set_num_orders, set_order, stop_count_position,
    StopOrders,
};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "route_order";
/// Where the strips of a stop's orders begin on the route editor, and how the goods' icons
/// are spaced along them.
const UNLOADING_STRIP_START: i16 = 0xe1;
const LOADING_STRIP_START: i16 = 0x1a9;
const ICON_GAP: i16 = 6;
const FIRST_GOODS_ICON: usize = 23;
/// The orders to load follow the orders to unload, six places each.
const FIRST_LOADING_ORDER: i16 = 6;
const MOST_ORDERS: i16 = 6;
const STOP_NAME_SLOT: i16 = 0;
const UNLOADING_TITLE: &[u8] = b"CARGOUNLOAD";
const LOADING_TITLE: &[u8] = b"CARGOLOAD";

/// The original's `route_order`: a click at column `x` on one of the current stop's strips
/// of orders, the loading strip where `is_loading`. A click on an order's icon takes the
/// order away; a click past them, while the strip has room, asks for goods to add. A place
/// past the route's last stop is left alone.
pub fn route_order(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    is_loading: bool,
    x: i16,
    fonts: PopupFonts,
) {
    let stop_count = i16::from(table_byte(&game.routes, stop_count_position(game), ROUTINE));
    if stop_count <= game.current.route_stop {
        return;
    }
    let (orders, first_order, strip_start) = if is_loading {
        (
            StopOrders::HighHalf,
            FIRST_LOADING_ORDER,
            LOADING_STRIP_START,
        )
    } else {
        (StopOrders::LowHalf, 0, UNLOADING_STRIP_START)
    };
    let order_count = get_num_orders(game, orders);
    match order_clicked(game, first_order, order_count, strip_start, x) {
        Some(clicked) => remove_order(game, orders, first_order, order_count, clicked),
        None if order_count >= MOST_ORDERS => {}
        None => add_order(
            game,
            host,
            controls,
            report,
            orders,
            first_order,
            order_count,
            fonts,
        ),
    }
}

/// The order whose icon the click is left of the right edge of, the first such.
fn order_clicked(
    game: &Game,
    first_order: i16,
    order_count: i16,
    strip_start: i16,
    x: i16,
) -> Option<i16> {
    let mut right_edge = strip_start;
    (0..order_count).find(|&order| {
        let goods = get_order(game, first_order + order);
        let icon = &game.icon_sprites[FIRST_GOODS_ICON + goods as usize];
        let half_width_and_gap = sprite_width_1058_c203(icon) / 2 + ICON_GAP;
        right_edge = right_edge
            .wrapping_add(half_width_and_gap)
            .wrapping_add(half_width_and_gap);
        x < right_edge
    })
}

fn remove_order(
    game: &mut Game,
    orders: StopOrders,
    first_order: i16,
    order_count: i16,
    removed: i16,
) {
    for order in removed..order_count - 1 {
        let next_goods = get_order(game, first_order + order + 1);
        set_order(game, first_order + order, next_goods);
    }
    set_num_orders(game, orders, order_count - 1);
}

#[allow(clippy::too_many_arguments)]
fn add_order(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    orders: StopOrders,
    first_order: i16,
    order_count: i16,
    fonts: PopupFonts,
) {
    let stop_name = dest_name(game, game.current.route_stop).to_vec();
    set_name_slot_1058_c2a5(&mut game.message_arguments, STOP_NAME_SLOT, &stop_name);
    let title = match orders {
        StopOrders::HighHalf => LOADING_TITLE,
        StopOrders::LowHalf => UNLOADING_TITLE,
    };
    let goods = choose_cargo(game, host, controls, report, title, fonts);
    if goods < 0 {
        return;
    }
    set_order(game, first_order + order_count, goods);
    set_num_orders(game, orders, order_count + 1);
}
