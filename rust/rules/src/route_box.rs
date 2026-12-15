//! A click on the route editor's panel of stops.

use crate::arithmetic::min_int_1058_be68;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::route::set_route;
use crate::stop_orders::route_order;
use crate::stop_setting::route_name;
use crate::window_classes::ReportWindowParts;

/// Where the panel's first stop begins, how tall each stop is, and the last stop it shows.
const FIRST_STOP_TOP: i16 = 0x69;
const STOP_HEIGHT: i16 = 0x4b;
const LAST_STOP: i16 = 3;
/// Where the strips of a stop's orders begin: left of the first is the stop's colony.
const UNLOADING_STRIP_LEFT: i16 = 0xd7;
const LOADING_STRIP_LEFT: i16 = 0x19f;

/// The original's `route_box_parse`: makes the stop clicked current, by its row, then asks
/// for the stop's colony when the click is left of its strips of orders, and otherwise
/// changes the orders of the strip clicked. A click above the first stop makes a stop below
/// nought current, as the row is divided with its sign.
#[allow(clippy::too_many_arguments)]
pub fn route_box_parse(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) {
    let stop = min_int_1058_be68(y.wrapping_sub(FIRST_STOP_TOP) / STOP_HEIGHT, LAST_STOP);
    set_route(game, stop);
    if x < UNLOADING_STRIP_LEFT {
        route_name(game, host, controls, report, fonts);
        return;
    }
    let is_loading = x >= LOADING_STRIP_LEFT;
    route_order(game, host, controls, report, is_loading, x, fonts);
}
