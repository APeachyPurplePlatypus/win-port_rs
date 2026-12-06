//! The routines that read and change the map's four planes give the same results as the
//! original ones.

use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::map_planes::{
    continent_at, continent_get, continent_loc, feature_get, feature_loc, feature_set,
    land_region_at, map_get, map_loc, map_plane1_test_bits, site_get, site_loc, site_routine,
    square_region_set, terrain_is_ocean, MapPlanes,
};
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/map_planes.c`.
const PLANE_BYTES: usize = 4176;
const PLANE_PATTERN_SALT: usize = 211;

const USUAL_MAP: MapSize = MapSize {
    width: 58,
    height: 72,
};
const SMALL_MAP: MapSize = MapSize {
    width: 6,
    height: 5,
};
const NO_MAP: MapSize = MapSize {
    width: 0,
    height: 0,
};
/// The rows on each side of the last one `feature_get` looks at.
const ROWS_AROUND_THE_SEVENTY_SECOND: [i16; 3] = [71, 72, 73];
const ROWS_FEATURE_GET_ALLOWS: std::ops::Range<i16> = 0..72;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn patterned_plane(plane_number: usize) -> Vec<u8> {
    (0..PLANE_BYTES)
        .map(|position| pattern_byte(position, PLANE_PATTERN_SALT + plane_number))
        .collect()
}

fn game_with_patterned_planes(map_size: MapSize) -> Game {
    let mut game = Game::blank();
    game.map_size = map_size;
    game.map = MapPlanes {
        terrain: patterned_plane(0),
        features: patterned_plane(1),
        continents: patterned_plane(2),
        sites: patterned_plane(3),
    };
    game
}

#[derive(Clone, Copy)]
struct Square {
    map_size: MapSize,
    x: i16,
    y: i16,
}

impl Square {
    fn is_on_the_map(&self) -> bool {
        (0..self.map_size.width).contains(&self.x) && (0..self.map_size.height).contains(&self.y)
    }

    /// Whether the square's byte, found without any check of the square, is in the plane.
    fn is_inside_the_plane(&self) -> bool {
        let position = i32::from(self.x) + i32::from(self.y) * i32::from(self.map_size.width);
        (0..PLANE_BYTES as i32).contains(&position)
    }
}

/// Every square of three maps from two columns and rows before the map to two past it, and
/// the rows around the seventy-second, each with the planes locked and not yet locked.
fn squares_and_lock_states() -> Vec<(Square, i16)> {
    let mut cases = Vec::new();
    for map_size in [USUAL_MAP, SMALL_MAP, NO_MAP] {
        let rows = (-2..=map_size.height + 1).chain(ROWS_AROUND_THE_SEVENTY_SECOND);
        for y in rows {
            for x in -2..=map_size.width + 1 {
                let square = Square { map_size, x, y };
                cases.extend([(square, 0), (square, 1)]);
            }
        }
    }
    cases
}

fn square_arguments(square: Square) -> [i16; 4] {
    [
        square.map_size.width,
        square.map_size.height,
        square.x,
        square.y,
    ]
}

fn assert_reader_matches(
    routine: &str,
    read_square: fn(&Game, i16, i16) -> u8,
    is_compared: fn(&Square) -> bool,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (square, are_planes_locked) in squares_and_lock_states() {
        if !is_compared(&square) {
            continue;
        }
        extend_with_i16s(&mut oracle_input, &square_arguments(square));
        extend_with_i16s(&mut oracle_input, &[are_planes_locked]);
        let game = game_with_patterned_planes(square.map_size);
        ported_results.push(read_square(&game, square.x, square.y));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

fn every_square(_: &Square) -> bool {
    true
}

#[test]
fn map_get_matches_the_original() {
    assert_reader_matches("map_get", map_get, every_square);
}

/// Left out: squares in a row the routine allows whose byte, found without a check of the
/// column, is outside the plane, which the port refuses.
#[test]
fn feature_get_matches_the_original() {
    assert_reader_matches("feature_get", feature_get, |square| {
        !ROWS_FEATURE_GET_ALLOWS.contains(&square.y) || square.is_inside_the_plane()
    });
}

#[test]
fn continent_get_matches_the_original() {
    assert_reader_matches("continent_get", continent_get, every_square);
}

#[test]
fn continent_at_matches_the_original() {
    assert_reader_matches("continent_at", continent_at, every_square);
}

#[test]
fn site_get_matches_the_original() {
    assert_reader_matches("site_get", site_get, every_square);
}

/// Left out: squares whose byte is outside the plane, which the port refuses.
fn assert_pointer_matches(
    routine: &str,
    point_at_square: for<'game> fn(&'game mut Game, i16, i16) -> &'game mut u8,
    plane_of: fn(&MapPlanes) -> &Vec<u8>,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (square, are_planes_locked) in squares_and_lock_states() {
        if !square.is_inside_the_plane() {
            continue;
        }
        extend_with_i16s(&mut oracle_input, &square_arguments(square));
        extend_with_i16s(&mut oracle_input, &[are_planes_locked]);
        let mut game = game_with_patterned_planes(square.map_size);
        let plane_start = plane_of(&game.map).as_ptr() as usize;
        let pointed_at = point_at_square(&mut game, square.x, square.y) as *mut u8 as usize;
        let position = (pointed_at - plane_start) as i32;
        ported_results.extend(position.to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn map_loc_matches_the_original() {
    assert_pointer_matches("map_loc", map_loc, |map| &map.terrain);
}

#[test]
fn feature_loc_matches_the_original() {
    assert_pointer_matches("feature_loc", feature_loc, |map| &map.features);
}

#[test]
fn continent_loc_matches_the_original() {
    assert_pointer_matches("continent_loc", continent_loc, |map| &map.continents);
}

#[test]
fn site_loc_matches_the_original() {
    assert_pointer_matches("site_loc", site_loc, |map| &map.sites);
}

#[test]
#[should_panic(expected = "map_loc points at byte")]
fn a_square_outside_the_plane_is_refused() {
    let mut game = game_with_patterned_planes(USUAL_MAP);
    map_loc(&mut game, 0, USUAL_MAP.height);
}

/// The corners of two maps, a square in the middle, and a square off the map on each side.
fn squares_to_change() -> Vec<Square> {
    const PLACES: [(i16, i16); 10] = [
        (0, 0),
        (57, 71),
        (5, 4),
        (20, 30),
        (-1, 0),
        (0, -1),
        (58, 0),
        (0, 72),
        (6, 2),
        (2, 5),
    ];

    let mut squares = Vec::new();
    for map_size in [USUAL_MAP, SMALL_MAP] {
        squares.extend(PLACES.map(|(x, y)| Square { map_size, x, y }));
    }
    squares
}

/// Each of those squares with one bit, the top bit, every bit, no bit and numbers wider than
/// a byte, set, set with another non-zero value, and cleared.
#[test]
fn feature_set_matches_the_original() {
    const BITS: [i16; 6] = [0x01, 0x80, 0xff, 0x00, 0x1a5, -1];
    const IS_SET_VALUES: [i16; 3] = [0, 1, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for square in squares_to_change() {
        for bits in BITS {
            for is_set in IS_SET_VALUES {
                extend_with_i16s(&mut oracle_input, &square_arguments(square));
                extend_with_i16s(&mut oracle_input, &[bits, is_set]);
                let mut game = game_with_patterned_planes(square.map_size);
                feature_set(&mut game, square.x, square.y, bits, is_set != 0);
                ported_results.extend(&game.map.features);
            }
        }
    }
    assert_matches_original("feature_set", &oracle_input, &ported_results);
}

/// Each of those squares with the first, a middle and the last region, and numbers wider
/// than four bits.
#[test]
fn square_region_set_matches_the_original() {
    const REGIONS: [i16; 6] = [0, 5, 15, 16, 0x1f3, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for square in squares_to_change() {
        for region in REGIONS {
            extend_with_i16s(&mut oracle_input, &square_arguments(square));
            extend_with_i16s(&mut oracle_input, &[region]);
            let mut game = game_with_patterned_planes(square.map_size);
            square_region_set(&mut game, square.x, square.y, region);
            ported_results.extend(&game.map.continents);
        }
    }
    assert_matches_original("square_region_set", &oracle_input, &ported_results);
}

/// Every square of the small map and one column and row around it, and the same around the
/// usual map's far corner, with one bit, the top bit, two bits, every bit and no bit.
#[test]
fn map_plane1_test_bits_matches_the_original() {
    const BITS: [u8; 5] = [0x01, 0x80, 0x18, 0xff, 0x00];

    let mut squares = Vec::new();
    for y in -1..=SMALL_MAP.height {
        for x in -1..=SMALL_MAP.width {
            squares.push(Square {
                map_size: SMALL_MAP,
                x,
                y,
            });
        }
    }
    for y in USUAL_MAP.height - 3..=USUAL_MAP.height {
        for x in USUAL_MAP.width - 3..=USUAL_MAP.width {
            squares.push(Square {
                map_size: USUAL_MAP,
                x,
                y,
            });
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for square in squares {
        let game = game_with_patterned_planes(square.map_size);
        for bits in BITS {
            extend_with_i16s(&mut oracle_input, &square_arguments(square));
            extend_with_i16s(&mut oracle_input, &[i16::from(bits)]);
            let is_any_set = map_plane1_test_bits(&game, square.x, square.y, bits);
            ported_results.push(u8::from(is_any_set));
        }
    }
    assert_matches_original("map_plane1_test_bits", &oracle_input, &ported_results);
}

#[test]
fn site_routine_matches_the_original() {
    const MARKER: u8 = 0x5c;

    site_routine();
    assert_matches_original("site_routine", &[MARKER], &[MARKER]);
}

struct TerrainCase {
    square: Square,
    terrain: u8,
}

impl TerrainCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(&mut input, &square_arguments(self.square));
        extend_with_i16s(&mut input, &[i16::from(self.terrain)]);
        input
    }

    fn game(&self) -> Game {
        let square = self.square;
        let mut game = game_with_patterned_planes(square.map_size);
        if square.is_on_the_map() {
            let position = square.x as usize + square.y as usize * square.map_size.width as usize;
            game.map.terrain[position] = self.terrain;
        }
        game
    }
}

/// Every square of the small map and one column and row around it, with land, ocean, sea
/// lane, the kinds next to them, and bytes with flags above the kind; then every terrain
/// byte on one square inside the border.
fn terrain_cases() -> Vec<TerrainCase> {
    const TERRAINS: [u8; 9] = [0, 24, 25, 26, 27, 0x39, 0xfa, 0x3b, 255];
    const INNER_SQUARE: Square = Square {
        map_size: SMALL_MAP,
        x: 2,
        y: 2,
    };

    let mut cases = Vec::new();
    for y in -1..=SMALL_MAP.height {
        for x in -1..=SMALL_MAP.width {
            cases.extend(TERRAINS.map(|terrain| TerrainCase {
                square: Square {
                    map_size: SMALL_MAP,
                    x,
                    y,
                },
                terrain,
            }));
        }
    }
    cases.extend((0..=u8::MAX).map(|terrain| TerrainCase {
        square: INNER_SQUARE,
        terrain,
    }));
    cases
}

#[test]
fn terrain_is_ocean_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in terrain_cases() {
        oracle_input.extend(case.oracle_input());
        let is_ocean = terrain_is_ocean(&case.game(), case.square.x, case.square.y);
        ported_results.push(u8::from(is_ocean));
    }
    assert_matches_original("terrain_is_ocean", &oracle_input, &ported_results);
}

#[test]
fn land_region_at_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in terrain_cases() {
        oracle_input.extend(case.oracle_input());
        let region = land_region_at(&case.game(), case.square.x, case.square.y);
        extend_with_i16s(&mut ported_results, &[region]);
    }
    assert_matches_original("land_region_at", &oracle_input, &ported_results);
}
