//! The routines that look at what lies around the map square whose picture is being made
//! give the same results as the original ones.
//!
//! The map is a strip of 64 bytes for each plane, and the places kept lie in its middle, so
//! that no step of the cases reaches past either end: the port stops at a read outside a
//! plane, and what the original finds there is not known. Steps are up to three columns and
//! two rows and the map up to ten squares wide, so every product stays far inside 16 bits
//! and the oracle's wider `int` gives the same sums.

use colonization_rules::drawn_square::{
    neighbor_bits, neighbor_bits_alt, neighbor_is_forest_1038_d44f, neighbor_is_forest_1040_00d5,
    neighbor_mask_1038_d4b9, neighbor_mask_1040_013f, neighbor_terrain_scan_1038_d520,
    neighbor_terrain_scan_1040_02cc, orthogonal_neighbor_bits, scan_ocean, scan_ocean_dither,
    tile_neighbor_clear, tile_neighbor_mask, tile_neighbor_match, tile_neighbor_match_alt, Coast,
    DrawnSquares, Surroundings,
};
use colonization_rules::game::Game;
use colonization_rules::seam_block::setup_dither_map;
use original_check::assert_matches_original;

const DIRECTION_STEPS: usize = 9;
const PLANE_BYTES: usize = 64;
const CASE_COUNT: usize = 4_000;
const WIDEST_MAP: i16 = 10;
const LONGEST_COLUMN_STEP: i8 = 3;
const LONGEST_ROW_STEP: i8 = 2;
const FURTHEST_READ: i16 = LONGEST_ROW_STEP as i16 * WIDEST_MAP + LONGEST_COLUMN_STEP as i16;
const FIRST_SAFE_POSITION: i16 = FURTHEST_READ;
const SAFE_POSITION_COUNT: u32 = PLANE_BYTES as u32 - 2 * FURTHEST_READ as u32;
const MAP_MODE_COUNT: u32 = 5;
const OCEAN: u8 = 25;
const SEA_LANE: u8 = 26;
const TERRAIN_FLAGS: u8 = 0xe0;
const COMPASS_COLUMN_STEPS: [i8; DIRECTION_STEPS] = [0, 1, 1, 1, 0, -1, -1, -1, 0];
const COMPASS_ROW_STEPS: [i8; DIRECTION_STEPS] = [-1, -1, 0, 1, 1, 1, 0, -1, 0];

struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % sides
    }

    fn byte(&mut self) -> u8 {
        self.roll(256) as u8
    }

    fn step(&mut self, longest: i8) -> i8 {
        self.roll(2 * longest as u32 + 1) as i8 - longest
    }

    fn safe_position(&mut self) -> i16 {
        FIRST_SAFE_POSITION + self.roll(SAFE_POSITION_COUNT) as i16
    }

    /// Water half the time, so that the land around a square varies.
    fn terrain(&mut self) -> u8 {
        let kind = match self.roll(4) {
            0 => OCEAN,
            1 => SEA_LANE,
            _ => self.roll(32) as u8,
        };
        kind | (self.byte() & TERRAIN_FLAGS)
    }
}

struct SquareCase {
    column_steps: [i8; DIRECTION_STEPS],
    row_steps: [i8; DIRECTION_STEPS],
    map_width: i16,
    map_mode: i16,
    positions: [i16; 5],
    arguments: [i16; 2],
    seen_mask: u8,
    terrain_found_before: [u8; 2],
    terrain: [u8; PLANE_BYTES],
    features: [u8; PLANE_BYTES],
    sites: [u8; PLANE_BYTES],
}

impl SquareCase {
    /// Half the cases step as the compass does; the others take steps of any length the
    /// strip has room for, which tells a row step's length from its sign.
    fn rolled(dice: &mut Dice, arguments: [i16; 2]) -> SquareCase {
        let steps_as_the_compass = dice.roll(2) == 0;
        let mut column_steps = COMPASS_COLUMN_STEPS;
        let mut row_steps = COMPASS_ROW_STEPS;
        if !steps_as_the_compass {
            column_steps = std::array::from_fn(|_| dice.step(LONGEST_COLUMN_STEP));
            row_steps = std::array::from_fn(|_| dice.step(LONGEST_ROW_STEP));
        }
        let everything_is_shown = dice.roll(4) == 0;
        SquareCase {
            column_steps,
            row_steps,
            map_width: 1 + dice.roll(WIDEST_MAP as u32) as i16,
            map_mode: dice.roll(MAP_MODE_COUNT) as i16,
            positions: std::array::from_fn(|_| dice.safe_position()),
            arguments,
            seen_mask: if everything_is_shown {
                0
            } else {
                0x10 << dice.roll(4)
            },
            terrain_found_before: [dice.terrain(), dice.terrain()],
            terrain: std::array::from_fn(|_| dice.terrain()),
            features: std::array::from_fn(|_| dice.byte()),
            sites: std::array::from_fn(|_| dice.byte()),
        }
    }

    fn oracle_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(self.column_steps.map(|step| step as u8));
        bytes.extend(self.row_steps.map(|step| step as u8));
        let numbers = [self.map_width, self.map_mode]
            .into_iter()
            .chain(self.positions)
            .chain(self.arguments);
        for number in numbers {
            bytes.extend(number.to_le_bytes());
        }
        bytes.push(self.seen_mask);
        bytes.extend(self.terrain_found_before);
        bytes.extend(self.terrain);
        bytes.extend(self.features);
        bytes.extend(self.sites);
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        game.steps.column_steps = self.column_steps;
        game.steps.row_steps = self.row_steps;
        game.map_size.width = self.map_width;
        game.map_mode = self.map_mode;
        game.map.terrain = self.terrain.to_vec();
        game.map.features = self.features.to_vec();
        game.map.sites = self.sites.to_vec();
        let [tile_terrain, tile_features, region_terrain, region_features, region_sites] =
            self.positions.map(|position| position as usize);
        game.drawn_squares = DrawnSquares {
            tile_terrain_position: tile_terrain,
            tile_feature_position: tile_features,
            tile_surroundings: Surroundings {
                terrain: self.terrain_found_before[0],
                ..Surroundings::default()
            },
            region_terrain_position: region_terrain,
            region_feature_position: region_features,
            region_site_position: region_sites,
            region_seen_mask: self.seen_mask,
            region_surroundings: Surroundings {
                terrain: self.terrain_found_before[1],
                ..Surroundings::default()
            },
            ..DrawnSquares::default()
        };
        game
    }
}

fn extend_with_surroundings(bytes: &mut Vec<u8>, surroundings: &Surroundings) {
    bytes.push(surroundings.land_neighbours);
    bytes.push(surroundings.land_mask);
    bytes.extend(surroundings.corner_bits);
    bytes.push(surroundings.terrain);
    bytes.push(surroundings.terrain_class);
}

fn assert_routine_matches(
    routine: &str,
    roll_arguments: fn(&mut Dice) -> [i16; 2],
    ported_routine: impl Fn(&mut Game, i16, i16) -> i16,
) {
    let mut dice = Dice(routine.len() as u32);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..CASE_COUNT {
        let arguments = roll_arguments(&mut dice);
        let case = SquareCase::rolled(&mut dice, arguments);
        oracle_input.extend(case.oracle_bytes());
        let mut game = case.game();
        let result = ported_routine(&mut game, arguments[0], arguments[1]);
        ported_results.extend(result.to_le_bytes());
        extend_with_surroundings(&mut ported_results, &game.drawn_squares.tile_surroundings);
        extend_with_surroundings(&mut ported_results, &game.drawn_squares.region_surroundings);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// One bit, several bits, none, and now and then bits above the byte a square holds.
fn roll_mask(dice: &mut Dice) -> [i16; 2] {
    let mask = match dice.roll(4) {
        0 => 1 << dice.roll(8),
        1 => i16::from(dice.byte()),
        2 => i16::from(dice.byte()) | (1 << (8 + dice.roll(8))),
        _ => 0,
    };
    [mask, i16::from(dice.byte())]
}

/// Each pairing of the two bits compared, and numbers no pairing gives.
fn roll_relief(dice: &mut Dice) -> [i16; 2] {
    const RELIEFS: [i16; 8] = [0, 0x20, 0x80, 0xa0, 0x40, 0x1a0, -0x60, 0x21];
    [RELIEFS[dice.roll(8) as usize], i16::from(dice.byte())]
}

/// As far either way as the furthest step of the other routines.
fn roll_bytes_away(dice: &mut Dice) -> [i16; 2] {
    let bytes_away = dice.roll(2 * FURTHEST_READ as u32 + 1) as i16 - FURTHEST_READ;
    [i16::from(dice.byte()), bytes_away]
}

fn roll_nothing(_dice: &mut Dice) -> [i16; 2] {
    [0, 0]
}

#[test]
fn neighbor_bits_matches_the_original() {
    assert_routine_matches("neighbor_bits", roll_mask, |game, mask, unused| {
        neighbor_bits(game, mask, unused) as i16
    });
}

#[test]
fn neighbor_bits_alt_matches_the_original() {
    assert_routine_matches("neighbor_bits_alt", roll_mask, |game, mask, unused| {
        neighbor_bits_alt(game, mask, unused) as i16
    });
}

#[test]
fn orthogonal_neighbor_bits_matches_the_original() {
    assert_routine_matches(
        "orthogonal_neighbor_bits",
        roll_mask,
        |game, mask, unused| orthogonal_neighbor_bits(game, mask, unused),
    );
}

#[test]
fn tile_neighbor_mask_matches_the_original() {
    assert_routine_matches("tile_neighbor_mask", roll_mask, |game, mask, unused| {
        tile_neighbor_mask(game, mask, unused)
    });
}

#[test]
fn tile_neighbor_match_matches_the_original() {
    assert_routine_matches(
        "tile_neighbor_match",
        roll_relief,
        |game, relief, unused| tile_neighbor_match(game, relief, unused),
    );
}

#[test]
fn tile_neighbor_match_alt_matches_the_original() {
    assert_routine_matches(
        "tile_neighbor_match_alt",
        roll_relief,
        |game, relief, unused| tile_neighbor_match_alt(game, relief, unused),
    );
}

#[test]
fn tile_neighbor_clear_matches_the_original() {
    assert_routine_matches("tile_neighbor_clear", roll_nothing, |game, _, _| {
        tile_neighbor_clear(game)
    });
}

#[test]
fn neighbor_is_forest_1038_d44f_matches_the_original() {
    assert_routine_matches(
        "neighbor_is_forest_1038_d44f",
        roll_bytes_away,
        |game, unused, bytes_away| {
            i16::from(neighbor_is_forest_1038_d44f(game, unused, bytes_away))
        },
    );
}

#[test]
fn neighbor_is_forest_1040_00d5_matches_the_original() {
    assert_routine_matches(
        "neighbor_is_forest_1040_00d5",
        roll_bytes_away,
        |game, unused, bytes_away| {
            i16::from(neighbor_is_forest_1040_00d5(game, unused, bytes_away))
        },
    );
}

#[test]
fn neighbor_terrain_scan_1038_d520_matches_the_original() {
    assert_routine_matches(
        "neighbor_terrain_scan_1038_d520",
        roll_nothing,
        |game, _, _| neighbor_terrain_scan_1038_d520(game),
    );
}

#[test]
fn neighbor_terrain_scan_1040_02cc_matches_the_original() {
    assert_routine_matches(
        "neighbor_terrain_scan_1040_02cc",
        roll_nothing,
        |game, _, _| neighbor_terrain_scan_1040_02cc(game),
    );
}

#[test]
fn neighbor_mask_1038_d4b9_matches_the_original() {
    assert_routine_matches(
        "neighbor_mask_1038_d4b9",
        roll_mask,
        |game, passed_on, unused| neighbor_mask_1038_d4b9(game, passed_on, unused),
    );
}

#[test]
fn neighbor_mask_1040_013f_matches_the_original() {
    assert_routine_matches(
        "neighbor_mask_1040_013f",
        roll_mask,
        |game, passed_on, unused| neighbor_mask_1040_013f(game, passed_on, unused),
    );
}

/// The scan of a water square's coast, on a place and with a terrain found before that
/// are its own and not either maker's, and with corners and a class from the scan before
/// that it must clear.
#[test]
fn scan_ocean_dither_matches_the_original() {
    const ROUTINE: &str = "ScanOceanDither";
    const NOT_CLEARED: u8 = 0xff;

    let mut dice = Dice(ROUTINE.len() as u32);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..CASE_COUNT {
        let terrain_found_before = dice.terrain();
        let case = SquareCase::rolled(&mut dice, [i16::from(terrain_found_before), 0]);
        oracle_input.extend(case.oracle_bytes());
        let mut game = case.game();
        game.drawn_squares.water_terrain_position = case.positions[4] as usize;
        game.drawn_squares.water_coast = Coast {
            corner_bits: [NOT_CLEARED; 4],
            terrain: terrain_found_before,
            terrain_class: NOT_CLEARED,
        };
        let land_neighbours = scan_ocean_dither(&mut game);
        let coast = game.drawn_squares.water_coast;
        ported_results.extend(land_neighbours.to_le_bytes());
        ported_results.extend(coast.corner_bits);
        ported_results.push(coast.terrain);
        ported_results.push(coast.terrain_class);
    }
    assert_matches_original(ROUTINE, &oracle_input, &ported_results);
}

/// The terrain squares are drawn as, at places reached by rows above and below the one
/// the place is in and the column that makes up the difference. Land squares are given
/// their class, as the port takes the local the original leaves unset for them (B71).
#[test]
fn scan_ocean_matches_the_original() {
    const ROUTINE: &str = "ScanOcean";
    const NOT_CLEARED: u8 = 0xff;
    const ROWS_REACHED: i16 = 7;

    let mut dice = Dice(ROUTINE.len() as u32);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..CASE_COUNT {
        let position = dice.safe_position();
        let row = dice.roll(ROWS_REACHED as u32) as i16 - ROWS_REACHED / 2;
        let mut case = SquareCase::rolled(&mut dice, [0, row]);
        case.arguments[0] = position - row * case.map_width;
        oracle_input.extend(case.oracle_bytes());
        let mut game = case.game();
        game.drawn_squares.water_coast = Coast {
            corner_bits: [NOT_CLEARED; 4],
            terrain: NOT_CLEARED,
            terrain_class: NOT_CLEARED,
        };
        let drawn_as = scan_ocean(&mut game, case.arguments[0], row);
        let squares = game.drawn_squares;
        ported_results.extend(i16::from(drawn_as).to_le_bytes());
        ported_results.extend((squares.water_terrain_position as i16).to_le_bytes());
        ported_results.extend(squares.water_coast.corner_bits);
        ported_results.push(squares.water_coast.terrain);
        ported_results.push(squares.water_coast.terrain_class);
    }
    assert_matches_original(ROUTINE, &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "neighbor_bits reads byte -1 of a map plane that holds 64")]
fn a_read_before_the_plane_stops_with_the_routine_named() {
    let mut dice = Dice(1);
    let mut case = SquareCase::rolled(&mut dice, [0xff, 0]);
    case.column_steps = [-1; DIRECTION_STEPS];
    case.row_steps = [0; DIRECTION_STEPS];
    case.positions = [0; 5];
    neighbor_bits(&case.game(), 0xff, 0);
}

/// Matches `oracle/groups/drawn_square.c`.
const SIDE_STEPS: usize = 5;
const SIDE_COLUMN_STEPS: [i8; SIDE_STEPS] = [0, 1, 0, -1, 0];
const SIDE_ROW_STEPS: [i8; SIDE_STEPS] = [-1, 0, 1, 0, 0];
const SEAM_HANDLE_BEFORE: i16 = 7;
const SEAM_HANDLE_GIVEN: i16 = 5;
const SEAM_BLOCK_BYTES: usize = PLANE_BYTES * 4;
const NOT_WRITTEN: u8 = 0xa5;
const BLOCK_PATTERN: usize = 0x5a;

/// A map of the size given, whose edges are not ocean, so that the ocean scan around a
/// square of ocean beside a square drawn reads inside the plane.
fn terrain_with_no_ocean_on_the_edges(dice: &mut Dice, width: i16, height: i16) -> Vec<u8> {
    let mut terrain = Vec::with_capacity(PLANE_BYTES);
    for position in 0..PLANE_BYTES as i16 {
        let (column, row) = (position % width.max(1), position / width.max(1));
        let is_on_an_edge = column == 0 || row == 0 || column == width - 1 || row >= height - 1;
        let mut square = dice.terrain();
        while is_on_an_edge && square & !TERRAIN_FLAGS == OCEAN {
            square = dice.terrain();
        }
        terrain.push(square);
    }
    terrain
}

/// Maps of every shape that fits the plane, one square, and none; with a seam block and
/// without; terrain of every kind, half of it water.
#[test]
fn setup_dither_map_matches_the_original() {
    const SIZES: [(i16, i16); 7] = [(8, 8), (5, 6), (10, 6), (3, 7), (1, 1), (6, 1), (0, 4)];
    const MAPS_OF_EACH_SIZE: usize = 40;
    let mut dice = Dice(0x5eed);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (width, height) in SIZES {
        for map in 0..MAPS_OF_EACH_SIZE {
            let has_block = map % 2 == 0;
            let terrain = terrain_with_no_ocean_on_the_edges(&mut dice, width, height);
            oracle_input.extend(width.to_le_bytes());
            oracle_input.extend(height.to_le_bytes());
            oracle_input.push(u8::from(has_block));
            oracle_input.extend(&terrain);

            let mut game = Game::blank();
            game.steps.column_steps = COMPASS_COLUMN_STEPS;
            game.steps.row_steps = COMPASS_ROW_STEPS;
            game.steps.side_column_steps = SIDE_COLUMN_STEPS;
            game.steps.side_row_steps = SIDE_ROW_STEPS;
            game.map_size.width = width;
            game.map_size.height = height;
            game.map.terrain = terrain;
            game.seam_block = has_block.then(|| {
                (0..SEAM_BLOCK_BYTES)
                    .map(|place| (place ^ BLOCK_PATTERN) as u8)
                    .collect()
            });
            setup_dither_map(&mut game);
            let handle = if has_block {
                SEAM_HANDLE_BEFORE
            } else {
                SEAM_HANDLE_GIVEN
            };
            let mut seams = game.seam_block.expect("the routine leaves a seam block");
            if !has_block {
                assert_eq!(seams.len(), (width * height) as usize * 4);
            }
            seams.resize(SEAM_BLOCK_BYTES, NOT_WRITTEN);
            ported_results.extend(handle.to_le_bytes());
            ported_results.extend(seams);
        }
    }
    assert_matches_original("SetupDitherMap", &oracle_input, &ported_results);
}
