//! Scoring each square of a new map as a place for a colony, for the computer players.

use crate::arithmetic::minimax;
use crate::control_chain::Controls;
use crate::directions::{water_access, DIRECTION_COUNT};
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::{continent_at, map_get, site_loc, terrain_at, terrain_is_ocean, OCEAN};
use crate::opening_pages::{build_check, OpeningHost};
use crate::record::{field_position, table_byte};
use crate::resources::resource_at;
use crate::terrain::{TerrainFacts, VALUE_OFFSET};

const ROUTINE: &str = "map_analysis";
/// What the map's steps give [`build_check`]: the player cannot send the pages away.
const PAGES_GO_ON: i16 = 0;
const NO_RESOURCE: i16 = -1;
const RIVER: u8 = 0x40;
const MOUNTAINS: i16 = 27;
const HILLS: i16 = 28;
/// The body of water that is the open sea, not a lake.
const OPEN_SEA: u8 = 1;

/// How much each square of the ring around a colony counts towards its score, in the
/// ring's order. The ring starts with the eight neighbours from the north round by the
/// east, so the four from north to south-east count more than the other four.
const RING_WEIGHTS: [i16; 21] = [
    9, 9, 9, 9, 6, 6, 6, 6, 4, 4, 4, 4, 3, 3, 3, 3, 3, 3, 3, 3, 4,
];
/// Ocean among this many first squares of the ring counts half.
const RING_SQUARES_WHERE_OCEAN_COUNTS_HALF: usize = 4;
const OCEAN_LEAST_VALUE: i16 = 2;
const OCEAN_VALUE_PER_LAND_NEIGHBOUR: i16 = 2;
const OCEAN_VALUE_SHIFT: u32 = 2;
const SCORE_DIVISOR: i16 = 10;
/// The site byte holds a score of 0 to this.
const HIGHEST_SCORE: i16 = 0xf;

/// The original's `map_analysis`: scores every square of the map as a place for a colony,
/// from what the squares around it are worth, and keeps the score in the site plane. Water
/// and the map's border score nothing.
/// The opening's pages turn as they are due after each row.
pub fn map_analysis(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    for y in 0..game.map_size.height {
        for x in 0..game.map_size.width {
            let score = colony_site_score(game, x, y);
            *site_loc(game, x, y) = score as u8;
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

fn colony_site_score(game: &mut Game, x: i16, y: i16) -> i16 {
    let is_land_on_the_map = on_map(game.map_size, x, y) && !terrain_is_ocean(game, x, y);
    let mut total = if is_land_on_the_map {
        worth_of_the_ring(game, x, y)
    } else {
        0
    };
    let reaches_the_open_sea =
        water_access(game, x, y) && continent_at(game, game.ocean_x, game.ocean_y) == OPEN_SEA;
    if !reaches_the_open_sea {
        total >>= 1;
    }
    match terrain_at(game, x, y) {
        MOUNTAINS => total = 0,
        HILLS => total >>= 1,
        _ => {}
    }
    minimax(total / SCORE_DIVISOR, 0, HIGHEST_SCORE)
}

fn worth_of_the_ring(game: &Game, x: i16, y: i16) -> i16 {
    let steps = &game.steps;
    let mut total: i16 = 0;
    for (ring_square, weight) in RING_WEIGHTS.into_iter().enumerate() {
        let ring_x = i16::from(steps.field_column_steps[ring_square]).wrapping_add(x);
        let ring_y = i16::from(steps.field_row_steps[ring_square]).wrapping_add(y);
        if !on_map(game.map_size, ring_x, ring_y) {
            continue;
        }
        let terrain = terrain_at(game, ring_x, ring_y);
        let mut worth = worth_of_a_square(game, ring_x, ring_y, terrain);
        if map_get(game, ring_x, ring_y) & RIVER != 0 {
            worth = worth.wrapping_add(1);
        }
        if ring_square < RING_SQUARES_WHERE_OCEAN_COUNTS_HALF && terrain == i16::from(OCEAN) {
            worth = (worth + 1) >> 1;
        }
        total = total.wrapping_add(worth.wrapping_mul(weight) >> 1);
    }
    total
}

/// What a square's resource is worth if it has one; for ocean, more the more land is
/// around it; otherwise what its terrain is worth.
fn worth_of_a_square(game: &Game, x: i16, y: i16, terrain: i16) -> i16 {
    let resource = resource_at(game, x, y);
    if resource != NO_RESOURCE {
        return worth_of_a_resource(game, resource);
    }
    if terrain == i16::from(OCEAN) {
        return worth_of_ocean(game, x, y);
    }
    let position = field_position::<TerrainFacts>(terrain, VALUE_OFFSET);
    i16::from(table_byte(&game.terrain_facts, position, ROUTINE))
}

fn worth_of_a_resource(game: &Game, resource: i16) -> i16 {
    let values = &game.data_tables.resource_values;
    let value = usize::try_from(resource)
        .ok()
        .and_then(|index| values.get(index))
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} reads the value of resource {resource} from a table of {}",
                values.len()
            )
        });
    i16::from(*value)
}

fn worth_of_ocean(game: &Game, x: i16, y: i16) -> i16 {
    let land_neighbours = (0..DIRECTION_COUNT)
        .map(|direction| game.steps.neighbour(x, y, direction))
        .filter(|&(neighbour_x, neighbour_y)| !terrain_is_ocean(game, neighbour_x, neighbour_y))
        .count() as i16;
    let worth = OCEAN_LEAST_VALUE + land_neighbours * OCEAN_VALUE_PER_LAND_NEIGHBOUR;
    worth >> OCEAN_VALUE_SHIFT
}
