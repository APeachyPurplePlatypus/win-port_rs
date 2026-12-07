//! Whether a unit can get to a colony.

use crate::current::set_colony;
use crate::directions::water_access;
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::continent_at;
use crate::unit_facts::is_ship;

/// The colony number that stands for "no colony".
pub const NO_COLONY: i16 = 999;
const ROW_OF_HIGH_SEAS: i16 = 1;
const COLUMNS_FROM_EDGE_TO_HIGH_SEAS: i16 = 2;

/// The original's `valid_port`: whether a unit can get to a colony of the nation on turn.
/// A ship can when the water it is in is the water beside the colony, any other unit when
/// it stands on the colony's body of land. With no colony, 999, a ship always can and any
/// other unit is measured against the colony that was current; with no unit, a negative
/// number, the colony only has to be the nation's. The colony becomes current.
pub fn valid_port(game: &mut Game, colony: i16, unit_index: i16) -> bool {
    let is_colony_given = colony != NO_COLONY;
    if is_colony_given {
        set_colony(game, colony);
        let owner = game.colonies[game.current.colony_record].nation();
        if owner != game.header.turn_nation() as u8 {
            return false;
        }
    }
    if unit_index < 0 {
        return true;
    }
    let unit = game.units.records[unit_index as usize];
    let (unit_x, unit_y) = (i16::from(unit.x()), i16::from(unit.y()));
    let current_colony = game.colonies[game.current.colony_record];
    let (colony_x, colony_y) = (i16::from(current_colony.x()), i16::from(current_colony.y()));
    if !is_ship(unit.kind()) {
        return continent_at(game, colony_x, colony_y) == continent_at(game, unit_x, unit_y);
    }
    let water_of_ship = water_a_ship_is_in(game, unit_x, unit_y);
    if !is_colony_given {
        return true;
    }
    water_access(game, colony_x, colony_y)
        && continent_at(game, game.ocean_x, game.ocean_y) == water_of_ship
}

/// The body of water a ship at a square is in: the high seas off the map, the water beside
/// its square on it, and the square's own region when no water is beside it.
fn water_a_ship_is_in(game: &mut Game, x: i16, y: i16) -> u8 {
    if !on_map(game.map_size, x, y) {
        let high_seas_column = game
            .map_size
            .width
            .wrapping_sub(COLUMNS_FROM_EDGE_TO_HIGH_SEAS);
        return continent_at(game, high_seas_column, ROW_OF_HIGH_SEAS);
    }
    if !water_access(game, x, y) {
        return continent_at(game, x, y);
    }
    continent_at(game, game.ocean_x, game.ocean_y)
}
