//! Walking the chain of units that stand on one square.
//!
//! Units on a square are linked both ways. An index below zero means "no unit", and every
//! routine here hands such an index back unchanged, as the original does.

use crate::game::Game;
use crate::unit_facts::{is_colonist, is_ship};
use crate::unit_table::UnitTable;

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
