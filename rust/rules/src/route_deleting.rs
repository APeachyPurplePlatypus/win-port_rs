//! Deleting a trade route the player picks.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::set_name_slot_1028_e412;
use crate::popup_text::PopupFonts;
use crate::record::table_text;
use crate::route::{close_gap_in_routes, get_unit_route, set_dest, set_unit_dest, set_unit_route};
use crate::route_picking::route_get;
use crate::text_dialogs::show_text_dialog_1028_e48e;
use crate::unit::Orders;
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "route_delete";

const PICKING_TITLE: &[u8] = b"TRADEDELETE";
const CONFIRMING_TEXT: &[u8] = b"SUREDELETE";
const EVERY_ROUTE: i16 = 0;
const FIRST_ROUTE: i16 = 0;
const ROUTE_NAME_SLOT: i16 = 0;
const CONFIRMED: i16 = 1;

const NO_ROUTE: i16 = 0;
const FIRST_STOP: i16 = 0;

/// The original's `route_delete`: asks which trade route to delete and, once the player
/// confirms, deletes it. Every carrier on it is taken off it, and those on later routes
/// follow their routes down a place.
pub fn route_delete(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let route = route_get(
        game,
        host,
        controls,
        report,
        EVERY_ROUTE,
        FIRST_ROUTE,
        PICKING_TITLE,
        fonts,
    );
    if route < 0 {
        return;
    }
    set_dest(game, route);
    let name = table_text(
        &game.routes,
        i32::from(game.current.route_record_position),
        ROUTINE,
    );
    set_name_slot_1028_e412(&mut game.message_arguments, ROUTE_NAME_SLOT, &name);
    let answer = show_text_dialog_1028_e48e(game, host, controls, report, CONFIRMING_TEXT, fonts);
    if answer != CONFIRMED {
        return;
    }
    renumber_the_carriers_routes(game, route);
    close_gap_in_routes(game, route, ROUTINE);
}

fn renumber_the_carriers_routes(game: &mut Game, deleted_route: i16) {
    for unit_index in 0..game.header.unit_count() {
        if !is_carrier(game, unit_index) {
            continue;
        }
        let route = get_unit_route(&game.units, unit_index);
        if route == deleted_route {
            set_unit_route(&mut game.units, unit_index, NO_ROUTE);
            set_unit_dest(&mut game.units, unit_index, FIRST_STOP);
            let unit = &mut game.units.records[unit_index as usize];
            if unit.orders() == Orders::TRADE_ROUTE {
                unit.set_orders(Orders::NONE);
            }
        } else if route > deleted_route {
            set_unit_route(&mut game.units, unit_index, route - 1);
        }
    }
}

fn is_carrier(game: &Game, unit_index: i16) -> bool {
    let kind = game.units.records[unit_index as usize].kind();
    unit_type_byte(&game.unit_types, kind, HOLDS_OFFSET, ROUTINE) != 0
}
