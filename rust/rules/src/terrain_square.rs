//! Drawing one square of the map's terrain onto a port of the caller's, as the land around
//! a colony is drawn.

use crate::directions::SIDE_COUNT;
use crate::drawing::Port;
use crate::drawn_square::{
    neighbor_bits, neighbor_mask_1038_d4b9, neighbor_terrain_scan_1038_d520,
    orthogonal_neighbor_bits, terrain_a_step_from_tile_square, tile_neighbor_match,
};
use crate::game::Game;
use crate::host::Drawing;
use crate::map_pictures::{generate_terrain_sprite, generate_terrain_tile};
use crate::map_planes::{feature_get, lost_city_at, map_get, position_of_square};
use crate::map_square::{
    is_forest, water_kind, ARCTIC, DESERT, FIRST_FOREST_EDGE_PICTURE, FIRST_HILLS_PICTURE,
    FIRST_MAJOR_RIVER_MOUTH_PICTURE, FIRST_MAJOR_RIVER_PICTURE, FIRST_MINOR_RIVER_MOUTH_PICTURE,
    FIRST_MINOR_RIVER_PICTURE, FIRST_MOUNTAINS_PICTURE, FIRST_RESOURCE_PICTURE, FIRST_ROAD_PICTURE,
    FIRST_SHORE_CORNER_PICTURE, FIRST_STRAIGHT_SHORE_PICTURE, HIGH_GROUND, KIND_WITHIN_BAND_MASK,
    LONE_ROAD_PICTURE, LOST_CITY_PICTURE, MAP_MODE_SHOWING_EVERYTHING, MOUNTAINS_OR_MAJOR_RIVER,
    NO_RESOURCE, PLOWED, PLOWED_PICTURE, RELIEF_BITS, RIVER, RIVER_BITS, ROAD_DIRECTIONS,
    SCRUB_FOREST_GROUND, SETTLEMENT_OR_ROAD, STRAIGHT_SHORES,
};
use crate::resources::resource_at;
use crate::terrain::terrain_fix_2;

const ROUTINE: &str = "GenerateTerrain";

/// The square being drawn: where it is on the map, and the port and place it is drawn at.
struct SquareOnPort<'port> {
    column: i16,
    row: i16,
    port: &'port Port,
    across: i16,
    down: i16,
    size: i16,
}

/// The original's `GenerateTerrain`: draws the square of the map at `column` and `row` onto
/// `port` with its top left at `across` and `down`, `size` pixels a side, from its terrain
/// and features. Notes the square where the scans of its surroundings look.
#[allow(clippy::too_many_arguments)]
pub fn generate_terrain(
    game: &mut Game,
    host: &mut impl Drawing,
    port: &Port,
    column: i16,
    row: i16,
    across: i16,
    down: i16,
    size: i16,
) {
    let square = SquareOnPort {
        column,
        row,
        port,
        across,
        down,
        size,
    };
    let feature = note_the_square(game, column, row);
    let terrain = game.drawn_squares.tile_surroundings.terrain;
    let water = water_kind(game.drawn_squares.tile_surroundings.terrain_class);
    let is_water = water.is_some();
    let is_coast = is_water && neighbor_terrain_scan_1038_d520(game) != 0;
    if let (Some(water), false) = (water, is_coast) {
        draw_ground_numbered(game, host, &square, water);
        draw_resource(game, host, &square);
        return;
    }
    let shows_everything = game.map_mode == MAP_MODE_SHOWING_EVERYTHING;
    draw_ground(game, host, &square, shows_everything);
    if feature & PLOWED != 0 {
        draw_picture(game, host, &square, PLOWED_PICTURE);
    }
    if !is_water {
        draw_relief(game, host, &square, terrain);
        draw_river(game, host, &square, terrain);
    }
    if shows_everything {
        draw_resource(game, host, &square);
        draw_lost_city(game, host, &square);
    }
    let has_road = i16::from(feature) & SETTLEMENT_OR_ROAD != 0;
    if has_road && !is_water && shows_everything {
        draw_roads(game, host, &square);
    }
    if is_water {
        draw_shore(game, host, &square);
        draw_river_mouths(game, host, &square, terrain & RIVER_BITS);
        draw_resource(game, host, &square);
    }
}

/// Keeps the square's terrain, its class and where it is in the planes where the scans of
/// its surroundings look, and answers its feature byte.
fn note_the_square(game: &mut Game, column: i16, row: i16) -> u8 {
    let terrain = map_get(game, column, row);
    let feature = feature_get(game, column, row);
    let class = terrain_fix_2(game.map_mode, i16::from(terrain)) as u8;
    let position = usize::from(position_of_square(game.map_size, column, row));
    let squares = &mut game.drawn_squares;
    squares.tile_surroundings.terrain = terrain;
    squares.tile_surroundings.terrain_class = class;
    squares.tile_terrain_position = position;
    squares.tile_feature_position = position;
    feature
}

fn draw_ground_numbered(game: &Game, host: &mut impl Drawing, square: &SquareOnPort, kind: u8) {
    generate_terrain_tile(
        game,
        host,
        square.port,
        kind,
        square.across,
        square.down,
        square.column,
        square.row,
    );
}

fn draw_picture(game: &Game, host: &mut impl Drawing, square: &SquareOnPort, picture: u8) {
    draw_picture_moved(game, host, square, picture, 0, 0);
}

fn draw_picture_moved(
    game: &Game,
    host: &mut impl Drawing,
    square: &SquareOnPort,
    picture: u8,
    shift_across: i16,
    shift_down: i16,
) {
    generate_terrain_sprite(
        game,
        host,
        square.port,
        picture,
        square.across.wrapping_add(shift_across),
        square.down.wrapping_add(shift_down),
    );
}

fn draw_numbered(
    game: &Game,
    host: &mut impl Drawing,
    square: &SquareOnPort,
    first_picture: i16,
    number: i16,
) {
    draw_picture(game, host, square, first_picture.wrapping_add(number) as u8);
}

/// The open land of the square's band, with the forest's edge over it where the map shows
/// everything; scrub forest has a ground of its own and no edge. A coast is drawn on the
/// land the scan of it found last.
fn draw_ground(
    game: &Game,
    host: &mut impl Drawing,
    square: &SquareOnPort,
    shows_everything: bool,
) {
    let class = game.drawn_squares.tile_surroundings.terrain_class;
    let ground = if class < ARCTIC {
        class & KIND_WITHIN_BAND_MASK
    } else {
        class
    };
    let is_scrub_forest = ground == DESERT && is_forest(class);
    if is_scrub_forest {
        draw_ground_numbered(game, host, square, SCRUB_FOREST_GROUND);
    } else {
        draw_ground_numbered(game, host, square, ground);
    }
    if ground != DESERT && shows_everything && is_forest(class) {
        let forest_sides = neighbor_mask_1038_d4b9(game, i16::from(ground), 3);
        draw_numbered(game, host, square, FIRST_FOREST_EDGE_PICTURE, forest_sides);
    }
}

/// Hills or mountains, joined to the sides that have the same.
fn draw_relief(game: &Game, host: &mut impl Drawing, square: &SquareOnPort, terrain: u8) {
    if terrain & HIGH_GROUND == 0 {
        return;
    }
    let joined_sides = tile_neighbor_match(game, i16::from(terrain & RELIEF_BITS), 2);
    let first_picture = if terrain & MOUNTAINS_OR_MAJOR_RIVER != 0 {
        FIRST_MOUNTAINS_PICTURE
    } else {
        FIRST_HILLS_PICTURE
    };
    draw_numbered(game, host, square, first_picture, joined_sides);
}

/// A river, joined to the sides that have one.
fn draw_river(game: &Game, host: &mut impl Drawing, square: &SquareOnPort, terrain: u8) {
    if terrain & RIVER == 0 {
        return;
    }
    let joined_sides = orthogonal_neighbor_bits(game, i16::from(RIVER), 3);
    let first_picture = if terrain & MOUNTAINS_OR_MAJOR_RIVER != 0 {
        FIRST_MAJOR_RIVER_PICTURE
    } else {
        FIRST_MINOR_RIVER_PICTURE
    };
    draw_numbered(game, host, square, first_picture, joined_sides);
}

fn draw_resource(game: &Game, host: &mut impl Drawing, square: &SquareOnPort) {
    let resource = resource_at(game, square.column, square.row);
    if resource != NO_RESOURCE {
        draw_numbered(game, host, square, FIRST_RESOURCE_PICTURE, resource);
    }
}

fn draw_lost_city(game: &Game, host: &mut impl Drawing, square: &SquareOnPort) {
    if lost_city_at(game, square.column, square.row) {
        draw_picture(game, host, square, LOST_CITY_PICTURE);
    }
}

/// A piece of road towards each neighbour with a road or a settlement, or a road on its
/// own when there are none.
fn draw_roads(game: &Game, host: &mut impl Drawing, square: &SquareOnPort) {
    let road_directions = neighbor_bits(game, SETTLEMENT_OR_ROAD, 1);
    if road_directions == 0 {
        draw_picture(game, host, square, LONE_ROAD_PICTURE);
        return;
    }
    for direction in 0..ROAD_DIRECTIONS {
        if road_directions & (1 << direction) != 0 {
            draw_picture(game, host, square, FIRST_ROAD_PICTURE + direction);
        }
    }
}

/// A straight piece of shore when the land around fits one, or else a piece for each
/// quarter of the square, chosen by the land at its corner.
fn draw_shore(game: &Game, host: &mut impl Drawing, square: &SquareOnPort) {
    let land_directions = game.drawn_squares.tile_surroundings.land_mask;
    let straight_shore = STRAIGHT_SHORES
        .iter()
        .position(|&(looked_at, land)| land_directions & looked_at == land);
    match straight_shore {
        Some(side) => {
            draw_picture(
                game,
                host,
                square,
                FIRST_STRAIGHT_SHORE_PICTURE + side as u8,
            );
        }
        None => draw_shore_corners(game, host, square),
    }
}

/// The quarters go round from the top left, and each is drawn moved into its place by half
/// the square's size, as a byte.
fn draw_shore_corners(game: &Game, host: &mut impl Drawing, square: &SquareOnPort) {
    let half_size = i16::from((square.size / 2) as u8);
    for corner in 0..SIDE_COUNT {
        let is_right_half = (corner + 1) & 2 != 0;
        let is_bottom_half = corner & 2 != 0;
        let shift_across = if is_right_half { half_size } else { 0 };
        let shift_down = if is_bottom_half { half_size } else { 0 };
        let land_at_corner = game.drawn_squares.tile_surroundings.corner_bits[corner];
        let picture = (i16::from(land_at_corner) << 2)
            .wrapping_add(corner as i16)
            .wrapping_add(FIRST_SHORE_CORNER_PICTURE);
        draw_picture_moved(game, host, square, picture as u8, shift_across, shift_down);
    }
}

/// Where a river on the water square comes from: each side whose neighbour is land with a
/// river.
fn draw_river_mouths(game: &Game, host: &mut impl Drawing, square: &SquareOnPort, river: u8) {
    if river == 0 {
        return;
    }
    let first_picture = if river & MOUNTAINS_OR_MAJOR_RIVER != 0 {
        FIRST_MAJOR_RIVER_MOUTH_PICTURE
    } else {
        FIRST_MINOR_RIVER_MOUTH_PICTURE
    };
    for side in 0..SIDE_COUNT {
        let neighbour = terrain_a_step_from_tile_square(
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
            draw_picture(game, host, square, first_picture + side as u8);
        }
    }
}
