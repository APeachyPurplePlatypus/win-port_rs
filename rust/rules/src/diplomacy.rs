//! Treaties between nations.

use crate::game::Game;
use crate::nation::{self, european_power, Nation, NationTable, EUROPEAN_NATION_COUNT};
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

/// The treaty term two nations at peace hold.
pub(crate) const PEACE_TERM: i16 = 0x40;
/// A treaty term whose meaning is not established. `is_enemy` looks for treaties that have
/// it and are not at peace.
pub(crate) const DEALINGS_TERM: i16 = 0x20;

fn has_dealings_without_peace(game: &Game, nation: i16, other_nation: i16) -> bool {
    let treaty = get_treaty(&game.nations, &game.tribes, nation, other_nation);
    treaty & (DEALINGS_TERM | PEACE_TERM) == DEALINGS_TERM
}

fn is_independent(game: &Game, nation: i16) -> bool {
    let position = field_position::<Nation>(nation, nation::FLAGS_OFFSET);
    table_byte(&game.nations, position, "is_enemy") & nation::INDEPENDENT_FLAG != 0
}

/// Whether the player, having dealings without peace with a power, is stronger in arms than
/// it or has more colonists than `power_whose_colonists_are_compared`.
fn is_overawed_by_the_player(
    game: &Game,
    power: i16,
    power_whose_colonists_are_compared: i16,
) -> bool {
    const ROUTINE: &str = "is_enemy";
    let player_nation = game.header.player_nation();
    if !has_dealings_without_peace(game, power, player_nation) {
        return false;
    }
    let standings = &game.standings;
    let player = european_power(player_nation, ROUTINE);
    let power = european_power(power, ROUTINE);
    let compared = european_power(power_whose_colonists_are_compared, ROUTINE);
    standings.military_powers[player] > standings.military_powers[power]
        || standings.populations[player] > standings.populations[compared]
}

/// How many of the other powers `nation` has dealings without peace with, `other_nation`
/// counting when it has not.
fn count_of_open_quarrels(game: &Game, nation: i16, other_nation: i16) -> i16 {
    let mut count = 0;
    for third_nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        let is_third = third_nation != nation && third_nation != other_nation;
        if is_third && has_dealings_without_peace(game, nation, third_nation) {
            count += 1;
        }
    }
    if !has_dealings_without_peace(game, nation, other_nation) {
        count += 1;
    }
    count
}

const FIRST_TURN_OF_ENMITY: i16 = 40;
const COLONISTS_OF_A_POWER_WORTH_FIGHTING: u8 = 8;
/// The bodies of land `is_enemy` weighs: the first and the last of the table are left out.
const REGIONS_WEIGHED: std::ops::Range<usize> = 1..15;
const ODDS_WANTED_OVER_QUARRELS: i16 = 4;

/// The original's `is_enemy`: whether the computer player of `nation` would break with
/// `other_nation`. It keeps the peace while the player leads the strongest power, in the
/// first turns, while both powers are small, once either is independent, while the player
/// overawes either, and where `other_nation` out-arms it on a body of land it has colonies
/// on. Otherwise it breaks when its arms on the lands both stand on are strong enough for
/// the quarrels it already has, or when it has no colony on any such land.
pub fn is_enemy(game: &Game, nation: i16, other_nation: i16) -> bool {
    const ROUTINE: &str = "is_enemy";
    let strongest_nation = game.standings.nations_by_rank[EUROPEAN_NATION_COUNT as usize - 1];
    if i16::from(game.header.player_nation() as u8) == strongest_nation {
        return false;
    }
    if game.header.turn_counter() < FIRST_TURN_OF_ENMITY {
        return false;
    }
    let is_small = |nation: i16| {
        game.standings.colony_populations[european_power(nation, ROUTINE)]
            < COLONISTS_OF_A_POWER_WORTH_FIGHTING
    };
    if is_small(nation) && is_small(other_nation) {
        return false;
    }
    if is_independent(game, nation) || is_independent(game, other_nation) {
        return false;
    }
    // BUG(1995) B29: whether the player overawes the other nation is judged by this
    // nation's colonists, not the other's.
    if is_overawed_by_the_player(game, nation, nation)
        || is_overawed_by_the_player(game, other_nation, nation)
    {
        return false;
    }
    let power = european_power(nation, ROUTINE);
    let other_power = european_power(other_nation, ROUTINE);
    let reluctance = count_of_open_quarrels(game, nation, other_nation)
        - i16::from(game.leader_traits[power].aggression());
    let regions = &game.regions;
    let mut own_attack = 0;
    let mut their_strength = 1;
    let mut own_colonies_at_stake = 0;
    for region in REGIONS_WEIGHED {
        let colonies = i16::from(regions.colony_counts[power][region]);
        let attack = i16::from(regions.attacks[power][region]);
        let units = i16::from(regions.unit_counts[power][region]);
        let their_attack = i16::from(regions.attacks[other_power][region]);
        let their_units = i16::from(regions.unit_counts[other_power][region]);
        if colonies != 0 && (units >> 1) + (attack >> 1) < their_attack {
            return false;
        }
        if attack != 0 && their_units != 0 {
            own_attack += attack;
            their_strength += their_units + (their_attack >> 1);
            own_colonies_at_stake += colonies;
        }
    }
    own_attack * 4 / their_strength >= reluctance + ODDS_WANTED_OVER_QUARRELS
        || own_colonies_at_stake == 0
}
