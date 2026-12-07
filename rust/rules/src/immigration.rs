//! How many crosses a European power needs for its next immigrant.

use crate::arithmetic::min_int_1048_db44;
use crate::game::Game;
use crate::nation::{self, is_played_by_a_person, Nation};
use crate::record::{field_position, table_byte};
use crate::unit_facts::job_of_unit;

const ENGLAND: i16 = 0;
const EUROPE_COLUMN_BASE: u8 = 236;
/// The flag of a power whose colonists waiting on the docks cost it crosses.
const WAITING_COLONISTS_COST_CROSSES_FLAG: u8 = 0x40;

const CROSSES_MADE_AT_HOME: i16 = 2;
const CROSSES_LOST_TO_A_WAITING_COLONIST: i16 = 2;
const MOST_CROSSES_NEEDED: i16 = 4000;
const CROSSES_NEEDED_BESIDE_PEOPLE: i16 = 8;
const DIFFICULTY_SCALE: i16 = 8;
const DIFFICULTY_SCALE_SHIFT: u32 = 3;

/// What [`europe_religious_threshold`] works out for a power.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Immigration {
    /// The crosses the power needs for its next immigrant.
    pub crosses_needed: i16,
    /// The crosses the power gains this turn beside what its colonies make: two, or two
    /// lost for each colonist waiting on its docks.
    pub crosses_beside_colonies: i16,
}

/// The people a power has: everyone inside its colonies and each of its units.
fn people_of(game: &Game, nation: u8) -> i16 {
    let mut people: i16 = 0;
    for colony in &game.colonies[..game.header.colony_count().max(0) as usize] {
        if colony.nation() == nation {
            people = i16::from(colony.population()).wrapping_add(people);
        }
    }
    for unit in &game.units.records[..game.header.unit_count().max(0) as usize] {
        if unit.owner_nation() == nation {
            people = people.wrapping_add(1);
        }
    }
    people
}

/// How many of a power's colonists wait on its docks in Europe.
fn colonists_waiting_on_docks(game: &Game, nation: i16) -> i16 {
    let docks_column = (nation as u8).wrapping_add(EUROPE_COLUMN_BASE);
    let mut waiting: i16 = 0;
    for unit_index in 0..game.header.unit_count() {
        let unit = &game.units.records[unit_index as usize];
        let is_waiting = unit.owner_nation() == nation as u8
            && unit.x() == docks_column
            && job_of_unit(game, unit_index) >= 0;
        if is_waiting {
            waiting = waiting.wrapping_add(1);
        }
    }
    waiting
}

/// The original's `europe_religious_threshold`: the crosses a power needs for its next
/// immigrant: two for each of its people and eight more, at most four thousand; less on
/// harder levels unless a person plays the current power; and two thirds of that while the
/// current power is England. Only the low byte of the nation is compared with owners.
pub fn europe_religious_threshold(game: &Game, nation: i16) -> Immigration {
    const ROUTINE: &str = "europe_religious_threshold";

    let people = people_of(game, nation as u8);
    let waiting = colonists_waiting_on_docks(game, nation);
    let flags_position = field_position::<Nation>(nation, nation::FLAGS_OFFSET);
    let do_waiting_cost_crosses = waiting > 0
        && table_byte(&game.nations, flags_position, ROUTINE) & WAITING_COLONISTS_COST_CROSSES_FLAG
            != 0;
    let crosses_beside_colonies = if do_waiting_cost_crosses {
        waiting
            .wrapping_mul(CROSSES_LOST_TO_A_WAITING_COLONIST)
            .wrapping_neg()
    } else {
        CROSSES_MADE_AT_HOME
    };

    let doubled = if people < MOST_CROSSES_NEEDED {
        people.wrapping_mul(2)
    } else {
        people
    };
    let needed_at_easiest = min_int_1048_db44(
        doubled.wrapping_add(CROSSES_NEEDED_BESIDE_PEOPLE),
        MOST_CROSSES_NEEDED,
    );
    let current_nation = game.current.nation;
    let needed_at_this_level = if is_played_by_a_person(&game.nation_texts, current_nation, ROUTINE)
    {
        needed_at_easiest
    } else {
        let ease = DIFFICULTY_SCALE.wrapping_sub(i16::from(game.header.difficulty()));
        ease.wrapping_mul(needed_at_easiest) >> DIFFICULTY_SCALE_SHIFT
    };
    let crosses_needed = if current_nation == ENGLAND {
        needed_at_this_level.wrapping_mul(2) / 3
    } else {
        needed_at_this_level
    };
    Immigration {
        crosses_needed,
        crosses_beside_colonies,
    }
}
