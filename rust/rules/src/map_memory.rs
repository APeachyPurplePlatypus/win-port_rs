//! The memory the map's four planes are kept in.
//!
//! The original asks Windows for a block for each plane and locks it in place before use.
//! The port holds the planes itself, as it holds its heaps: asking for them always
//! succeeds, and they are always at hand, so locking or unlocking a plane changes nothing.

use crate::game::Game;
use crate::map_planes::MapPlanes;

/// What `allocate_map_memory` answers when every plane was given its block.
const PLANES_GIVEN: i16 = 0;
/// The bytes each plane takes on the big map, whatever the map's size says.
const BIG_MAP_BYTES: u32 = 12_000;
const VIEW_PIXEL_WIDTH: i16 = 480;
const VIEW_PIXEL_HEIGHT: i16 = 384;
/// The largest plane the port makes: more than a 16-bit count of squares can ask for.
const LARGEST_PLANE_BYTES: u32 = 0x1_0000;

/// The original's `allocate_map_memory`: sets how many bytes each map plane takes (one a
/// square, or a fixed number on the big map), sets the size of the map's view, and gives
/// the four planes new blocks of zeros.
///
/// Panics where a negative count of squares asks for planes larger than any map's: the
/// original would ask Windows for more than four gigabytes and be refused.
pub fn allocate_map_memory(game: &mut Game, big: i16) -> i16 {
    let squares = game.map_size.width.wrapping_mul(game.map_size.height);
    game.map_bytes = i32::from(squares) as u32;
    if big != 0 {
        game.map_bytes = BIG_MAP_BYTES;
    }
    game.view_pixel_width = VIEW_PIXEL_WIDTH;
    game.view_pixel_height = VIEW_PIXEL_HEIGHT;
    assert!(
        game.map_bytes <= LARGEST_PLANE_BYTES,
        "allocate_map_memory asks for map planes of {} bytes",
        game.map_bytes
    );
    game.map = MapPlanes::with_byte_count(game.map_bytes as usize);
    PLANES_GIVEN
}

/// The original's `map_plane0_lock`: locks the terrain plane in place.
pub fn map_plane0_lock() {}

/// The original's `map_plane1_lock`: locks the features plane in place.
pub fn map_plane1_lock() {}

/// The original's `map_plane2_lock`: locks the continents plane in place.
pub fn map_plane2_lock() {}

/// The original's `map_plane3_lock`: locks the sites plane in place.
pub fn map_plane3_lock() {}

/// The original's `map_plane3_unlock`: unlocks the sites plane.
pub fn map_plane3_unlock() {}

/// The original's `map_free`: unlocks the terrain plane.
pub fn map_free() {}

/// The original's `feature_free`: unlocks the features plane.
pub fn feature_free() {}

/// The original's `continent_free`: unlocks the continents plane.
pub fn continent_free() {}
