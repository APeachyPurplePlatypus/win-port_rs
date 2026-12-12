//! Making a new map: the steps that shape land and water before the game starts.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::OCEAN;
use crate::opening_pages::{build_check, OpeningHost};
use crate::plane_buffer::{buffer_get, buffer_put};

/// What the map's steps give [`build_check`]: the player cannot send the pages away.
const PAGES_GO_ON: i16 = 0;
const MARKED: u8 = 1;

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

/// The original's `bloop`: marks a square of the sites plane, and the squares east and
/// south of it where the map goes on that far, an L of three; a square in the first column
/// or row, or past the map, is left unmarked. The opening's pages then turn as they are due.
pub fn bloop(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls, x: i16, y: i16) {
    let size = game.map_size;
    let is_on_the_map = x != 0 && y != 0 && size.width > x && size.height > y;
    if is_on_the_map {
        let sites = &mut game.map.sites;
        buffer_put(sites, size, x, y, MARKED);
        if size.width.wrapping_sub(1) > x {
            buffer_put(sites, size, x.wrapping_add(1), y, MARKED);
        }
        if size.height.wrapping_sub(1) > y {
            buffer_put(sites, size, x, y.wrapping_add(1), MARKED);
        }
    }
    build_check(game, host, controls, PAGES_GO_ON);
}
