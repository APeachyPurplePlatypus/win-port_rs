//! The map itself: four planes that each hold one byte for every square.
//!
//! A plane is laid out row after row, so a square's byte is `x + y * width` bytes from the
//! plane's start. The original does that sum on a 16-bit pointer and several of its routines
//! do not ask whether the square is on the map, so a square off the map can name a byte that
//! belongs to another square of the same plane.

use crate::arithmetic::xy_dist;
use crate::map::{map_index_in_range, MapSize};

/// The value the plane readers give for a square they will not look up.
const NOTHING_THERE: u8 = 0;

/// The only rows `feature_get` looks up are those of the standard map, whatever the size of
/// the map in play.
const FEATURE_ROWS_READ: std::ops::Range<i16> = 0..72;

/// The four planes of the map. Each holds as many bytes as the map had squares when the
/// planes were made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapPlanes {
    /// What the original's `map_loc` and `map_get` address.
    pub terrain: Vec<u8>,
    /// What the original's `feature_loc` and `feature_get` address.
    pub features: Vec<u8>,
    /// What the original's `continent_loc` addresses.
    pub continents: Vec<u8>,
    /// What the original's `site_loc` and `site_get` address.
    pub sites: Vec<u8>,
}

impl MapPlanes {
    /// The planes before a map is made: no squares at all.
    pub fn empty() -> MapPlanes {
        MapPlanes::with_square_count(0)
    }

    /// Zeroed planes with one byte for each square of a map of this size.
    ///
    /// Panics when the size is negative or the map has more squares than a 16-bit count can
    /// hold: the original counts them in 16 bits, and what it allocates then is not ported.
    pub fn for_map(map_size: MapSize) -> MapPlanes {
        let is_size_usable = map_size.width >= 0 && map_size.height >= 0;
        let square_count = map_size.width.checked_mul(map_size.height);
        match square_count {
            Some(square_count) if is_size_usable => {
                MapPlanes::with_square_count(square_count as usize)
            }
            _ => panic!(
                "map planes cannot be made for a map {} squares wide and {} high",
                map_size.width, map_size.height
            ),
        }
    }

    fn with_square_count(square_count: usize) -> MapPlanes {
        MapPlanes {
            terrain: vec![0; square_count],
            features: vec![0; square_count],
            continents: vec![0; square_count],
            sites: vec![0; square_count],
        }
    }
}

/// Where the byte of square (`x`, `y`) is in `plane`, as the original's pointer arithmetic
/// finds it: `x`, then `y * width`, added to a 16-bit offset that keeps only its low 16 bits.
///
/// Panics, naming `reader`, when that is outside the plane: the original would use whatever
/// lies beside the plane there, and no routine has been shown to do so.
fn square_position(plane: &[u8], map_width: i16, x: i16, y: i16, reader: &str) -> usize {
    let row_start = y.wrapping_mul(map_width) as u16;
    let position = usize::from((x as u16).wrapping_add(row_start));
    assert!(
        position < plane.len(),
        "{reader} addresses byte {position} of a plane that holds {} (square {x}, {y} of a map \
         {map_width} wide)",
        plane.len()
    );
    position
}

/// The original's `map_loc`: where square (`x`, `y`) is in the terrain plane. The square is
/// not checked against the map.
pub fn map_loc(planes: &MapPlanes, map_size: MapSize, x: i16, y: i16) -> usize {
    square_position(&planes.terrain, map_size.width, x, y, "map_loc")
}

/// The original's `map_get`: the terrain byte of square (`x`, `y`), or zero for a square
/// that is not on the map.
pub fn map_get(planes: &MapPlanes, map_size: MapSize, x: i16, y: i16) -> u8 {
    if !map_index_in_range(map_size, x, y) {
        return NOTHING_THERE;
    }
    planes.terrain[square_position(&planes.terrain, map_size.width, x, y, "map_get")]
}

/// The original's `feature_loc`: where square (`x`, `y`) is in the feature plane. The square
/// is not checked against the map.
pub fn feature_loc(planes: &MapPlanes, map_size: MapSize, x: i16, y: i16) -> usize {
    square_position(&planes.features, map_size.width, x, y, "feature_loc")
}

/// The original's `feature_get`: the feature byte of square (`x`, `y`), or zero for a row
/// outside the standard map's 72.
pub fn feature_get(planes: &MapPlanes, map_size: MapSize, x: i16, y: i16) -> u8 {
    // BUG(1995) B70: only the row is tested, and against the standard map's 72 rows, not the
    // map's height; a column off the map reads a square of a neighbouring row.
    if !FEATURE_ROWS_READ.contains(&y) {
        return NOTHING_THERE;
    }
    planes.features[square_position(&planes.features, map_size.width, x, y, "feature_get")]
}

/// The original's `continent_loc`: where square (`x`, `y`) is in the continent plane. The
/// square is not checked against the map.
pub fn continent_loc(planes: &MapPlanes, map_size: MapSize, x: i16, y: i16) -> usize {
    square_position(&planes.continents, map_size.width, x, y, "continent_loc")
}

/// The original's `site_loc`: where square (`x`, `y`) is in the site plane. The square is
/// not checked against the map.
pub fn site_loc(planes: &MapPlanes, map_size: MapSize, x: i16, y: i16) -> usize {
    square_position(&planes.sites, map_size.width, x, y, "site_loc")
}

/// The original's `site_get`: the site byte of square (`x`, `y`), or zero for a square that
/// is not on the map.
pub fn site_get(planes: &MapPlanes, map_size: MapSize, x: i16, y: i16) -> u8 {
    if !map_index_in_range(map_size, x, y) {
        return NOTHING_THERE;
    }
    planes.sites[square_position(&planes.sites, map_size.width, x, y, "site_get")]
}

/// The original's `map_dist`: how far square (`x1`, `y1`) is from square (`x2`, `y2`), a
/// diagonal step counting as one and a half. The offsets between them are 16-bit differences.
pub fn map_dist(x1: i16, y1: i16, x2: i16, y2: i16) -> i16 {
    xy_dist(x1.wrapping_sub(x2), y1.wrapping_sub(y2))
}
