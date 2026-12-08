//! How much a European power's computer player wants another colony.

use crate::arithmetic::{max_int_1028_e350, min_int_1028_e376};
use crate::colonist::{any_spec, CONVERT};
use crate::game::Game;
use crate::map_planes::land_region_at;
use crate::nation::european_power;
use crate::nearest::find_close_colony;
use crate::regions::region_build_factor;
use crate::unit::{Unit, UnitKind};
use crate::unit_facts::unit_record;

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

const DISTANCE_FOR_EACH_POINT: i16 = 5;
const POINTS_WITH_NO_COLONY_FOUND: i16 = 2;
const POINTS_FOR_PIONEERS: i16 = 2;
const POINTS_FOR_SOLDIERS: i16 = -2;
const POINTS_FOR_DRAGOONS: i16 = -3;
const POINTS_FOR_COLONISTS: i16 = -2;
const POINTS_FOR_A_TRAINED_COLONIST: i16 = -2;
const POINTS_FOR_A_CONVERT: i16 = -20;
const TURNS_FOR_EACH_POINT_SHIFT: u32 = 4;

/// What the kind of a unit and its colonist's training add to its fitness to found a
/// colony.
fn points_for_the_unit_itself(unit: &Unit) -> i16 {
    let kind = unit.kind();
    if kind == UnitKind::PIONEERS {
        return POINTS_FOR_PIONEERS;
    }
    if kind == UnitKind::SOLDIERS {
        return POINTS_FOR_SOLDIERS;
    }
    if kind == UnitKind::DRAGOONS {
        return POINTS_FOR_DRAGOONS;
    }
    if kind != UnitKind::COLONISTS {
        return 0;
    }
    let specialty = i16::from(unit.specialty().0);
    let mut points = POINTS_FOR_COLONISTS;
    if any_spec(specialty) {
        points += POINTS_FOR_A_TRAINED_COLONIST;
    }
    if specialty == CONVERT {
        points += POINTS_FOR_A_CONVERT;
    }
    points
}

/// The original's `unit_build_factor`: what a unit loses, as a founder of a colony for its
/// power's computer player, by what it is and where it stands. Never above nought.
///
/// A power with colonies counts the distance to its nearest one on the given body of land,
/// which is looked for and so becomes the current colony. Pioneers gain, soldiers, dragoons
/// and colonists lose, a trained colonist more and a convert most of all. A power that
/// wants another colony adds a point for every sixteen turns since the turn its record
/// keeps as `founded`.
pub fn unit_build_factor(game: &mut Game, nation: i16, unit_index: i16, land: i16) -> i16 {
    const ROUTINE: &str = "unit_build_factor";
    let power = european_power(nation, ROUTINE);
    let unit = *unit_record(game, unit_index);

    let mut points = 0;
    if game.standings.colony_counts[power] != 0 {
        let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
        points = if find_close_colony(game, x, y, nation, land) >= 0 {
            game.nearest_distance / DISTANCE_FOR_EACH_POINT - 1
        } else {
            POINTS_WITH_NO_COLONY_FOUND
        };
    }
    points += points_for_the_unit_itself(&unit);
    if build_another_colony(game, nation) != 0 {
        let turns_since_founding = game
            .header
            .turn_counter()
            .wrapping_sub(game.nations[power].founded());
        points = points.wrapping_add(turns_since_founding >> TURNS_FOR_EACH_POINT_SHIFT);
    }
    min_int_1028_e376(0, points)
}

/// The original's `unit_build_another`: how much a power's computer player wants a unit to
/// found another colony where it stands: the power's wish for another colony, what the
/// body of land under the unit invites, and what the unit itself loses. Never below nought.
pub fn unit_build_another(game: &mut Game, nation: i16, unit_index: i16) -> i16 {
    let unit = *unit_record(game, unit_index);
    let land = land_region_at(game, i16::from(unit.x()), i16::from(unit.y()));
    let wish = build_another_colony(game, nation)
        .wrapping_add(region_build_factor(&game.regions, nation, land))
        .wrapping_add(unit_build_factor(game, nation, unit_index, land));
    max_int_1028_e350(0, wish)
}
