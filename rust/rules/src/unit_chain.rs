//! Walking the chain of units that stand on one square.
//!
//! Units on a square are linked both ways. An index below zero means "no unit", and every
//! routine here hands such an index back unchanged, as the original does.

use crate::unit_table::UnitTable;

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
