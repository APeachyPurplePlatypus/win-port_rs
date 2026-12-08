//! Facts about one native settlement.

use crate::arithmetic::{max_int_1038_86a6, max_ptr_1038_8d92};
use crate::current::{set_tribe, set_village};
use crate::game::Game;
use crate::map::map_dist;
use crate::map_planes::{feature_loc, feature_set, owner_set};
use crate::nation::{has_father, is_played_by_a_person};
use crate::record::{field_position, table_byte, table_byte_mut, table_i16};
use crate::resources::resource_at;
use crate::settlement::{
    self, Settlement, ANGER_ENTRY_BYTES, ANGER_OFFSET, CAPITAL_FLAG, FLAGS_OFFSET, OWNER_OFFSET,
    SETTLEMENT_TABLE_CAPACITY,
};
use crate::treasury::{check_gold, subtract_gold};
use crate::tribe::{piss_factor, pissed, Tribe, LAND_SALES_OFFSET, LEVEL_OFFSET};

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

const PETER_MINUIT: i16 = 2;
const NO_RESOURCE: i16 = -1;

/// How many colonists a European power has. Only the four powers are counted.
fn population_of_power(game: &Game, nation: i16, routine: &str) -> i16 {
    let populations = &game.standings.populations;
    assert!(
        (0..populations.len() as i16).contains(&nation),
        "{routine} reads the population of nation {nation}, and {} powers are counted",
        populations.len()
    );
    i16::from(populations[nation as usize])
}

/// The original's `village_bribe`: what a settlement's tribe asks of a nation for a square
/// of the land the settlement claims, and makes the settlement and its tribe current.
///
/// The price grows with the tribe's level and the land it has already sold and falls with
/// the square's distance from the settlement; a power with few colonists pays less, and a
/// square with a resource costs double. A nation led by a person pays more at harder levels
/// and more again the angrier the tribe is with the nation whose turn it is; a capital asks
/// half as much again; Peter Minuit makes the land free.
pub fn village_bribe(game: &mut Game, settlement: i16, nation: i16, x: i16, y: i16) -> i16 {
    const ROUTINE: &str = "village_bribe";
    const BASE_FOR_A_PERSON: i16 = 6;
    const BASE_FOR_THE_COMPUTER: i16 = 12;
    const GOLD_PER_POINT_FOR_A_PERSON: i16 = 65;
    const GOLD_PER_POINT_FOR_THE_COMPUTER: i16 = 50;
    const POPULATION_THAT_PAYS_IN_FULL: i16 = 10;

    set_village(game, settlement);
    let village = &game.settlements[game.current.settlement_record];
    let distance = map_dist(x, y, i16::from(village.x()), i16::from(village.y()));
    let is_capital = village.0[FLAGS_OFFSET] & CAPITAL_FLAG != 0;
    let tribe = &game.tribes[game.current.tribe_record];
    let standing_of_tribe =
        i16::from(tribe.0[LEVEL_OFFSET]) + i16::from(tribe.0[LAND_SALES_OFFSET]);
    let difficulty = i16::from(game.header.difficulty());
    let is_asked_of_a_person = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);

    let (points_before_distance, gold_per_point) = if is_asked_of_a_person {
        (
            standing_of_tribe + difficulty * 2 + BASE_FOR_A_PERSON,
            GOLD_PER_POINT_FOR_A_PERSON,
        )
    } else {
        (
            standing_of_tribe + BASE_FOR_THE_COMPUTER - difficulty,
            GOLD_PER_POINT_FOR_THE_COMPUTER,
        )
    };
    let colonists_short =
        (POPULATION_THAT_PAYS_IN_FULL - population_of_power(game, nation, ROUTINE)) >> 1;
    let mut points = points_before_distance
        .wrapping_sub(distance)
        .wrapping_sub(*max_ptr_1038_8d92(&0, &colonists_short));
    if resource_at(game, x, y) != NO_RESOURCE {
        points = points.wrapping_mul(2);
    }

    let mut price = max_int_1038_86a6(1, points).wrapping_mul(gold_per_point);
    if is_asked_of_a_person {
        let anger = pissed(
            &game.tribes,
            game.current.tribe_requested,
            game.header.turn_nation(),
        );
        price = (piss_factor(anger) + 1).wrapping_mul(price);
    }
    if is_capital {
        price = price.wrapping_add(price >> 1);
    }
    if has_father(&game.nations, nation, PETER_MINUIT) {
        price = 0;
    }
    price >> 1
}

const LAND_PAID_FOR: i16 = 0x10;

/// The original's `buy_this`: a nation the computer leads buys a square of the land a
/// settlement claims, if it has the price and half as much again. The tribe counts one more
/// square sold and the square is marked as paid for. A nation led by a person buys nothing
/// here. Says whether the square was bought.
pub fn buy_this(game: &mut Game, settlement: i16, nation: i16, x: i16, y: i16) -> bool {
    if is_played_by_a_person(&game.nation_texts, nation, "buy_this") {
        return false;
    }
    let price = village_bribe(game, settlement, nation, x, y);
    let gold_after_paying = check_gold(&game.nations, nation).wrapping_sub(i32::from(price));
    if gold_after_paying < i32::from(price >> 1) {
        return false;
    }
    subtract_gold(&mut game.nations, nation, i32::from(price));
    let land_sales = &mut game.tribes[game.current.tribe_record].0[LAND_SALES_OFFSET];
    *land_sales = land_sales.wrapping_add(1);
    feature_set(game, x, y, LAND_PAID_FOR, true);
    true
}
