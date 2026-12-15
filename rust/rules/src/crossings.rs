//! Ships crossing between the map and Europe, a turn at a time.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::stack_placing::{relocate_unit, Square};
use crate::unit_chain::{move_to_bottom, next_unit};
use crate::window_classes::ReportWindowParts;

/// The original's `transit_class`: one turn of a crossing between two of the places off the
/// map where the units of the power on turn stand, each given as an offset from the power's
/// number. Each unit at `from` counts its turns at sea down by one, and each whose count has
/// run out arrives at `to`, at the bottom of the units there; one already at nought arrives
/// again.
pub fn transit_class(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    from: i16,
    to: i16,
    fonts: PopupFonts,
) {
    let place_from = game.header.turn_nation().wrapping_add(from);
    let mut unit_index =
        top_unit_in_square(game, host, controls, report, place_from, place_from, fonts);
    while unit_index >= 0 {
        let next = next_unit(&game.units, unit_index);
        let unit = &mut game.units.records[unit_index as usize];
        let turns_left = unit.counter().saturating_sub(1);
        unit.set_counter(turns_left);
        if turns_left == 0 {
            let place_to = game.header.turn_nation().wrapping_add(to);
            let arrival = Square {
                x: place_to,
                y: place_to,
            };
            relocate_unit(game, host, controls, report, unit_index, arrival, fonts);
            move_to_bottom(game, unit_index);
        }
        unit_index = next;
    }
}
