//! The colony or native settlement nearest to a square.

use crate::arithmetic::xy_dist;
use crate::current::{set_colony, set_village};
use crate::game::Game;
use crate::map_planes::{is_village, land_region_at};

const NOTHING_FOUND: i16 = -1;
/// Farther than any two squares of the map are apart.
const DISTANCE_WHEN_NOTHING_FOUND: i16 = 9999;
/// Asks [`find_close_colony`] for ports on the square's own body of land.
pub const PORTS_ON_SAME_LAND: i16 = -2;

/// The nearest place found so far. Of two equally near, the later one in its table wins.
struct Nearest {
    index: i16,
    distance: i16,
}

impl Nearest {
    const NOTHING: Nearest = Nearest {
        index: NOTHING_FOUND,
        distance: DISTANCE_WHEN_NOTHING_FOUND,
    };

    fn consider(&mut self, index: i16, distance: i16) {
        if distance <= self.distance {
            self.index = index;
            self.distance = distance;
        }
    }
}

fn distance_between(x: i16, y: i16, place_x: u8, place_y: u8) -> i16 {
    xy_dist(
        x.wrapping_sub(i16::from(place_x)),
        y.wrapping_sub(i16::from(place_y)),
    )
}

/// Whether a place passes the two filters both searches share: a nation that is not
/// negative must own it, and a body of land that is not negative must hold it.
fn is_wanted(game: &Game, owner: u8, place_x: u8, place_y: u8, nation: i16, land: i16) -> bool {
    let is_of_wanted_nation = nation < 0 || owner == nation as u8;
    let is_on_wanted_land =
        land < 0 || land_region_at(game, i16::from(place_x), i16::from(place_y)) == land;
    is_of_wanted_nation && is_on_wanted_land
}

/// The original's `find_close_colony`: the colony nearest to a square, or -1. A nation that
/// is not negative limits the search to its colonies, and a body of land that is not
/// negative to colonies on it; [`PORTS_ON_SAME_LAND`] in its place limits the search to
/// ports on the square's own body of land, or to every port when the square is on none.
/// The distance found is noted, and the colony is made current, even when none was found.
pub fn find_close_colony(game: &mut Game, x: i16, y: i16, nation: i16, land: i16) -> i16 {
    let only_ports = land == PORTS_ON_SAME_LAND;
    let wanted_land = if only_ports {
        land_region_at(game, x, y)
    } else {
        land
    };

    let mut nearest = Nearest::NOTHING;
    for colony_index in 0..game.header.colony_count() {
        let colony = game.colonies[colony_index as usize];
        let is_candidate = is_wanted(
            game,
            colony.nation(),
            colony.x(),
            colony.y(),
            nation,
            wanted_land,
        ) && (!only_ports || colony.is_port());
        if is_candidate {
            nearest.consider(colony_index, distance_between(x, y, colony.x(), colony.y()));
        }
    }
    game.nearest_distance = nearest.distance;
    set_colony(game, nearest.index);
    nearest.index
}

/// The original's `find_close_village`: the native settlement nearest to a square, or -1,
/// limited to a nation and to a body of land as in [`find_close_colony`]. The distance found
/// is noted, and a settlement that was found is made current.
pub fn find_close_village(game: &mut Game, x: i16, y: i16, nation: i16, land: i16) -> i16 {
    let mut nearest = Nearest::NOTHING;
    for settlement_index in 0..game.header.settlement_count() {
        let settlement = game.settlements[settlement_index as usize];
        let (place_x, place_y) = (settlement.x(), settlement.y());
        if is_wanted(game, settlement.owner(), place_x, place_y, nation, land) {
            nearest.consider(settlement_index, distance_between(x, y, place_x, place_y));
        }
    }
    game.nearest_distance = nearest.distance;
    if nearest.index >= 0 {
        set_village(game, nearest.index);
    }
    nearest.index
}

/// The original's `find_village`: the first native settlement recorded on a square that the
/// map marks as a tribe's, or -1.
pub fn find_village(game: &Game, x: i16, y: i16) -> i16 {
    if is_village(game, x, y) < 0 {
        return NOTHING_FOUND;
    }
    (0..game.header.settlement_count())
        .find(|settlement_index| {
            let settlement = game.settlements[*settlement_index as usize];
            settlement.x() == x as u8 && settlement.y() == y as u8
        })
        .unwrap_or(NOTHING_FOUND)
}
