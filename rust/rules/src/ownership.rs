//! Which nation a unit belongs to.

use crate::unit_table::UnitTable;

/// The original's `set_owner`: gives the unit to `nation` and leaves its other flag bits alone.
pub fn set_owner(units: &mut UnitTable, unit_index: usize, nation: i16) {
    units.records[unit_index].set_owner_nation(nation as u8);
}
