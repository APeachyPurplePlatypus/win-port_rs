//! How far from its settlements a tribe's land reaches.

use crate::record::{field_position, table_byte};
use crate::tribe::{Tribe, TribeTable, LEVEL_OFFSET};

const LOWEST_LEVEL: u8 = 0;
const SECOND_LEVEL: u8 = 1;
const THIRD_LEVEL: u8 = 2;

/// The original's `tribe_radius`: how many squares around a settlement belong to a tribe,
/// by the tribe's level. The fourth level and any number past it give the widest.
pub fn tribe_radius(tribes: &TribeTable, tribe: i16) -> i16 {
    let level_position = field_position::<Tribe>(tribe, LEVEL_OFFSET);
    match table_byte(tribes, level_position, "tribe_radius") {
        LOWEST_LEVEL | SECOND_LEVEL => 1,
        THIRD_LEVEL => 2,
        _ => 3,
    }
}
