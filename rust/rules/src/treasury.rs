//! A European power's gold.

use crate::arithmetic::{max_long_1018_b375, min_long_1018_b3a3};
use crate::nation::{Nation, NationTable, GOLD_OFFSET};
use crate::record::{field_position, table_i16, write_table_i32};
use crate::text::say_bucks;

const LOW_HALF_BYTES: i32 = 2;
const LOW_HALF_BITS: u32 = 16;

/// The original's `check_gold`: how much gold a European power has.
pub fn check_gold(nations: &NationTable, nation: i16) -> i32 {
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    let low_half = table_i16(nations, position, "check_gold") as u16;
    let high_half = table_i16(nations, position + LOW_HALF_BYTES, "check_gold");
    (i32::from(high_half) << LOW_HALF_BITS) | i32::from(low_half)
}

const LEAST_GOLD: i32 = 0;
const MOST_GOLD: i32 = 999_999;

/// The original's `add_gold`: adds an amount, which may be negative, to a European power's
/// gold, which then stays between nothing and the most a power can hold.
pub fn add_gold(nations: &mut NationTable, nation: i16, amount: i32) {
    let wanted_gold = check_gold(nations, nation).wrapping_add(amount);
    let gold = min_long_1018_b3a3(max_long_1018_b375(wanted_gold, LEAST_GOLD), MOST_GOLD);
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    write_table_i32(nations, position, gold, "add_gold");
}

/// The original's `subtract_gold`: takes an amount from a European power's gold, within the
/// limits [`add_gold`] keeps.
pub fn subtract_gold(nations: &mut NationTable, nation: i16, amount: i32) {
    add_gold(nations, nation, 0i32.wrapping_sub(amount));
}

/// The original's `say_my_bucks`: adds a European power's gold to a line of text, with the
/// sign for gold.
pub fn say_my_bucks(nations: &NationTable, nation: i16, line: &mut [u8]) {
    say_bucks(line, check_gold(nations, nation));
}
