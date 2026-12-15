//! The order to go to a port.

use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::port::NO_COLONY;
use crate::port_asking::ask_port;
use crate::text_dialogs::show_text_dialog_1008_cdf3;
use crate::unit::Orders;
use crate::voyage::set_course_for_europe;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "orders_port";

const EUROPE_PORT: i16 = NO_COLONY;
const NO_PORT_CHOSEN: i16 = -1;
const IS_HERE_MARKED: i16 = 1;
const NO_EXTRA_ITEM: i16 = 0;
const NOT_LEAVING_TEXT: &[u8] = b"EUROPENOTLEAVE";

/// The original's `orders_port`: asks which port the selected unit is to go to. Europe
/// sets it sailing there, unless independence has been declared; a colony becomes its
/// destination.
pub fn orders_port(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let unit_index = game.header.selected_unit();
    let port = ask_port(
        game,
        host,
        controls,
        report,
        unit_index,
        NO_PORT_CHOSEN,
        IS_HERE_MARKED,
        NO_EXTRA_ITEM,
        fonts,
    );
    if port == EUROPE_PORT {
        if game.header.is_independence_declared() {
            show_text_dialog_1008_cdf3(game, host, controls, report, NOT_LEAVING_TEXT, fonts);
        } else {
            set_course_for_europe(game, unit_index);
        }
        return;
    }
    if port < 0 {
        return;
    }
    set_colony(game, port);
    let Some(colony) = game.colonies.get(port as usize).copied() else {
        panic!("{ROUTINE} reads colony {port}, past the table of colonies");
    };
    let unit = &mut game.units.records[unit_index as usize];
    unit.set_orders(Orders::GO_TO);
    unit.set_destination(colony.x(), colony.y());
}
