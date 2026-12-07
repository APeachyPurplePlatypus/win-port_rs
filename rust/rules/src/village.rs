//! Facts about one native settlement.

use crate::game::Game;
use crate::record::{field_position, table_byte, table_i16};
use crate::settlement::{
    Settlement, ANGER_ENTRY_BYTES, ANGER_OFFSET, CAPITAL_FLAG, FLAGS_OFFSET, OWNER_OFFSET,
};
use crate::tribe::{pissed, Tribe, LEVEL_OFFSET};

/// The nation number of the first tribe; the tribes' records are numbered from zero.
const FIRST_TRIBE_NATION: i16 = 4;

/// The original's `base_defenders`: how many braves a new settlement starts with: one more
/// than twice the rank of its tribe, and the rank again for the tribe's capital. The rank is
/// one more than the tribe's level.
pub fn base_defenders(game: &Game, settlement: i16) -> i16 {
    const ROUTINE: &str = "base_defenders";

    let owner_position = field_position::<Settlement>(settlement, OWNER_OFFSET);
    let owner = table_byte(&game.settlements, owner_position, ROUTINE);
    let flags_position = field_position::<Settlement>(settlement, FLAGS_OFFSET);
    let flags = table_byte(&game.settlements, flags_position, ROUTINE);

    let tribe = i16::from(owner) - FIRST_TRIBE_NATION;
    let level_position = field_position::<Tribe>(tribe, LEVEL_OFFSET);
    let rank = i16::from(table_byte(&game.tribes, level_position, ROUTINE)) + 1;

    let defenders = (rank << 1) + 1;
    if flags & CAPITAL_FLAG != 0 {
        defenders + rank
    } else {
        defenders
    }
}

const NO_MENACE: i16 = -1;
const TRIBE_ANGER_THAT_MENACES: i16 = 0x4b;
const SETTLEMENT_ANGER_THAT_MENACES: i16 = 0x80;

/// The original's `menace`: the nation that holds a square, if it is a danger to a nation:
/// a European power always; a tribe only when tribes are asked about and either the tribe
/// is angry enough with the nation or the settlement the unit comes from is. -1 otherwise.
/// "No unit" is a negative number.
pub fn menace(
    game: &Game,
    nation: i16,
    holder: i16,
    are_tribes_asked_about: i16,
    unit_index: i16,
) -> i16 {
    if holder < FIRST_TRIBE_NATION {
        return holder;
    }
    if are_tribes_asked_about == 0 {
        return NO_MENACE;
    }
    let tribe = holder.wrapping_sub(FIRST_TRIBE_NATION);
    let is_tribe_angry = pissed(&game.tribes, tribe, nation) >= TRIBE_ANGER_THAT_MENACES;
    let is_home_angry = unit_index >= 0 && {
        let home = game.units.records[unit_index as usize].home();
        let anger_position = field_position::<Settlement>(i16::from(home), ANGER_OFFSET)
            + i32::from(nation) * ANGER_ENTRY_BYTES;
        table_i16(&game.settlements, anger_position, "menace") >= SETTLEMENT_ANGER_THAT_MENACES
    };
    if is_tribe_angry || is_home_angry {
        holder
    } else {
        NO_MENACE
    }
}
