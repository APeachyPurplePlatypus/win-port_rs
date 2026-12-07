//! Bonus resources: the special riches some squares have.

use crate::game::Game;
use crate::map::map_index_in_range;
use crate::map_planes::{
    feature_get, is_village, map_get, terrain_at, ARCTIC, FIRST_FOREST, OCEAN, SEA_LANE,
};

/// One entry for every number `terrain_at` can give, hills and mountains among them.
pub const TERRAIN_BONUS_COUNT: usize = 32;
pub type TerrainBonuses = [i16; TERRAIN_BONUS_COUNT];

const NO_RESOURCE: i16 = -1;
/// The resource of a kind of terrain whose entry in the table is nought.
const RESOURCE_OF_TERRAIN_WITHOUT_ENTRY: i16 = 6;
/// The one resource that leaves something behind when it is used up.
const RESOURCE_THAT_CAN_BE_DEPLETED: i16 = 12;
const DEPLETED_RESOURCE: i16 = 0;
const DEPLETED_FEATURE: u8 = 0x04;
/// The two flags above a square's kind of terrain that the choice of squares looks at.
const TERRAIN_BYTE_MASK: u8 = 0x3f;

/// What a resource adds to the yield of one kind of goods; -1 marks the three pairs the
/// original gives -1 for.
const BONUSES: [(i16, i16, i16); 14] = [
    (9, 0, 2),
    (1, 0, 2),
    (2, 0, 2),
    (9, 4, 2),
    (8, 4, 3),
    (3, 3, -1),
    (4, 2, -1),
    (5, 1, -1),
    (10, 5, 2),
    (6, 6, 3),
    (13, 6, 2),
    (6, 7, 1),
    (12, 7, 2),
    (7, 8, 3),
];

/// The original's `resource_bonus`: what a bonus resource adds to the yield of a kind of
/// goods, nought for a pair that has no bonus.
pub fn resource_bonus(resource: i16, goods: i16) -> i16 {
    BONUSES
        .iter()
        .find(|(bonus_resource, bonus_goods, _)| {
            (*bonus_resource, *bonus_goods) == (resource, goods)
        })
        .map_or(0, |(_, _, bonus)| *bonus)
}

/// The original's `resource_at`: the bonus resource of a square, or -1. No game record says
/// where the resources are: in each block of four squares by four the game's scenery seed
/// picks two places, differently for forest and for open ground, and the kind of terrain
/// there decides the resource. A tribe's settlement has none. Once depleted, a resource is
/// gone, but for the one that leaves a lesser resource behind.
pub fn resource_at(game: &Game, x: i16, y: i16) -> i16 {
    let can_have_resource = game.scenery_seed != 0
        && map_index_in_range(game.map_size, x, y)
        && is_village(game, x, y) < 0;
    if !can_have_resource || !is_place_picked_in_block(game, x, y) {
        return NO_RESOURCE;
    }
    let resource = match game.terrain_bonuses[terrain_at(game, x, y) as usize] {
        0 => RESOURCE_OF_TERRAIN_WITHOUT_ENTRY,
        resource => resource,
    };
    let is_depleted = feature_get(game, x, y) & DEPLETED_FEATURE != 0;
    match (is_depleted, resource) {
        (false, _) => resource,
        (true, RESOURCE_THAT_CAN_BE_DEPLETED) => DEPLETED_RESOURCE,
        (true, _) => NO_RESOURCE,
    }
}

fn is_place_picked_in_block(game: &Game, x: i16, y: i16) -> bool {
    const BLOCK_SHIFT: u32 = 2;
    const PLACE_IN_BLOCK_MASK: i16 = 3;
    const PLACE_MASK: i16 = 0x0f;
    const SECOND_PLACE_TOGGLE: i16 = 0x0a;
    const WEIGHT_OF_FOREST: i16 = 31;

    let terrain = map_get(game, x, y) & TERRAIN_BYTE_MASK;
    let is_forest = (FIRST_FOREST..ARCTIC).contains(&terrain);
    let first_place = (x >> BLOCK_SHIFT)
        .wrapping_mul(17)
        .wrapping_add(game.scenery_seed)
        .wrapping_add((y >> BLOCK_SHIFT).wrapping_mul(19))
        .wrapping_add(i16::from(is_forest) * WEIGHT_OF_FOREST)
        & PLACE_MASK;
    let place_in_block = ((x & PLACE_IN_BLOCK_MASK) << 2) + (y & PLACE_IN_BLOCK_MASK);
    place_in_block == first_place || place_in_block == first_place ^ SECOND_PLACE_TOGGLE
}

const YIELD_OF_OTHER_TERRAIN: i16 = 0;
const YIELD_OF_SEA_LANE: i16 = 1;
const YIELD_OF_OCEAN: i16 = 2;
const YIELD_OF_OCEAN_WITH_RESOURCE: i16 = 5;

/// The original's `ocean_tile_yield`: what a square of water is worth: a sea lane least,
/// open ocean more, and ocean with a resource most. Land is worth nothing.
pub fn ocean_tile_yield(game: &Game, x: i16, y: i16) -> i16 {
    let terrain = terrain_at(game, x, y);
    if terrain == i16::from(SEA_LANE) {
        return YIELD_OF_SEA_LANE;
    }
    if terrain != i16::from(OCEAN) {
        return YIELD_OF_OTHER_TERRAIN;
    }
    if resource_at(game, x, y) == NO_RESOURCE {
        YIELD_OF_OCEAN
    } else {
        YIELD_OF_OCEAN_WITH_RESOURCE
    }
}
