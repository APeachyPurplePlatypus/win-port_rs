//! A European power's gold.

use crate::nation::{Nation, NationTable, GOLD_OFFSET};
use crate::record::{field_position, table_i16};

const LOW_HALF_BYTES: i32 = 2;
const LOW_HALF_BITS: u32 = 16;

/// The original's `check_gold`: how much gold a European power has.
pub fn check_gold(nations: &NationTable, nation: i16) -> i32 {
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    let low_half = table_i16(nations, position, "check_gold") as u16;
    let high_half = table_i16(nations, position + LOW_HALF_BYTES, "check_gold");
    (i32::from(high_half) << LOW_HALF_BITS) | i32::from(low_half)
}
