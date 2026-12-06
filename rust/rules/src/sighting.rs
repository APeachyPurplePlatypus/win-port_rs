//! Which European powers have seen a unit.

use crate::arithmetic::shift_left_in_sixteen_bits;
use crate::record::{field_position, table_byte_mut};
use crate::unit::{Unit, OWNER_AND_FLAGS_OFFSET};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_table::UnitTable;

/// The flag that says the first European power has seen the unit; the next three powers'
/// flags follow it.
const SEEN_BY_FIRST_NATION: u16 = 0x10;

/// The original's `spot_unit`: marks a unit as seen by a European power. A negative unit is
/// no unit. The nation is not checked: one past the fourth sets no flag.
pub fn spot_unit(units: &mut UnitTable, unit_index: i16, nation: i16) {
    if unit_index < 0 {
        return;
    }
    let seen_by_nation = shift_left_in_sixteen_bits(SEEN_BY_FIRST_NATION, nation) as u8;
    let position = field_position::<Unit>(unit_index, OWNER_AND_FLAGS_OFFSET);
    *table_byte_mut(&mut units.records, position, "spot_unit") |= seen_by_nation;
}

/// The original's `spot_stack`: marks every unit on a unit's square as seen by a European
/// power.
pub fn spot_stack(units: &mut UnitTable, unit_index: i16, nation: i16) {
    let mut current_unit = top_unit(units, unit_index);
    while current_unit >= 0 {
        spot_unit(units, current_unit, nation);
        current_unit = next_unit(units, current_unit);
    }
}
