//! How the four European powers rank against each other.

use crate::arithmetic::sort_16x16;
use crate::game::Game;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::treasury::check_gold;

const NATION_COUNT: usize = EUROPEAN_NATION_COUNT as usize;
/// The kinds of unit counted for each power: every kind before the natives' braves.
pub const TALLIED_UNIT_KIND_COUNT: usize = 19;
const SCORE_PER_COLONY: i16 = 2;
const GOLD_PER_SCORE_POINT: i32 = 100;

/// What the game keeps about each European power's standing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standings {
    /// How many colonists each power has.
    pub populations: [u8; NATION_COUNT],
    pub colony_counts: [u8; NATION_COUNT],
    /// How many of each power's colonists live in its colonies.
    pub colony_populations: [u8; NATION_COUNT],
    pub average_colony_sizes: [i16; NATION_COUNT],
    /// How many of each power's colonies the computer player holds to have room to grow.
    pub colonies_with_room: [i8; NATION_COUNT],
    /// How many holds each power's ships have between them.
    pub cargo_capacities: [u8; NATION_COUNT],
    pub unit_counts: [u8; NATION_COUNT],
    pub ship_counts: [u8; NATION_COUNT],
    /// How many of each power's ships are making for a sea lane to Europe.
    pub ships_in_transit: [u8; NATION_COUNT],
    /// How many of each power's units waiting in Europe are not ships.
    pub europe_land_unit_counts: [u8; NATION_COUNT],
    pub military_powers: [u16; NATION_COUNT],
    /// How many free colonists each power has.
    pub free_colonists: [u8; NATION_COUNT],
    /// The defence strength of each power's land units.
    pub defence_strengths: [u8; NATION_COUNT],
    /// How many of each power's ships can attack.
    pub armed_ship_counts: [u8; NATION_COUNT],
    pub military_targets: [u8; NATION_COUNT],
    /// The attack strength of each power's land units in the field.
    pub field_attack_strengths: [u8; NATION_COUNT],
    /// How many units of each of the first kinds each power has.
    pub unit_tallies: [[u8; TALLIED_UNIT_KIND_COUNT]; NATION_COUNT],
    /// The powers from the weakest to the strongest.
    pub nations_by_rank: [i16; NATION_COUNT],
    /// Each power's place in that order, 0 for the weakest.
    pub ranks: [u16; NATION_COUNT],
}

impl Standings {
    pub const BLANK: Standings = Standings {
        populations: [0; NATION_COUNT],
        colony_counts: [0; NATION_COUNT],
        colony_populations: [0; NATION_COUNT],
        average_colony_sizes: [0; NATION_COUNT],
        colonies_with_room: [0; NATION_COUNT],
        cargo_capacities: [0; NATION_COUNT],
        unit_counts: [0; NATION_COUNT],
        ship_counts: [0; NATION_COUNT],
        ships_in_transit: [0; NATION_COUNT],
        europe_land_unit_counts: [0; NATION_COUNT],
        military_powers: [0; NATION_COUNT],
        free_colonists: [0; NATION_COUNT],
        defence_strengths: [0; NATION_COUNT],
        armed_ship_counts: [0; NATION_COUNT],
        military_targets: [0; NATION_COUNT],
        field_attack_strengths: [0; NATION_COUNT],
        unit_tallies: [[0; TALLIED_UNIT_KIND_COUNT]; NATION_COUNT],
        nations_by_rank: [0; NATION_COUNT],
        ranks: [0; NATION_COUNT],
    };
}

/// The original's `set_ranks`: orders the European powers by a score of their colonists,
/// colonies, gold and military power, and notes each one's place.
pub fn set_ranks(game: &mut Game) {
    let mut scores = [0; NATION_COUNT];
    for (nation, score) in scores.iter_mut().enumerate() {
        game.standings.nations_by_rank[nation] = nation as i16;
        *score = score_of(game, nation);
    }
    sort_16x16(
        NATION_COUNT as i16,
        &mut game.standings.nations_by_rank,
        &mut scores,
    );
    for (rank, nation) in game.standings.nations_by_rank.into_iter().enumerate() {
        game.standings.ranks[nation as usize] = rank as u16;
    }
}

fn score_of(game: &Game, nation: usize) -> i16 {
    let standings = &game.standings;
    let score_for_gold = (check_gold(&game.nations, nation as i16) / GOLD_PER_SCORE_POINT) as i16;
    i16::from(standings.populations[nation])
        .wrapping_add(i16::from(standings.colony_counts[nation]) * SCORE_PER_COLONY)
        .wrapping_add(score_for_gold)
        .wrapping_add(standings.military_powers[nation] as i16)
}
