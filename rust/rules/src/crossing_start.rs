//! A ship and everything aboard it setting out across the high seas.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::ship_boarding::stack_ship;
use crate::stack_order::relocate_stacked_units;
use crate::stack_placing::Square;
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_facts::is_ship;
use crate::voyage::get_voyage_delay;
use crate::window_classes::ReportWindowParts;

const SET_COURSE_FOR_NEW_WORLD: &str = "set_course_for_new_world";
/// The place off the map where a power's ships cross the high seas: this from the power's
/// number, in both column and row.
const HIGH_SEAS_OFFSET: i16 = 0x18;

/// The original's `set_course_for_new_world`: takes aboard the ship what should sail with
/// it, gives the ship and every unit aboard the turns the crossing takes, counts each unit
/// aboard that is not a ship out of its power's land units in Europe, and moves the whole
/// stack onto its power's place on the high seas.
pub fn set_course_for_new_world(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    ship: i16,
    fonts: PopupFonts,
) {
    stack_ship(game, host, controls, report, ship, fonts);
    let column = i16::from(game.units.records[ship as usize].destination_x());
    let turns = get_voyage_delay(game, host, ship, column);
    let mut unit = top_unit(&game.units, ship);
    while unit >= 0 {
        let record = game.units.records[unit as usize];
        if !is_ship(record.kind()) {
            leave_the_land_units_in_europe(game, record.owner_nation());
        }
        game.units.records[unit as usize].set_counter(turns as u8);
        unit = next_unit(&game.units, unit);
    }
    let high_seas = i16::from(game.units.records[ship as usize].owner_nation()) - HIGH_SEAS_OFFSET;
    let square = Square {
        x: high_seas,
        y: high_seas,
    };
    relocate_stacked_units(game, host, controls, report, ship, square, fonts);
}

fn leave_the_land_units_in_europe(game: &mut Game, nation: u8) {
    let counts = &mut game.standings.europe_land_unit_counts;
    let count = counts.get_mut(usize::from(nation)).unwrap_or_else(|| {
        panic!("{SET_COURSE_FOR_NEW_WORLD} counts out a unit of nation {nation}, past the table")
    });
    *count = count.wrapping_sub(1);
}
