//! How much a European power's computer player wants another colony.

use crate::arithmetic::max_int_1028_e350;
use crate::game::Game;
use crate::nation::european_power;

const MOST_COLONIES_ON_THE_MAP: i16 = 0x30;
const WISH_OF_A_POWER_WITH_NOWHERE_TO_GROW: i16 = 8;
const COLONISTS_FOR_EACH_COLONY: i16 = 4;
const COLONY_SIZE_WANTED: i16 = 7;
const SIZE_GIVEN_UP_FOR_EACH_POINT_OF_EXPANSION: i16 = 3;

/// A number moved half of the way to another, the half rounded up.
fn halfway_towards(number: i16, goal: i16) -> i16 {
    match number.cmp(&goal) {
        std::cmp::Ordering::Greater => number - ((number - goal + 1) >> 1),
        std::cmp::Ordering::Less => number + ((goal - number + 1) >> 1),
        std::cmp::Ordering::Equal => number,
    }
}

/// The original's `build_another_colony`: how much a power wants another colony. Nothing
/// once the map is full of colonies, and a flat wish for a power with no colony or with none
/// that has room. Otherwise the colonists it has beyond one for each colony, shared out
/// by its leader's eagerness, drawn half of the way to half its ships' holds, and cut for
/// every colony while its colonies are smaller on average than its leader wants them.
pub fn build_another_colony(game: &Game, nation: i16) -> i16 {
    const ROUTINE: &str = "build_another_colony";
    if game.header.colony_count() >= MOST_COLONIES_ON_THE_MAP {
        return 0;
    }
    let power = european_power(nation, ROUTINE);
    let standings = &game.standings;
    let colony_count = i16::from(standings.colony_counts[power]);
    if colony_count < 1 || standings.colonies_with_room[power] == 0 {
        return WISH_OF_A_POWER_WITH_NOWHERE_TO_GROW;
    }
    let expansion = i16::from(game.leader_traits[power].expansion());
    let colonists_for_each_colony = COLONISTS_FOR_EACH_COLONY - expansion;
    assert!(
        colonists_for_each_colony != 0,
        "{ROUTINE} divides by zero for a leader whose expansion is {expansion}"
    );
    let spare_colonists = i16::from(standings.populations[power]) - colony_count;
    let half_the_holds = i16::from(standings.cargo_capacities[power] >> 1);
    let mut wish = halfway_towards(spare_colonists / colonists_for_each_colony, half_the_holds);
    let size_wanted = COLONY_SIZE_WANTED - expansion * SIZE_GIVEN_UP_FOR_EACH_POINT_OF_EXPANSION;
    let average_size = standings.average_colony_sizes[power];
    if average_size < size_wanted {
        let shortfall = size_wanted.wrapping_sub(average_size);
        wish = wish.wrapping_sub(colony_count.wrapping_mul(shortfall.wrapping_add(1)));
    }
    max_int_1028_e350(0, wish)
}
