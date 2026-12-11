//! What lies around the map square whose picture is being made.
//!
//! The original has two makers of map pictures, one for a single square and one for a
//! region of the map. Each keeps where its square is in the map's planes and what it last
//! found around it; the routines here come in pairs, one for each maker. A third scan, of
//! the coast of a water square, keeps its own place and findings.

use crate::directions::DIRECTION_COUNT;
use crate::game::Game;
use crate::map_planes::{map_loc, position_of_square};
use crate::terrain::terrain_fix_2;

const CORNER_COUNT: usize = 4;

/// What a scan found on the eight squares around a square.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Surroundings {
    pub land_neighbours: u8,
    /// One bit for each direction in which there is land.
    pub land_mask: u8,
    /// For each corner of the square, which of the two sides that meet there and of the
    /// square diagonally across it are land.
    pub corner_bits: [u8; CORNER_COUNT],
    /// The terrain of the last side found to be land. A scan that finds none leaves what
    /// the scan before it found.
    pub terrain: u8,
    pub terrain_class: u8,
}

/// What the scan of a water square's coast keeps: the corners, the terrain and its class,
/// as in [`Surroundings`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Coast {
    pub corner_bits: [u8; CORNER_COUNT],
    pub terrain: u8,
    pub terrain_class: u8,
}

/// Where each maker's square is in the planes of the map, and what each last found
/// around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawnSquares {
    pub tile_terrain_position: usize,
    pub tile_feature_position: usize,
    pub tile_surroundings: Surroundings,
    pub region_terrain_position: usize,
    pub region_feature_position: usize,
    pub region_site_position: usize,
    /// The feature and site bytes of the square the region maker is on.
    pub region_feature: u8,
    pub region_site: u8,
    /// The bit of the site plane that marks a square the viewing nation has seen, or zero
    /// when everything is shown.
    pub region_seen_mask: u8,
    pub region_surroundings: Surroundings,
    pub water_terrain_position: usize,
    pub water_coast: Coast,
}

fn byte_beside(plane: &[u8], position: usize, offset: i32, routine: &str) -> u8 {
    let wanted = position as i64 + i64::from(offset);
    usize::try_from(wanted)
        .ok()
        .and_then(|wanted| plane.get(wanted).copied())
        .unwrap_or_else(|| {
            panic!(
                "{routine} reads byte {wanted} of a map plane that holds {}",
                plane.len()
            )
        })
}

fn directions_holding(game: &Game, plane: &[u8], position: usize, mask: i16, routine: &str) -> u16 {
    let mut directions = 0;
    for direction in 0..DIRECTION_COUNT {
        let rows = i16::from(game.steps.row_steps[direction]).wrapping_mul(game.map_size.width);
        let offset = i32::from(rows) + i32::from(game.steps.column_steps[direction]);
        let neighbour = byte_beside(plane, position, offset, routine);
        if mask & i16::from(neighbour) != 0 {
            directions |= 1 << direction;
        }
    }
    directions
}

/// The original's `neighbor_bits`: for the square the single-square maker is on, one bit for
/// each direction whose neighbour has any of the given feature bits.
pub fn neighbor_bits(game: &Game, mask: i16, _unused: i16) -> u16 {
    let position = game.drawn_squares.tile_feature_position;
    directions_holding(game, &game.map.features, position, mask, "neighbor_bits")
}

/// The original's `neighbor_bits_alt`: for the square the region maker is on, one bit for
/// each direction whose neighbour has any of the given feature bits.
pub fn neighbor_bits_alt(game: &Game, mask: i16, _unused: i16) -> u16 {
    let position = game.drawn_squares.region_feature_position;
    directions_holding(
        game,
        &game.map.features,
        position,
        mask,
        "neighbor_bits_alt",
    )
}

const NORTH_SIDE: i16 = 8;
const SOUTH_SIDE: i16 = 4;
const WEST_SIDE: i16 = 2;
const EAST_SIDE: i16 = 1;

fn sides_where(
    game: &Game,
    plane: &[u8],
    position: usize,
    routine: &str,
    is_wanted: impl Fn(u8) -> bool,
) -> i16 {
    let row = game.map_size.width;
    let sides = [
        (i32::from(row.wrapping_neg()), NORTH_SIDE),
        (i32::from(row), SOUTH_SIDE),
        (-1, WEST_SIDE),
        (1, EAST_SIDE),
    ];
    let mut found = 0;
    for (offset, side) in sides {
        if is_wanted(byte_beside(plane, position, offset, routine)) {
            found += side;
        }
    }
    found
}

/// The original's `orthogonal_neighbor_bits`: for the square the single-square maker is on,
/// the sides whose neighbour has any of the given terrain bits.
pub fn orthogonal_neighbor_bits(game: &Game, mask: i16, _unused: i16) -> i16 {
    let position = game.drawn_squares.tile_terrain_position;
    sides_where(
        game,
        &game.map.terrain,
        position,
        "orthogonal_neighbor_bits",
        |neighbour| mask & i16::from(neighbour) != 0,
    )
}

/// The original's `tile_neighbor_mask`: for the square the region maker is on, the sides
/// whose neighbour has any of the given terrain bits.
pub fn tile_neighbor_mask(game: &Game, mask: i16, _unused: i16) -> i16 {
    let position = game.drawn_squares.region_terrain_position;
    sides_where(
        game,
        &game.map.terrain,
        position,
        "tile_neighbor_mask",
        |neighbour| i16::from(neighbour) & mask != 0,
    )
}

/// The bit of a terrain byte that marks high ground, and the bit that makes high ground
/// mountains and a river a major one.
const RELIEF_MASK: u8 = 0xa0;

/// The original's `tile_neighbor_match`: for the square the single-square maker is on, the
/// sides whose neighbour's high-ground and mountain bits are exactly the given ones.
pub fn tile_neighbor_match(game: &Game, relief: i16, _unused: i16) -> i16 {
    let position = game.drawn_squares.tile_terrain_position;
    sides_where(
        game,
        &game.map.terrain,
        position,
        "tile_neighbor_match",
        |neighbour| i16::from(neighbour & RELIEF_MASK) == relief,
    )
}

/// The original's `tile_neighbor_match_alt`: for the square the region maker is on, the
/// sides whose neighbour's high-ground and mountain bits are exactly the given ones.
pub fn tile_neighbor_match_alt(game: &Game, relief: i16, _unused: i16) -> i16 {
    let position = game.drawn_squares.region_terrain_position;
    sides_where(
        game,
        &game.map.terrain,
        position,
        "tile_neighbor_match_alt",
        |neighbour| i16::from(neighbour & RELIEF_MASK) == relief,
    )
}

/// The original's `tile_neighbor_clear`: for the square the region maker is on, the sides
/// whose neighbour the viewing nation has not seen. When everything is shown there are none,
/// and the neighbours are not looked at.
pub fn tile_neighbor_clear(game: &Game) -> i16 {
    let seen_mask = game.drawn_squares.region_seen_mask;
    if seen_mask == 0 {
        return 0;
    }
    let position = game.drawn_squares.region_site_position;
    sides_where(
        game,
        &game.map.sites,
        position,
        "tile_neighbor_clear",
        |neighbour| neighbour & seen_mask == 0,
    )
}

const TERRAIN_KIND_MASK: u8 = 0x1f;
const KIND_WITHIN_BAND_MASK: u8 = 7;
const FIRST_FOREST: u8 = 8;
/// Kinds from this one on are arctic, water and high ground.
const FIRST_KIND_OUTSIDE_BANDS: u8 = 24;
const DESERT: u8 = 1;
const OCEAN: i8 = 25;
const SEA_LANE: i8 = 26;

/// Scrub forest, the desert's forest, is not drawn with a forest's edge.
fn is_drawn_as_forest(terrain: u8) -> bool {
    let kind = terrain & TERRAIN_KIND_MASK;
    (FIRST_FOREST..FIRST_KIND_OUTSIDE_BANDS).contains(&kind)
        && kind & KIND_WITHIN_BAND_MASK != DESERT
}

/// The original's `neighbor_is_forest_1038_d44f`: whether the square that many bytes from
/// the one the single-square maker is on is drawn as forest.
pub fn neighbor_is_forest_1038_d44f(game: &Game, _unused: i16, bytes_away: i16) -> bool {
    let position = game.drawn_squares.tile_terrain_position;
    is_drawn_as_forest(byte_beside(
        &game.map.terrain,
        position,
        i32::from(bytes_away),
        "neighbor_is_forest_1038_d44f",
    ))
}

/// The original's `neighbor_is_forest_1040_00d5`: whether the square that many bytes from
/// the one the region maker is on is drawn as forest.
pub fn neighbor_is_forest_1040_00d5(game: &Game, _unused: i16, bytes_away: i16) -> bool {
    let position = game.drawn_squares.region_terrain_position;
    is_drawn_as_forest(byte_beside(
        &game.map.terrain,
        position,
        i32::from(bytes_away),
        "neighbor_is_forest_1040_00d5",
    ))
}

const SIDE_BEFORE_CORNER: u8 = 4;
const DIAGONAL_AT_CORNER: u8 = 2;
const SIDE_AFTER_CORNER: u8 = 1;

/// A step's row decides whether the neighbour is a row up or down; how far the step's
/// table says it goes is not used.
fn offset_of_step(game: &Game, column_step: i8, row_step: i8) -> i32 {
    let row = game.map_size.width;
    let rows_up = if row_step < 0 { row.wrapping_neg() } else { 0 };
    let rows_down = if row_step > 0 { row } else { 0 };
    i32::from(column_step) + i32::from(rows_up) + i32::from(rows_down)
}

/// The terrain byte of the square one step from the one the single-square maker is on, read
/// as the scans of the coast read their neighbours.
pub(crate) fn terrain_a_step_from_tile_square(
    game: &Game,
    column_step: i8,
    row_step: i8,
    routine: &str,
) -> u8 {
    byte_beside(
        &game.map.terrain,
        game.drawn_squares.tile_terrain_position,
        offset_of_step(game, column_step, row_step),
        routine,
    )
}

/// The terrain byte of the square one step from the one the region maker is on, read as
/// the scans of the coast read their neighbours.
pub(crate) fn terrain_a_step_from_region_square(
    game: &Game,
    column_step: i8,
    row_step: i8,
    routine: &str,
) -> u8 {
    byte_beside(
        &game.map.terrain,
        game.drawn_squares.region_terrain_position,
        offset_of_step(game, column_step, row_step),
        routine,
    )
}

/// Forests and open land count as the open land of their band.
fn terrain_within_band(terrain: u8) -> u8 {
    let kind = terrain & TERRAIN_KIND_MASK;
    if kind < FIRST_KIND_OUTSIDE_BANDS {
        kind & KIND_WITHIN_BAND_MASK
    } else {
        kind
    }
}

fn class_of_terrain(game: &Game, terrain: u8) -> i8 {
    terrain_fix_2(game.map_mode, i16::from(terrain))
}

fn mark_land(found: &mut Surroundings, direction: usize, terrain: u8) {
    found.land_mask |= 1 << direction;
    found.land_neighbours += 1;
    let is_diagonal = direction % 2 == 1;
    if is_diagonal {
        let corner = ((direction + 1) % DIRECTION_COUNT) / 2;
        found.corner_bits[corner] |= DIAGONAL_AT_CORNER;
        return;
    }
    found.terrain = terrain;
    let corner = direction / 2;
    found.corner_bits[corner] |= SIDE_BEFORE_CORNER;
    found.corner_bits[(corner + 1) % CORNER_COUNT] |= SIDE_AFTER_CORNER;
}

fn surroundings_of(
    game: &Game,
    position: usize,
    terrain_found_before: u8,
    routine: &str,
) -> Surroundings {
    let mut found = Surroundings {
        terrain: terrain_found_before,
        ..Surroundings::default()
    };
    for direction in 0..DIRECTION_COUNT {
        let offset = offset_of_step(
            game,
            game.steps.column_steps[direction],
            game.steps.row_steps[direction],
        );
        let neighbour = byte_beside(&game.map.terrain, position, offset, routine);
        let terrain = terrain_within_band(neighbour);
        let class = class_of_terrain(game, terrain);
        if class != OCEAN && class != SEA_LANE {
            mark_land(&mut found, direction, terrain);
        }
    }
    found.terrain_class = class_of_terrain(game, found.terrain) as u8;
    found
}

/// The original's `neighbor_terrain_scan_1038_d520`: notes which of the eight squares around
/// the one the single-square maker is on are land, and answers how many.
pub fn neighbor_terrain_scan_1038_d520(game: &mut Game) -> i16 {
    let found = surroundings_of(
        game,
        game.drawn_squares.tile_terrain_position,
        game.drawn_squares.tile_surroundings.terrain,
        "neighbor_terrain_scan_1038_d520",
    );
    game.drawn_squares.tile_surroundings = found;
    i16::from(found.land_neighbours)
}

/// The original's `neighbor_terrain_scan_1040_02cc`: notes which of the eight squares around
/// the one the region maker is on are land, and answers how many.
pub fn neighbor_terrain_scan_1040_02cc(game: &mut Game) -> i16 {
    let found = surroundings_of(
        game,
        game.drawn_squares.region_terrain_position,
        game.drawn_squares.region_surroundings.terrain,
        "neighbor_terrain_scan_1040_02cc",
    );
    game.drawn_squares.region_surroundings = found;
    i16::from(found.land_neighbours)
}

fn sides_drawn_as_forest(game: &Game, is_forest: impl Fn(&Game, i16) -> bool) -> i16 {
    let row = game.map_size.width;
    let sides = [
        (row.wrapping_neg(), NORTH_SIDE),
        (row, SOUTH_SIDE),
        (-1, WEST_SIDE),
        (1, EAST_SIDE),
    ];
    let mut found = 0;
    for (bytes_away, side) in sides {
        if is_forest(game, bytes_away) {
            found += side;
        }
    }
    found
}

/// The original's `neighbor_mask_1038_d4b9`: for the square the single-square maker is on,
/// the sides whose neighbour is drawn as forest.
pub fn neighbor_mask_1038_d4b9(game: &Game, passed_on: i16, _unused: i16) -> i16 {
    sides_drawn_as_forest(game, |game, bytes_away| {
        neighbor_is_forest_1038_d44f(game, passed_on, bytes_away)
    })
}

/// The original's `neighbor_mask_1040_013f`: for the square the region maker is on, the
/// sides whose neighbour is drawn as forest.
pub fn neighbor_mask_1040_013f(game: &Game, passed_on: i16, _unused: i16) -> i16 {
    sides_drawn_as_forest(game, |game, bytes_away| {
        neighbor_is_forest_1040_00d5(game, passed_on, bytes_away)
    })
}

/// The original's `ScanOceanDither`: notes the coast of the water square the scan is on:
/// which corners land touches, and the terrain of the last side that is land. Answers how
/// many of the eight squares around it are land.
pub fn scan_ocean_dither(game: &mut Game) -> i16 {
    let found = surroundings_of(
        game,
        game.drawn_squares.water_terrain_position,
        game.drawn_squares.water_coast.terrain,
        "ScanOceanDither",
    );
    game.drawn_squares.water_coast = Coast {
        corner_bits: found.corner_bits,
        terrain: found.terrain,
        terrain_class: found.terrain_class,
    };
    i16::from(found.land_neighbours)
}

const NO_TERRAIN_DRAWN: i8 = -1;

/// The original's `ScanOcean`: the terrain a square is drawn as. Water with no land around
/// it is drawn as no terrain; water with land around it as the land the scan of its coast
/// found last; and land as itself. Forest and open land of a band are drawn alike.
pub fn scan_ocean(game: &mut Game, x: i16, y: i16) -> i8 {
    let terrain = *map_loc(game, x, y);
    let class = class_of_terrain(game, terrain);
    let squares = &mut game.drawn_squares;
    squares.water_terrain_position = usize::from(position_of_square(game.map_size, x, y));
    squares.water_coast.terrain = terrain;
    squares.water_coast.terrain_class = class as u8;
    // BUG(1995) B71: for land the original tests a local it never set; the port takes it
    // as nought.
    let is_water = class == OCEAN || class == SEA_LANE;
    if is_water && scan_ocean_dither(game) == 0 {
        return NO_TERRAIN_DRAWN;
    }
    terrain_within_band(game.drawn_squares.water_coast.terrain_class) as i8
}
