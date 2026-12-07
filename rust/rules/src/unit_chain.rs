//! Walking the chain of units that stand on one square.
//!
//! Units on a square are linked both ways. An index below zero means "no unit", and every
//! routine here hands such an index back unchanged, as the original does.

use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::{feature_set, UNIT_FEATURE};
use crate::unit_facts::{is_colonist, is_ship};
use crate::unit_table::UnitTable;
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};

const NO_UNIT: i16 = -1;

/// The original's `next_unit`: the unit below this one on its square.
pub fn next_unit(units: &UnitTable, unit_index: i16) -> i16 {
    if unit_index < 0 {
        return unit_index;
    }
    units.records[unit_index as usize].unit_below()
}

/// The original's `top_unit`: the unit at the top of this unit's square.
pub fn top_unit(units: &UnitTable, unit_index: i16) -> i16 {
    let mut current_index = unit_index;
    while current_index >= 0 && units.records[current_index as usize].unit_above() >= 0 {
        current_index = units.records[current_index as usize].unit_above();
    }
    current_index
}

/// The original's `bottom_unit`: the unit at the bottom of this unit's square.
pub fn bottom_unit(units: &UnitTable, unit_index: i16) -> i16 {
    let mut current_index = unit_index;
    while current_index >= 0 && units.records[current_index as usize].unit_below() >= 0 {
        current_index = units.records[current_index as usize].unit_below();
    }
    current_index
}

/// The original's `nth_unit_with_job`: the colonist that is number `colonist_number`, counted
/// from zero and from the top, among the units on the current colony's square; -1 when the
/// square has fewer colonists.
pub fn nth_unit_with_job(game: &Game, colonist_number: i16) -> i16 {
    let mut colonists_passed: i16 = 0;
    let mut unit_index = game.colony_square_first_unit;
    while unit_index >= 0 {
        if is_colonist(game, unit_index) {
            if colonists_passed == colonist_number {
                return unit_index;
            }
            colonists_passed = colonists_passed.wrapping_add(1);
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    NO_UNIT
}

/// The original's `guy_number_of_unit`: the number a colonist standing on the current
/// colony's square has among the colony's people: those working inside come first, then
/// the colonists on the square from the top. -1 for a unit that is not such a colonist.
pub fn guy_number_of_unit(game: &Game, sought_unit: i16) -> i16 {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let mut colonists_passed: i16 = 0;
    let mut guy_number = NO_UNIT;
    let mut unit_index = game.colony_square_first_unit;
    // A negative number found for the unit does not end the walk, as in the original.
    while unit_index >= 0 && guy_number < 0 {
        if is_colonist(game, unit_index) {
            if unit_index == sought_unit {
                guy_number = population.wrapping_add(colonists_passed);
            }
            colonists_passed = colonists_passed.wrapping_add(1);
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    guy_number
}

/// The original's `any_ship_in_stack`: whether any unit on a unit's square is a ship.
pub fn any_ship_in_stack(units: &UnitTable, unit_index: i16) -> bool {
    let mut current_unit = top_unit(units, unit_index);
    while current_unit >= 0 {
        if is_ship(units.records[current_unit as usize].kind()) {
            return true;
        }
        current_unit = next_unit(units, current_unit);
    }
    false
}

/// The original's `nth_noncarrier_in_chain`: the unit that is number `number`, counted from
/// zero and from the top, among the units on a unit's square whose kind has no cargo slots;
/// -1 when the square has fewer.
pub fn nth_noncarrier_in_chain(game: &Game, unit_index: i16, number: i16) -> i16 {
    let mut noncarriers_passed: i16 = 0;
    let mut current_unit = top_unit(&game.units, unit_index);
    while current_unit >= 0 {
        let kind = game.units.records[current_unit as usize].kind();
        let slots_of_kind = unit_type_byte(
            &game.unit_types,
            kind,
            HOLDS_OFFSET,
            "nth_noncarrier_in_chain",
        );
        if slots_of_kind == 0 {
            if noncarriers_passed == number {
                return current_unit;
            }
            noncarriers_passed = noncarriers_passed.wrapping_add(1);
        }
        current_unit = next_unit(&game.units, current_unit);
    }
    NO_UNIT
}

/// The original's `pick_up_unit`: takes a unit off its square. The units above and below it
/// are joined to each other; a unit that stood alone clears its square's mark for a unit.
/// The unit keeps its own notes of the units that were above and below it.
pub fn pick_up_unit(game: &mut Game, unit_index: i16) {
    let unit = game.units.records[unit_index as usize];
    let unit_above = unit.unit_above();
    let unit_below = unit.unit_below();
    if unit_above >= 0 {
        game.units.records[unit_above as usize].set_unit_below(unit_below);
    }
    if unit_below >= 0 {
        game.units.records[unit_below as usize].set_unit_above(unit_above);
    }

    let stood_alone = unit_above < 0 && unit_below < 0;
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    if stood_alone && on_map(game.map_size, x, y) {
        feature_set(game, x, y, i16::from(UNIT_FEATURE), false);
    }
    game.units.records[unit_index as usize].set_off_map();
}

/// The original's `move_to_bottom`: puts a unit under every other unit on its square. A unit
/// that is already at the bottom is left alone.
pub fn move_to_bottom(game: &mut Game, unit_index: i16) {
    let unit = game.units.records[unit_index as usize];
    if unit.unit_below() < 0 {
        return;
    }
    let top = top_unit(&game.units, unit_index);
    let unit_staying_on_square = if top == unit_index {
        next_unit(&game.units, unit_index)
    } else {
        top
    };
    pick_up_unit(game, unit_index);

    let bottom = bottom_unit(&game.units, unit_staying_on_square);
    game.units.records[bottom as usize].set_unit_below(unit_index);
    let moved_unit = &mut game.units.records[unit_index as usize];
    moved_unit.set_unit_above(bottom);
    moved_unit.set_unit_below(NO_UNIT);
    moved_unit.set_position(unit.x(), unit.y());
}

/// A unit and the units below it on its square, from the unit down.
fn units_from_down(units: &UnitTable, unit_index: i16) -> impl Iterator<Item = i16> + '_ {
    std::iter::successors(Some(unit_index), |unit| Some(next_unit(units, *unit)))
        .take_while(|unit| *unit >= 0)
}

/// The units on a unit's square, from the top down.
fn units_on_square_of(units: &UnitTable, unit_index: i16) -> impl Iterator<Item = i16> + '_ {
    units_from_down(units, top_unit(units, unit_index))
}

/// The original's `unit_chain_count`: how many units stand on a unit's square.
pub fn unit_chain_count(units: &UnitTable, unit_index: i16) -> i16 {
    units_on_square_of(units, unit_index).count() as i16
}

/// The original's `count_units_of_type`: how many units of a kind stand on a unit's square.
pub fn count_units_of_type(units: &UnitTable, unit_index: i16, kind: u8) -> i16 {
    let units_of_kind = units_on_square_of(units, unit_index)
        .filter(|unit| units.records[*unit as usize].kind().0 == kind);
    units_of_kind.count() as i16
}

/// The original's `nth_in_chain`: the unit that is number `number`, counted from zero and
/// from the top, on a unit's square; -1 when the square has fewer units.
pub fn nth_in_chain(units: &UnitTable, unit_index: i16, number: i16) -> i16 {
    units_on_square_of(units, unit_index)
        .zip(0i16..)
        .find(|(_unit, number_from_top)| *number_from_top == number)
        .map_or(NO_UNIT, |(unit, _number_from_top)| unit)
}

/// The original's `unit_swap_links`: has two units change places among the units of their
/// squares, as far as their own links say: the upper of two neighbours goes below the
/// lower, and any other two exchange their links. The links of the units around them are
/// left as they were.
pub fn unit_swap_links(units: &mut UnitTable, unit_index: i16, other_index: i16) {
    assert!(
        unit_index >= 0 && other_index >= 0,
        "unit_swap_links: unit {unit_index} or {other_index} is before the table of units"
    );
    let is_unit_at_or_below_other =
        units_from_down(units, other_index).any(|unit| unit == unit_index);
    let (first, second) = if is_unit_at_or_below_other {
        (other_index, unit_index)
    } else {
        (unit_index, other_index)
    };
    let first_unit = units.records[first as usize];
    let second_unit = units.records[second as usize];
    let is_second_right_below_first = first_unit.unit_below() == second;
    let (first_above, first_below, second_above, second_below) = if is_second_right_below_first {
        (
            second,
            second_unit.unit_below(),
            first_unit.unit_above(),
            first,
        )
    } else {
        (
            second_unit.unit_above(),
            second_unit.unit_below(),
            first_unit.unit_above(),
            first_unit.unit_below(),
        )
    };
    units.records[first as usize].set_unit_above(first_above);
    units.records[first as usize].set_unit_below(first_below);
    units.records[second as usize].set_unit_above(second_above);
    units.records[second as usize].set_unit_below(second_below);
}

/// The original's `place_in_stack`: how many units stand above a unit on its square; -1
/// for "no unit".
pub fn place_in_stack(units: &UnitTable, unit_index: i16) -> i16 {
    let mut units_passed: i16 = -1;
    let mut current_index = unit_index;
    while current_index >= 0 {
        current_index = units.records[current_index as usize].unit_above();
        units_passed = units_passed.wrapping_add(1);
    }
    units_passed
}
