//! Picks a unit by its number among the ships or the land units of a stack: the stack on the
//! current colony's square, or the current power's stack in Europe.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::unit_chain::next_unit;
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};
use crate::window_classes::ReportWindowParts;

const NO_UNIT: i16 = -1;
/// A power's units in Europe stand on a square off the map, both of whose coordinates are
/// the power's number less this.
pub(crate) const EUROPE_SQUARE_OFFSET: i16 = 0x14;

/// The original's `nth_cargo_vessel`: the unit that can carry cargo which is number
/// `vessel_number`, counted from zero and from the top, on the current colony's square; -1
/// when there are fewer.
pub fn nth_cargo_vessel(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    vessel_number: i16,
    fonts: PopupFonts,
) -> i16 {
    let colony = &game.colonies[game.current.colony_record];
    let square = (i16::from(colony.x()), i16::from(colony.y()));
    let stack = StackSearch {
        square,
        number: vessel_number,
        is_counted: can_carry_cargo,
    };
    nth_unit_in_stack(game, host, controls, report, stack, fonts)
}

/// The original's `nth_europe_vessel`: the unit that can carry cargo which is number
/// `vessel_number`, counted from zero and from the top, among the current power's units in
/// Europe; -1 when there are fewer.
pub fn nth_europe_vessel(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    vessel_number: i16,
    fonts: PopupFonts,
) -> i16 {
    let stack = StackSearch {
        square: europe_square(game),
        number: vessel_number,
        is_counted: can_carry_cargo,
    };
    nth_unit_in_stack(game, host, controls, report, stack, fonts)
}

/// The original's `nth_land_unit`: the unit other than a ship which is number `unit_number`,
/// counted from zero and from the top, among the current power's units in Europe; -1 when
/// there are fewer.
pub fn nth_land_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_number: i16,
    fonts: PopupFonts,
) -> i16 {
    let stack = StackSearch {
        square: europe_square(game),
        number: unit_number,
        is_counted: is_land_unit,
    };
    nth_unit_in_stack(game, host, controls, report, stack, fonts)
}

/// Which unit of which stack is looked for.
struct StackSearch {
    square: (i16, i16),
    number: i16,
    is_counted: fn(&Game, i16) -> bool,
}

/// The whole stack is walked, even past the unit found, as the original walks it.
fn nth_unit_in_stack(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    stack: StackSearch,
    fonts: PopupFonts,
) -> i16 {
    let (x, y) = stack.square;
    let mut found = NO_UNIT;
    let mut last_counted: i16 = -1;
    let mut unit_index = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit_index >= 0 {
        if (stack.is_counted)(game, unit_index) {
            last_counted = last_counted.wrapping_add(1);
            if last_counted == stack.number {
                found = unit_index;
            }
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    found
}

pub(crate) fn europe_square(game: &Game) -> (i16, i16) {
    let place = game.current.nation.wrapping_sub(EUROPE_SQUARE_OFFSET);
    (place, place)
}

pub(crate) fn can_carry_cargo(game: &Game, unit_index: i16) -> bool {
    let kind = game.units.records[unit_index as usize].kind();
    unit_type_byte(
        &game.unit_types,
        kind,
        HOLDS_OFFSET,
        "a search of a stack for units that carry cargo",
    ) != 0
}

pub(crate) fn is_land_unit(game: &Game, unit_index: i16) -> bool {
    !is_ship(game.units.records[unit_index as usize].kind())
}
