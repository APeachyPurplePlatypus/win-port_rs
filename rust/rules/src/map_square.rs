//! Drawing one square of the main map from what its planes say is there.

use crate::directions::SIDE_COUNT;
use crate::drawn_square::{
    neighbor_bits_alt, neighbor_mask_1040_013f, neighbor_terrain_scan_1040_02cc,
    terrain_a_step_from_region_square, tile_neighbor_mask, tile_neighbor_match_alt,
};
use crate::game::Game;
use crate::host::Drawing;
use crate::map_pictures::{
    draw_neighbor_sprite, draw_terrain_picture_unmoved, draw_terrain_sprite,
    draw_tile_with_overlays,
};
use crate::map_planes::lost_city_at;
use crate::resources::resource_at;
use crate::terrain::terrain_fix_2;

const ROUTINE: &str = "map_draw_square";

pub(crate) const HIGH_GROUND: u8 = 0x20;
pub(crate) const RIVER: u8 = 0x40;
/// With high ground, mountains rather than hills; with a river, a major river.
pub(crate) const MOUNTAINS_OR_MAJOR_RIVER: u8 = 0x80;
pub(crate) const RIVER_BITS: u8 = RIVER | MOUNTAINS_OR_MAJOR_RIVER;
pub(crate) const RELIEF_BITS: u8 = HIGH_GROUND | MOUNTAINS_OR_MAJOR_RIVER;

pub(crate) const PLOWED: u8 = 0x40;
pub(crate) const SETTLEMENT_OR_ROAD: i16 = 0x0a;

const FIRST_FOREST: u8 = 8;
pub(crate) const ARCTIC: u8 = 24;
const OCEAN: u8 = 25;
const SEA_LANE: u8 = 26;
pub(crate) const DESERT: u8 = 1;
pub(crate) const KIND_WITHIN_BAND_MASK: u8 = 7;

/// The map mode that shows resources, rumours and roads.
pub(crate) const MAP_MODE_SHOWING_EVERYTHING: i16 = 0;
pub(crate) const NO_RESOURCE: i16 = -1;

const FOG_PICTURE: usize = 149;
pub(crate) const SCRUB_FOREST_GROUND: u8 = 0x11;
pub(crate) const FIRST_FOREST_EDGE_PICTURE: i16 = 0x41;
pub(crate) const PLOWED_PICTURE: u8 = 0x96;
pub(crate) const FIRST_MOUNTAINS_PICTURE: i16 = 0x21;
pub(crate) const FIRST_HILLS_PICTURE: i16 = 0x31;
pub(crate) const FIRST_MAJOR_RIVER_PICTURE: i16 = 0x01;
pub(crate) const FIRST_MINOR_RIVER_PICTURE: i16 = 0x11;
pub(crate) const FIRST_RESOURCE_PICTURE: i16 = 0x5a;
pub(crate) const LOST_CITY_PICTURE: u8 = 0x68;
pub(crate) const LONE_ROAD_PICTURE: u8 = 0x51;
pub(crate) const FIRST_ROAD_PICTURE: u8 = 0x52;
pub(crate) const ROAD_DIRECTIONS: u8 = 8;
pub(crate) const FIRST_SHORE_CORNER_PICTURE: i16 = 0x6d;
pub(crate) const FIRST_STRAIGHT_SHORE_PICTURE: u8 = 0x97;
pub(crate) const FIRST_MAJOR_RIVER_MOUTH_PICTURE: u8 = 0x8d;
pub(crate) const FIRST_MINOR_RIVER_MOUTH_PICTURE: u8 = 0x91;

/// For each straight piece of shore, which directions of land it looks at and which of
/// them must be land. No two can fit the same coast.
pub(crate) const STRAIGHT_SHORES: [(u8, u8); 4] =
    [(0xdd, 0xc1), (0x77, 0x07), (0x77, 0x70), (0xdd, 0x1c)];

/// The original's `map_draw_square`: draws the map square the region maker is on, from its
/// terrain, features and site, onto the map's drawing port. A square the viewing nation has
/// not seen, or one on the map's border, is drawn as fog alone.
pub fn map_draw_square(game: &mut Game, host: &mut impl Drawing, is_on_border: bool) {
    let terrain = note_the_square(game);
    if is_on_border || is_unseen(game) {
        draw_terrain_picture_unmoved(game, host, FOG_PICTURE, ROUTINE);
        return;
    }
    let water = water_kind(game.drawn_squares.region_surroundings.terrain_class);
    let is_water = water.is_some();
    let is_coast = is_water && neighbor_terrain_scan_1040_02cc(game) != 0;
    if let (Some(water), false) = (water, is_coast) {
        draw_tile_with_overlays(game, host, water);
        draw_resource(game, host);
        draw_neighbor_sprite(game, host);
        return;
    }
    draw_ground(game, host);
    if game.drawn_squares.region_feature & PLOWED != 0 {
        draw_terrain_sprite(game, host, PLOWED_PICTURE);
    }
    if !is_water {
        draw_relief(game, host, terrain);
        draw_river(game, host, terrain);
    }
    let shows_everything = game.map_mode == MAP_MODE_SHOWING_EVERYTHING;
    if shows_everything {
        draw_resource(game, host);
        draw_lost_city(game, host);
    }
    let has_road = i16::from(game.drawn_squares.region_feature) & SETTLEMENT_OR_ROAD != 0;
    if has_road && !is_water && shows_everything {
        draw_roads(game, host);
    }
    if is_water {
        draw_shore(game, host);
        draw_river_mouths(game, host, terrain & RIVER_BITS);
        draw_resource(game, host);
    }
    draw_neighbor_sprite(game, host);
}

/// Keeps the square's three plane bytes and the class of its terrain where the scans of
/// its surroundings look, and answers its terrain byte.
fn note_the_square(game: &mut Game) -> u8 {
    let squares = &game.drawn_squares;
    let feature = plane_byte(&game.map.features, squares.region_feature_position);
    let terrain = plane_byte(&game.map.terrain, squares.region_terrain_position);
    let site = plane_byte(&game.map.sites, squares.region_site_position);
    let class = terrain_fix_2(game.map_mode, i16::from(terrain)) as u8;
    let squares = &mut game.drawn_squares;
    squares.region_feature = feature;
    squares.region_site = site;
    squares.region_surroundings.terrain = terrain;
    squares.region_surroundings.terrain_class = class;
    terrain
}

fn plane_byte(plane: &[u8], position: usize) -> u8 {
    *plane.get(position).unwrap_or_else(|| {
        panic!(
            "{ROUTINE} reads byte {position} of a map plane that holds {}",
            plane.len()
        )
    })
}

fn is_unseen(game: &Game) -> bool {
    let seen_mask = game.drawn_squares.region_seen_mask;
    seen_mask != 0 && game.drawn_squares.region_site & seen_mask == 0
}

pub(crate) fn water_kind(class: u8) -> Option<u8> {
    [OCEAN, SEA_LANE].contains(&class).then_some(class)
}

pub(crate) fn is_forest(class: u8) -> bool {
    (FIRST_FOREST..ARCTIC).contains(&class)
}

/// The open land of the square's band, with the forest's edge over it; scrub forest has a
/// ground of its own and no edge. A coast is drawn on the land the scan of it found last.
fn draw_ground(game: &Game, host: &mut impl Drawing) {
    let class = game.drawn_squares.region_surroundings.terrain_class;
    let ground = if class < ARCTIC {
        class & KIND_WITHIN_BAND_MASK
    } else {
        class
    };
    let is_scrub_forest = ground == DESERT && is_forest(class);
    if is_scrub_forest {
        draw_tile_with_overlays(game, host, SCRUB_FOREST_GROUND);
    } else {
        draw_tile_with_overlays(game, host, ground);
    }
    if ground != DESERT && is_forest(class) {
        let forest_sides = neighbor_mask_1040_013f(game, i16::from(ground), 3);
        draw_numbered(game, host, FIRST_FOREST_EDGE_PICTURE, forest_sides);
    }
}

fn draw_numbered(game: &Game, host: &mut impl Drawing, first_picture: i16, number: i16) {
    draw_terrain_sprite(game, host, first_picture.wrapping_add(number) as u8);
}

/// Hills or mountains, joined to the sides that have the same.
fn draw_relief(game: &Game, host: &mut impl Drawing, terrain: u8) {
    if terrain & HIGH_GROUND == 0 {
        return;
    }
    let joined_sides = tile_neighbor_match_alt(game, i16::from(terrain & RELIEF_BITS), 2);
    let first_picture = if terrain & MOUNTAINS_OR_MAJOR_RIVER != 0 {
        FIRST_MOUNTAINS_PICTURE
    } else {
        FIRST_HILLS_PICTURE
    };
    draw_numbered(game, host, first_picture, joined_sides);
}

/// A river, joined to the sides that have one.
fn draw_river(game: &Game, host: &mut impl Drawing, terrain: u8) {
    if terrain & RIVER == 0 {
        return;
    }
    let joined_sides = tile_neighbor_mask(game, i16::from(RIVER), 3);
    let first_picture = if terrain & MOUNTAINS_OR_MAJOR_RIVER != 0 {
        FIRST_MAJOR_RIVER_PICTURE
    } else {
        FIRST_MINOR_RIVER_PICTURE
    };
    draw_numbered(game, host, first_picture, joined_sides);
}

fn draw_resource(game: &Game, host: &mut impl Drawing) {
    let squares = &game.map_drawing;
    let resource = resource_at(game, squares.square_column, squares.square_row);
    if resource != NO_RESOURCE {
        draw_numbered(game, host, FIRST_RESOURCE_PICTURE, resource);
    }
}

fn draw_lost_city(game: &Game, host: &mut impl Drawing) {
    let squares = &game.map_drawing;
    if lost_city_at(game, squares.square_column, squares.square_row) {
        draw_terrain_sprite(game, host, LOST_CITY_PICTURE);
    }
}

/// A piece of road towards each neighbour with a road or a settlement, or a road on its
/// own when there are none.
fn draw_roads(game: &Game, host: &mut impl Drawing) {
    let road_directions = neighbor_bits_alt(game, SETTLEMENT_OR_ROAD, 1);
    if road_directions == 0 {
        draw_terrain_sprite(game, host, LONE_ROAD_PICTURE);
        return;
    }
    for direction in 0..ROAD_DIRECTIONS {
        if road_directions & (1 << direction) != 0 {
            draw_terrain_sprite(game, host, FIRST_ROAD_PICTURE + direction);
        }
    }
}

/// A straight piece of shore when the land around fits one, or else a piece for each
/// quarter of the square, chosen by the land at its corner.
fn draw_shore(game: &mut Game, host: &mut impl Drawing) {
    let land_directions = game.drawn_squares.region_surroundings.land_mask;
    let straight_shore = STRAIGHT_SHORES
        .iter()
        .position(|&(looked_at, land)| land_directions & looked_at == land);
    match straight_shore {
        Some(side) => {
            draw_terrain_sprite(game, host, FIRST_STRAIGHT_SHORE_PICTURE + side as u8);
        }
        None => draw_shore_corners(game, host),
    }
}

/// The quarters go round from the top left, and each is drawn moved into its place.
fn draw_shore_corners(game: &mut Game, host: &mut impl Drawing) {
    let half_width = game.view.square_width / 2;
    let half_height = game.view.square_height / 2;
    for corner in 0..SIDE_COUNT {
        let is_right_half = (corner + 1) & 2 != 0;
        let is_bottom_half = corner & 2 != 0;
        let drawing = &mut game.map_drawing;
        drawing.picture_shift_across = if is_right_half { half_width as u8 } else { 0 };
        drawing.picture_shift_down = if is_bottom_half { half_height as u8 } else { 0 };
        let land_at_corner = game.drawn_squares.region_surroundings.corner_bits[corner];
        let picture = (i16::from(land_at_corner) << 2).wrapping_add(corner as i16);
        draw_numbered(game, host, FIRST_SHORE_CORNER_PICTURE, picture);
    }
    game.map_drawing.picture_shift_across = 0;
    game.map_drawing.picture_shift_down = 0;
}

/// Where a river on the water square comes from: each side whose neighbour is land with a
/// river.
fn draw_river_mouths(game: &Game, host: &mut impl Drawing, river: u8) {
    if river == 0 {
        return;
    }
    let first_picture = if river & MOUNTAINS_OR_MAJOR_RIVER != 0 {
        FIRST_MAJOR_RIVER_MOUTH_PICTURE
    } else {
        FIRST_MINOR_RIVER_MOUTH_PICTURE
    };
    for side in 0..SIDE_COUNT {
        let neighbour = terrain_a_step_from_region_square(
            game,
            game.steps.side_column_steps[side],
            game.steps.side_row_steps[side],
            ROUTINE,
        );
        if neighbour & RIVER == 0 {
            continue;
        }
        let class = terrain_fix_2(game.map_mode, i16::from(neighbour)) as u8;
        if water_kind(class).is_none() {
            draw_terrain_sprite(game, host, first_picture + side as u8);
        }
    }
}
