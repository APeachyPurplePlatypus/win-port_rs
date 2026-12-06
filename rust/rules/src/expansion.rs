//! How much a European power wants another colony.

use crate::colony::COLONY_TABLE_CAPACITY;
use crate::game::Game;
use crate::nation::EUROPEAN_NATION_COUNT;

pub const LEADER_TRAITS_RECORD_BYTES: usize = 4;
const SECOND_TRAIT_OFFSET: usize = 1;

/// The character of a European power's leader. The values come from the game's own files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeaderTraits(pub [u8; LEADER_TRAITS_RECORD_BYTES]);

impl LeaderTraits {
    pub const BLANK: LeaderTraits = LeaderTraits([0; LEADER_TRAITS_RECORD_BYTES]);

    /// The second of the leader's traits, as a signed byte. A higher value makes the power
    /// want more colonies and be content with smaller ones; what else it stands for is not
    /// established.
    pub fn second_trait(&self) -> i8 {
        self.0[SECOND_TRAIT_OFFSET] as i8
    }
}

pub type LeaderTraitsTable = [LeaderTraits; EUROPEAN_NATION_COUNT as usize];

/// What the game has counted up about each European power.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NationCensus {
    pub population: [u8; EUROPEAN_NATION_COUNT as usize],
    pub colony_count: [u8; EUROPEAN_NATION_COUNT as usize],
    pub cargo_capacity: [u8; EUROPEAN_NATION_COUNT as usize],
    /// Zero for a power none of whose colonies has room.
    pub colonies_with_room: [u8; EUROPEAN_NATION_COUNT as usize],
    pub average_colony_size: [i16; EUROPEAN_NATION_COUNT as usize],
}

impl NationCensus {
    pub const BLANK: NationCensus = NationCensus {
        population: [0; EUROPEAN_NATION_COUNT as usize],
        colony_count: [0; EUROPEAN_NATION_COUNT as usize],
        cargo_capacity: [0; EUROPEAN_NATION_COUNT as usize],
        colonies_with_room: [0; EUROPEAN_NATION_COUNT as usize],
        average_colony_size: [0; EUROPEAN_NATION_COUNT as usize],
    };
}

const WISH_WHEN_THE_MAP_IS_FULL: i16 = 0;
const WISH_WITHOUT_A_COLONY_TO_GROW: i16 = 8;
const COLONISTS_PER_COLONY_WISHED: i16 = 4;
const COLONY_SIZE_WANTED: i16 = 7;
const COLONY_SIZE_GIVEN_UP_PER_TRAIT_POINT: i16 = 3;

/// The original's `build_another_colony`: how much a European power wants another colony,
/// never below nothing: nothing once the map holds every colony it can, a fixed wish for a
/// power with no colony or none with room, and otherwise its colonists beyond one a colony,
/// drawn halfway towards half its cargo room and cut for colonies smaller than its leader
/// wants.
pub fn build_another_colony(game: &Game, nation: i16) -> i16 {
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "build_another_colony reads nation {nation} of tables that hold {EUROPEAN_NATION_COUNT}"
    );
    let nation_index = nation as usize;
    let census = &game.nation_census;
    let colony_count = i16::from(census.colony_count[nation_index]);
    if game.header.colony_count() >= COLONY_TABLE_CAPACITY as i16 {
        return WISH_WHEN_THE_MAP_IS_FULL;
    }
    if colony_count < 1 || census.colonies_with_room[nation_index] == 0 {
        return WISH_WITHOUT_A_COLONY_TO_GROW;
    }

    let leader_trait = i16::from(game.leader_traits[nation_index].second_trait());
    let colonists_per_colony_wished = COLONISTS_PER_COLONY_WISHED - leader_trait;
    // BUG(1995) B82: a trait of 4 makes this a division by zero, which stops the 1995 program.
    assert!(
        colonists_per_colony_wished != 0,
        "build_another_colony divides by zero for nation {nation}, whose leader's trait is \
         {leader_trait}"
    );
    let spare_colonists = i16::from(census.population[nation_index]) - colony_count;
    let wish_from_colonists = spare_colonists / colonists_per_colony_wished;
    let half_the_cargo_room = i16::from(census.cargo_capacity[nation_index]) >> 1;
    let wish = drawn_halfway_towards(half_the_cargo_room, wish_from_colonists);

    let colony_size_wanted =
        COLONY_SIZE_WANTED - leader_trait * COLONY_SIZE_GIVEN_UP_PER_TRAIT_POINT;
    let average_colony_size = census.average_colony_size[nation_index];
    if average_colony_size >= colony_size_wanted {
        return wish.max(0);
    }
    let size_missing = colony_size_wanted.wrapping_sub(average_colony_size);
    let cut_for_small_colonies = colony_count.wrapping_mul(size_missing.wrapping_add(1));
    wish.wrapping_sub(cut_for_small_colonies).max(0)
}

/// `value` moved half the distance to `target`, the half rounded up.
fn drawn_halfway_towards(target: i16, value: i16) -> i16 {
    if value > target {
        value - ((value - target + 1) >> 1)
    } else if value < target {
        value + ((target - value + 1) >> 1)
    } else {
        value
    }
}
