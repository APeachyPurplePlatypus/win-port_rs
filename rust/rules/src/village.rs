//! Facts about one native settlement.

use crate::game::Game;
use crate::record::{field_position, table_byte};
use crate::settlement::{Settlement, CAPITAL_FLAG, FLAGS_OFFSET, OWNER_OFFSET};
use crate::tribe::{Tribe, LEVEL_OFFSET};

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
