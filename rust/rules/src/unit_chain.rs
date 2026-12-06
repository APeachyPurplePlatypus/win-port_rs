//! Walking the chain of units that stand on one square.
//!
//! Units on a square are linked both ways. An index below zero means "no unit", and every
//! routine here hands such an index back unchanged, as the original does.

use crate::game::Game;
use crate::unit_facts::is_colonist;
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
