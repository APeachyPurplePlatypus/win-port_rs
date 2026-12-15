//! The route editor setting the colony of a stop of the current trade route.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::placeholders::route_draw;
use crate::popup_text::PopupFonts;
use crate::port_asking::ask_port;
use crate::record::{table_byte, table_byte_mut, table_i16, write_table_i16};
use crate::route::{kill_dest, new_dest, set_route, stop_count_position, STOPS_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "route_name";
/// What `ask_port` gives for the item that takes the stop away.
const DELETE_STOP_ANSWER: i16 = 0x3e8;
const HERE_NOT_MARKED: i16 = 0;
const DELETING_OFFERED: i16 = 1;
const DELETING_NOT_OFFERED: i16 = 0;

/// The original's `route_name`: asks which colony the current stop of the current route
/// goes to. On the place after the last stop, a colony picked is added as a new stop. On a
/// stop, a colony picked replaces its own, and where the route has another stop the stop
/// may be taken away.
pub fn route_name(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let stop_count = i16::from(table_byte(&game.routes, stop_count_position(game), ROUTINE));
    if stop_count <= game.current.route_stop {
        add_a_stop(game, host, controls, report, stop_count, fonts);
    } else {
        change_the_stop(game, host, controls, report, stop_count, fonts);
    }
    route_draw();
}

fn add_a_stop(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    stop_count: i16,
    fonts: PopupFonts,
) {
    set_route(game, stop_count);
    let first_stop_position = i32::from(game.current.route_record_position) + STOPS_OFFSET as i32;
    let first_colony = table_i16(&game.routes, first_stop_position, ROUTINE);
    let unit = game.route_unit;
    let colony = ask_port(
        game,
        host,
        controls,
        report,
        unit,
        first_colony,
        HERE_NOT_MARKED,
        DELETING_OFFERED,
        fonts,
    );
    if colony < 0 || colony == DELETE_STOP_ANSWER {
        return;
    }
    let count_position = stop_count_position(game);
    let count = table_byte_mut(&mut game.routes, count_position, ROUTINE);
    *count = count.wrapping_add(1);
    new_dest(game, colony);
}

fn change_the_stop(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    stop_count: i16,
    fonts: PopupFonts,
) {
    let stop = game.current.route_stop;
    set_route(game, stop);
    let stop_position = i32::from(game.current.route_stop_position);
    let stop_colony = table_i16(&game.routes, stop_position, ROUTINE);
    let deleting = if stop_count > 1 {
        DELETING_OFFERED
    } else {
        DELETING_NOT_OFFERED
    };
    let unit = game.route_unit;
    let colony = ask_port(
        game,
        host,
        controls,
        report,
        unit,
        stop_colony,
        HERE_NOT_MARKED,
        deleting,
        fonts,
    );
    if colony < 0 {
        return;
    }
    if colony == DELETE_STOP_ANSWER {
        kill_dest(game, stop);
    } else {
        write_table_i16(&mut game.routes, stop_position, colony, ROUTINE);
    }
}
