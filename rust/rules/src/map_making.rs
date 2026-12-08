//! Making a new map: the steps that shape land and water before the game starts.

use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::OCEAN;
use crate::plane_buffer::{buffer_get, buffer_put};

const WATER_WAS_MADE: i16 = 1;
const NOTHING_CHANGED: i16 = 0;

/// The original's `ocean`: makes a square inside the map's border water and says that it
/// did, unless one of the four squares at its corners is water already. New water so
/// never meets old water only at a corner.
pub fn ocean(game: &mut Game, x: i16, y: i16) -> i16 {
    if !on_map(game.map_size, x, y) {
        return NOTHING_CHANGED;
    }
    let west = x.wrapping_sub(1);
    let east = x.wrapping_add(1);
    let north = y.wrapping_sub(1);
    let south = y.wrapping_add(1);
    let corners = [(west, north), (west, south), (east, north), (east, south)];
    let terrain = &mut game.map.terrain;
    for (corner_x, corner_y) in corners {
        if buffer_get(terrain, game.map_size, corner_x, corner_y) == OCEAN {
            return NOTHING_CHANGED;
        }
    }
    buffer_put(terrain, game.map_size, x, y, OCEAN);
    WATER_WAS_MADE
}
