//! What a unit carries.

use crate::record::{field_position, table_byte};
use crate::unit::{Unit, CARGO_OFFSET, HOLD_OFFSET};
use crate::unit_table::UnitTable;

/// Returned by [`get_cargo`] for a slot the unit is not using.
pub const EMPTY_SLOT: i16 = -1;

const GOODS_BITS: u8 = 4;
const GOODS_MASK: u8 = 0x0f;

/// The original's `get_cargo`: the goods in one of a unit's cargo slots. Two slots share a
/// byte, the even slot in its low half.
pub fn get_cargo(units: &UnitTable, unit_index: i16, slot: i16) -> i16 {
    let unit = &units.records[unit_index as usize];
    if i16::from(unit.cargo_count()) <= slot {
        return EMPTY_SLOT;
    }
    let position = field_position::<Unit>(unit_index, CARGO_OFFSET) + i32::from(slot >> 1);
    let shared_byte = table_byte(&units.records, position, "get_cargo");
    let is_upper_half = slot & 1 != 0;
    let goods = if is_upper_half {
        shared_byte >> GOODS_BITS
    } else {
        shared_byte & GOODS_MASK
    };
    i16::from(goods)
}

/// The original's `get_cargo_amount`: how much one of a unit's cargo slots holds.
pub fn get_cargo_amount(units: &UnitTable, unit_index: i16, slot: i16) -> i16 {
    let position = field_position::<Unit>(unit_index, HOLD_OFFSET) + i32::from(slot);
    i16::from(table_byte(&units.records, position, "get_cargo_amount"))
}
