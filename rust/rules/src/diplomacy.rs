//! Treaties between nations.

use crate::nation::{self, Nation, NationTable, EUROPEAN_NATION_COUNT};
use crate::record::{field_position, table_byte, table_byte_mut};
use crate::tribe::{self, Tribe, TribeTable};

/// The original's `get_treaty`: what `nation` holds its treaty with `other_nation` to be.
/// A European power's treaties are in its nation record, a tribe's in its tribe record.
pub fn get_treaty(
    nations: &NationTable,
    tribes: &TribeTable,
    nation: i16,
    other_nation: i16,
) -> i16 {
    let first_tribe_nation = i16::from(EUROPEAN_NATION_COUNT);
    let treaty = if nation >= first_tribe_nation {
        let tribe_index = nation - first_tribe_nation;
        let position = field_position::<Tribe>(tribe_index, tribe::TREATIES_OFFSET);
        table_byte(tribes, position + i32::from(other_nation), "get_treaty")
    } else {
        let position = field_position::<Nation>(nation, nation::TREATIES_OFFSET);
        table_byte(nations, position + i32::from(other_nation), "get_treaty")
    };
    i16::from(treaty)
}

/// The original's `set_treaty`: records what `nation` holds its treaty with `other_nation`
/// to be, in the place [`get_treaty`] reads, and returns the treaty unchanged. Only its low
/// byte is kept.
pub fn set_treaty(
    nations: &mut NationTable,
    tribes: &mut TribeTable,
    nation: i16,
    other_nation: i16,
    treaty: i16,
) -> i16 {
    let first_tribe_nation = i16::from(EUROPEAN_NATION_COUNT);
    let treaty_byte = if nation >= first_tribe_nation {
        let tribe_index = nation - first_tribe_nation;
        let position = field_position::<Tribe>(tribe_index, tribe::TREATIES_OFFSET);
        table_byte_mut(tribes, position + i32::from(other_nation), "set_treaty")
    } else {
        let position = field_position::<Nation>(nation, nation::TREATIES_OFFSET);
        table_byte_mut(nations, position + i32::from(other_nation), "set_treaty")
    };
    *treaty_byte = treaty as u8;
    treaty
}

/// The original's `treaty_on`: adds the given terms to the treaty each of two nations holds
/// with the other, and returns the first nation's treaty as it now is.
pub fn treaty_on(
    nations: &mut NationTable,
    tribes: &mut TribeTable,
    nation: i16,
    other_nation: i16,
    terms: i16,
) -> i16 {
    change_treaty_both_ways(nations, tribes, nation, other_nation, |treaty| {
        treaty | terms
    })
}

/// The original's `treaty_off`: takes the given terms out of the treaty each of two nations
/// holds with the other, and returns the first nation's treaty as it now is.
pub fn treaty_off(
    nations: &mut NationTable,
    tribes: &mut TribeTable,
    nation: i16,
    other_nation: i16,
    terms: i16,
) -> i16 {
    change_treaty_both_ways(nations, tribes, nation, other_nation, |treaty| {
        treaty & !terms
    })
}

fn change_treaty_both_ways(
    nations: &mut NationTable,
    tribes: &mut TribeTable,
    nation: i16,
    other_nation: i16,
    changed: impl Fn(i16) -> i16,
) -> i16 {
    let own_treaty = changed(get_treaty(nations, tribes, nation, other_nation));
    let own_result = set_treaty(nations, tribes, nation, other_nation, own_treaty);
    let others_treaty = changed(get_treaty(nations, tribes, other_nation, nation));
    set_treaty(nations, tribes, other_nation, nation, others_treaty);
    own_result
}
