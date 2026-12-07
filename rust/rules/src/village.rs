//! Facts about one native settlement.

use crate::current::{set_tribe, set_village};
use crate::game::Game;
use crate::map_planes::{feature_loc, owner_set};
use crate::record::{field_position, table_byte, table_byte_mut, table_i16};
use crate::settlement::{
    self, Settlement, ANGER_ENTRY_BYTES, ANGER_OFFSET, CAPITAL_FLAG, FLAGS_OFFSET, OWNER_OFFSET,
    SETTLEMENT_TABLE_CAPACITY,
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

const NO_SETTLEMENT: i16 = -1;
const SETTLEMENT_FEATURE: u8 = 0x02;
const NO_MISSION: u8 = 0xff;
const NO_GOODS: u8 = 0xff;

/// The original's `create_village`: adds a settlement of a tribe at a square and hands back
/// its number; -1, changing nothing, when the table is full. The settlement and its tribe
/// become current, the square is marked as settled and as the tribe's, and the settlement
/// starts with the defenders [`base_defenders`] gives it, which still sees the flags the
/// record held before. Only the low bytes of the nation and the square are kept.
pub fn create_village(game: &mut Game, nation: i16, x: i16, y: i16) -> i16 {
    const ROUTINE: &str = "create_village";

    let settlement = game.header.settlement_count();
    if settlement >= SETTLEMENT_TABLE_CAPACITY as i16 {
        return NO_SETTLEMENT;
    }
    game.header.set_settlement_count(settlement.wrapping_add(1));
    set_village(game, settlement);
    set_tribe(game, nation.wrapping_sub(FIRST_TRIBE_NATION));

    let current_record = game.current.settlement_record;
    game.settlements[current_record].0[OWNER_OFFSET] = nation as u8;
    game.settlements[current_record].0[settlement::X_OFFSET] = x as u8;
    game.settlements[current_record].0[settlement::Y_OFFSET] = y as u8;
    let defenders = base_defenders(game, settlement);
    game.settlements[current_record].0[settlement::SIZE_OFFSET] = defenders as u8;
    game.settlements[current_record].0[settlement::MISSION_OFFSET] = NO_MISSION;
    game.settlements[current_record].0[settlement::GROWTH_OFFSET] = 0;

    *feature_loc(game, x, y) |= SETTLEMENT_FEATURE;
    owner_set(game, x, y, nation);

    let fields_of_new_record = [
        (FLAGS_OFFSET, 0),
        (settlement::REFUSED_GOODS_OFFSET, NO_GOODS),
        (settlement::SOLD_GOODS_OFFSET, NO_GOODS),
        (settlement::BOUGHT_GOODS_OFFSET, NO_GOODS),
    ];
    for (field_offset, byte) in fields_of_new_record {
        let position = field_position::<Settlement>(settlement, field_offset);
        *table_byte_mut(&mut game.settlements, position, ROUTINE) = byte;
    }
    settlement
}
