//! The map itself: four planes of one byte for each square.
//!
//! The original keeps each plane in a block of memory it locks on first use; here the planes
//! are always at hand, and locking is left to whoever holds the memory.

use crate::game::Game;
use crate::map::{map_index_in_range, on_map, MapSize};
use crate::terrain::terrain_type;

/// The four planes, each holding one byte for every square, row after row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapPlanes {
    /// What kind of terrain each square is.
    pub terrain: Vec<u8>,
    /// What has been found or built on each square, one bit each.
    pub features: Vec<u8>,
    /// Which body of land or water each square belongs to, in the low four bits.
    pub continents: Vec<u8>,
    pub sites: Vec<u8>,
}

impl MapPlanes {
    /// No map: every plane is empty, as before the original allocates them.
    pub fn empty() -> MapPlanes {
        MapPlanes::with_byte_count(0)
    }

    /// Four zeroed planes of `byte_count` bytes each.
    pub fn with_byte_count(byte_count: usize) -> MapPlanes {
        MapPlanes {
            terrain: vec![0; byte_count],
            features: vec![0; byte_count],
            continents: vec![0; byte_count],
            sites: vec![0; byte_count],
        }
    }
}

/// The original stops looking at this row whatever the map's height is.
const ROWS_FEATURE_GET_ALLOWS: i16 = 72;
const REGION_MASK: u8 = 0x0f;
const OWNER_SHIFT: u32 = 4;
const OWNER_FOR_NOBODY: u8 = 15;
const NOBODY: i8 = -1;
const NO_REGION: i16 = -1;

const TERRAIN_KIND_MASK: u8 = 0x1f;
const OCEAN: u8 = 25;
const SEA_LANE: u8 = 26;

/// Where a square's byte is in a plane. The original adds the column and the row's start to
/// a 16-bit pointer without checking either, so the place is whatever those sums wrap to.
fn position_of_square(map_size: MapSize, x: i16, y: i16) -> u16 {
    let row_start = y.wrapping_mul(map_size.width);
    (x as u16).wrapping_add(row_start as u16)
}

fn square_byte(plane: &[u8], map_size: MapSize, x: i16, y: i16, routine: &str) -> u8 {
    let position = usize::from(position_of_square(map_size, x, y));
    assert!(
        position < plane.len(),
        "{routine} reads byte {position} of a map plane that holds {}",
        plane.len()
    );
    plane[position]
}

fn square_byte_mut<'plane>(
    plane: &'plane mut [u8],
    map_size: MapSize,
    x: i16,
    y: i16,
    routine: &str,
) -> &'plane mut u8 {
    let position = usize::from(position_of_square(map_size, x, y));
    assert!(
        position < plane.len(),
        "{routine} points at byte {position} of a map plane that holds {}",
        plane.len()
    );
    &mut plane[position]
}

/// The original's `map_get`: a square's terrain byte, or zero for a square off the map.
pub fn map_get(game: &Game, x: i16, y: i16) -> u8 {
    if !map_index_in_range(game.map_size, x, y) {
        return 0;
    }
    square_byte(&game.map.terrain, game.map_size, x, y, "map_get")
}

/// The original's `map_loc`: a square's terrain byte, to be changed. The square is not
/// checked.
pub fn map_loc(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    square_byte_mut(&mut game.map.terrain, game.map_size, x, y, "map_loc")
}

/// The original's `feature_get`: a square's feature byte, or zero for a row before the
/// first or past the seventy-second. The column and the map's own height are not checked.
pub fn feature_get(game: &Game, x: i16, y: i16) -> u8 {
    if !(0..ROWS_FEATURE_GET_ALLOWS).contains(&y) {
        return 0;
    }
    square_byte(&game.map.features, game.map_size, x, y, "feature_get")
}

/// The original's `feature_loc`: a square's feature byte, to be changed. The square is not
/// checked.
pub fn feature_loc(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    square_byte_mut(&mut game.map.features, game.map_size, x, y, "feature_loc")
}

/// The original's `feature_set`: sets the given bits of a square's feature byte, or clears
/// them. A square off the map is left alone.
pub fn feature_set(game: &mut Game, x: i16, y: i16, bits: i16, is_set: bool) {
    if !map_index_in_range(game.map_size, x, y) {
        return;
    }
    let features = feature_loc(game, x, y);
    if is_set {
        *features |= bits as u8;
    } else {
        *features &= !(bits as u8);
    }
}

/// The original's `map_plane1_test_bits`: whether a square inside the map's border has any
/// of the given bits of its feature byte set.
pub fn map_plane1_test_bits(game: &Game, x: i16, y: i16, bits: u8) -> bool {
    on_map(game.map_size, x, y) && feature_get(game, x, y) & bits != 0
}

/// The original's `continent_get`: a square's continent byte, or zero for a square off the
/// map.
pub fn continent_get(game: &Game, x: i16, y: i16) -> u8 {
    if !map_index_in_range(game.map_size, x, y) {
        return 0;
    }
    square_byte(&game.map.continents, game.map_size, x, y, "continent_get")
}

/// The original's `continent_loc`: a square's continent byte, to be changed. The square is
/// not checked.
pub fn continent_loc(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    square_byte_mut(
        &mut game.map.continents,
        game.map_size,
        x,
        y,
        "continent_loc",
    )
}

/// The original's `continent_at`: the number of the body of land or water a square belongs
/// to, zero for a square off the map.
pub fn continent_at(game: &Game, x: i16, y: i16) -> u8 {
    continent_get(game, x, y) & REGION_MASK
}

/// The original's `square_region_set`: records which body of land or water a square
/// belongs to, keeping the rest of its continent byte. A square off the map is left alone.
pub fn square_region_set(game: &mut Game, x: i16, y: i16, region: i16) {
    if !map_index_in_range(game.map_size, x, y) {
        return;
    }
    let continent = continent_loc(game, x, y);
    *continent = (*continent & !REGION_MASK) | (region as u8 & REGION_MASK);
}

/// The original's `site_get`: a square's site byte, or zero for a square off the map.
pub fn site_get(game: &Game, x: i16, y: i16) -> u8 {
    if !map_index_in_range(game.map_size, x, y) {
        return 0;
    }
    square_byte(&game.map.sites, game.map_size, x, y, "site_get")
}

/// The original's `site_loc`: a square's site byte, to be changed. The square is not
/// checked.
pub fn site_loc(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    square_byte_mut(&mut game.map.sites, game.map_size, x, y, "site_loc")
}

/// The original's `site_routine`: does nothing. The 1995 program keeps it only as an entry
/// of its cheat menu.
pub fn site_routine() {}

/// The original's `terrain_is_ocean`: whether a square inside the map's border is open
/// water, ocean or sea lane.
pub fn terrain_is_ocean(game: &Game, x: i16, y: i16) -> bool {
    if !on_map(game.map_size, x, y) {
        return false;
    }
    let terrain_kind = map_get(game, x, y) & TERRAIN_KIND_MASK;
    terrain_kind == OCEAN || terrain_kind == SEA_LANE
}

/// The original's `land_region_at`: the number of the body of land a square belongs to, or
/// -1 for water, for the map's border and for a square off the map.
pub fn land_region_at(game: &Game, x: i16, y: i16) -> i16 {
    let is_land_inside_border = on_map(game.map_size, x, y) && !terrain_is_ocean(game, x, y);
    if !is_land_inside_border {
        return NO_REGION;
    }
    i16::from(continent_at(game, x, y))
}

/// The original's `terrain_at`: the kind of terrain on a square, with hills and mountains
/// given their own numbers. The map's border and everything off the map count as ocean.
pub fn terrain_at(game: &Game, x: i16, y: i16) -> i16 {
    if !on_map(game.map_size, x, y) {
        return i16::from(OCEAN);
    }
    terrain_type(i16::from(map_get(game, x, y)))
}

/// The original's `owner_of`: the nation that holds a square, or -1 when nobody does. A
/// square off the map is held by the first nation, because its continent byte reads as zero.
pub fn owner_of(game: &Game, x: i16, y: i16) -> i8 {
    let owner = continent_get(game, x, y) >> OWNER_SHIFT;
    if owner == OWNER_FOR_NOBODY {
        return NOBODY;
    }
    owner as i8
}
