//! The routines that read and change the map's four planes, and routines about the units and
//! the places on the map, give the same results as the original ones.

use colonization_rules::colony_facts::has_building;
use colonization_rules::colony_fields::{
    colonist_find, colony_owns_tile, get_field, get_indian, set_indian,
};
use colonization_rules::colony_people::get_yield_type;
use colonization_rules::colony_production::compute_colony_yield;
use colonization_rules::construction::{
    count_eligible_builds, eligible_to_build, nth_eligible_build, try_to_build,
};
use colonization_rules::current::set_tribe;
use colonization_rules::defeat::intern;
use colonization_rules::directions::{
    adjacent_foreign_owner, count_plane1_around, field_index, in_view, scan_for_terrain,
    water_access, which_move, zoc, zoc_2, zoc_4, StepTables,
};
use colonization_rules::expansion::{unit_build_another, unit_build_factor};
use colonization_rules::field_yield::compute_yield;
use colonization_rules::fortification::unfortify;
use colonization_rules::game::Game;
use colonization_rules::host::TickClock;
use colonization_rules::leader::LeaderTraits;
use colonization_rules::map::MapSize;
use colonization_rules::map_planes as planes;
use colonization_rules::map_planes::{
    continent_at, continent_get, continent_loc, feature_get, feature_loc, feature_set,
    land_region_at, map_get, map_loc, map_plane1_test_bits, owner_of, site_get, site_loc,
    site_routine, square_region_set, terrain_at, terrain_is_ocean, MapPlanes,
};
use colonization_rules::nation::NationControl;
use colonization_rules::nearest::{find_close_colony, find_close_village, find_village};
use colonization_rules::port::{valid_port, NO_COLONY};
use colonization_rules::random::RandomGenerator;
use colonization_rules::regions::{region_build_factor, RegionCensus};
use colonization_rules::resources::{ocean_tile_yield, resource_at, resource_bonus};
use colonization_rules::sighting::{get_spotting, possibly_spot_stack};
use colonization_rules::stack::cargo_check;
use colonization_rules::stack::stack_check;
use colonization_rules::unit_chain::{move_to_bottom, pick_up_unit};
use colonization_rules::unit_facts::get_unit_region;
use colonization_rules::unit_removal::{blow_fake_unit, delete_unit, kill_stack};
use colonization_rules::village::{buy_this, create_village, village_bribe};
use colonization_rules::voyage::{get_voyage_delay, set_course_for_europe};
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

/// Sizes from none to the whole plane, one row or column long, with negative sides, and with
/// one side at an extreme and the other nought.
///
/// Left out: sizes of more squares than the plane holds or of a negative count, which the
/// oracle would clear as a 32-bit count past its planes where the 1995 program counts in 16
/// bits; `map_alloc_refuses_to_clear_past_a_plane` covers them.
#[test]
fn map_alloc_matches_the_original() {
    const SIZES: [(i16, i16); 13] = [
        (0, 0),
        (1, 1),
        (6, 5),
        (58, 72),
        (57, 72),
        (58, 71),
        (1, 4176),
        (4176, 1),
        (-6, -5),
        (-58, -72),
        (0, i16::MAX),
        (i16::MAX, 0),
        (i16::MIN, 0),
    ];
    const MAP_CELLS_NOT_SET: i32 = 0x5a5a_5a5a;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (width, height) in SIZES {
        extend_with_i16s(&mut oracle_input, &[width, height]);

        let mut game = game_with_patterned_planes(NO_MAP);
        game.map_cells = MAP_CELLS_NOT_SET;
        let result = planes::map_alloc(&mut game, width, height);
        extend_with_i16s(
            &mut ported_results,
            &[result, game.map_size.width, game.map_size.height],
        );
        ported_results.extend(game.map_cells.to_le_bytes());
        for plane in [
            &game.map.terrain,
            &game.map.features,
            &game.map.continents,
            &game.map.sites,
        ] {
            ported_results.extend(plane);
        }
    }
    assert_matches_original("map_alloc", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "map_alloc clears 4177 bytes of a map plane that holds 4176")]
fn map_alloc_refuses_to_clear_past_a_plane() {
    let mut game = game_with_patterned_planes(NO_MAP);
    planes::map_alloc(&mut game, 4177, 1);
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

#[test]
fn terrain_at_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in terrain_cases() {
        oracle_input.extend(case.oracle_input());
        let terrain = terrain_at(&case.game(), case.square.x, case.square.y);
        extend_with_i16s(&mut ported_results, &[terrain]);
    }
    assert_matches_original("terrain_at", &oracle_input, &ported_results);
}

#[test]
fn owner_of_matches_the_original() {
    assert_reader_matches(
        "owner_of",
        |game, x, y| owner_of(game, x, y) as u8,
        every_square,
    );
}

/// These match `oracle/groups/map_planes.c`.
const SMALL_MAP_WITH_PLACES: MapSize = MapSize {
    width: 8,
    height: 8,
};
const SMALL_MAP_BYTES: usize = 64;
const STACK_UNIT_COUNT: usize = 8;
const UNIT_TYPE_COUNT: usize = 24;
const NOT_SET: i16 = 0x5a5a;
const SETTLEMENT_RECORD_BEFORE: usize = 3;
const TRIBE_BEFORE: i16 = 5;

const OCEAN: u8 = 25;
const SEA_LANE: u8 = 26;
const GRASSLAND: u8 = 2;
const NO_UNIT: i16 = -1;
const OFF_MAP: u8 = 255;

const UNIT_X_OFFSET: usize = 0;
const UNIT_Y_OFFSET: usize = 1;
const UNIT_KIND_OFFSET: usize = 2;
const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
const UNIT_CONDITION_OFFSET: usize = 4;
const UNIT_CARGO_COUNT_OFFSET: usize = 12;
const UNIT_SPECIALTY_OFFSET: usize = 23;
const UNIT_ABOVE_OFFSET: usize = 24;
const UNIT_BELOW_OFFSET: usize = 26;
const UNIT_TYPE_DEFENCE_OFFSET: usize = 5;
const UNIT_TYPE_ATTACK_OFFSET: usize = 6;
const UNIT_TYPE_HOLDS_OFFSET: usize = 7;
const UNIT_TYPE_HAMMERS_OFFSET: usize = 9;
const NATION_FATHER_BITS_OFFSET: usize = 7;
const FATHER_BYTES: usize = 4;
const EUROPEAN_NATION_COUNT: usize = 4;

/// The small map's terrain: land, with ocean in the three columns from the sixth and one
/// square of sea lane and one of ocean among the land.
fn small_map_terrain() -> [u8; SMALL_MAP_BYTES] {
    const FIRST_OCEAN_COLUMN: usize = 5;
    const SEA_LANE_SQUARE: usize = 3 + 6 * 8;
    const OCEAN_SQUARE_AMONG_LAND: usize = 1 + 5 * 8;

    let mut terrain = [GRASSLAND; SMALL_MAP_BYTES];
    for (position, byte) in terrain.iter_mut().enumerate() {
        if position % 8 >= FIRST_OCEAN_COLUMN {
            *byte = OCEAN;
        }
    }
    terrain[SEA_LANE_SQUARE] = SEA_LANE;
    terrain[OCEAN_SQUARE_AMONG_LAND] = OCEAN;
    terrain
}

/// The small map's continent bytes: a body of land for each quarter of the map, and an
/// owner that changes from square to square.
fn small_map_continents() -> [u8; SMALL_MAP_BYTES] {
    std::array::from_fn(|position| {
        let (x, y) = (position % 8, position / 8);
        let region = 1 + x / 4 + 2 * (y / 4);
        let owner = (position * 7 + 3) % 16;
        (owner << 4 | region) as u8
    })
}

fn game_with_small_map() -> Game {
    let mut game = game_with_patterned_planes(SMALL_MAP_WITH_PLACES);
    game.map.terrain[..SMALL_MAP_BYTES].copy_from_slice(&small_map_terrain());
    game.map.continents[..SMALL_MAP_BYTES].copy_from_slice(&small_map_continents());
    game
}

#[derive(Clone, Copy)]
struct StackUnit {
    above: i16,
    below: i16,
    x: u8,
    y: u8,
    kind: u8,
    owner_and_flags: u8,
    condition: u8,
    cargo_count: u8,
    specialty: u8,
}

impl StackUnit {
    const ALONE_AT_ORIGIN: StackUnit = StackUnit {
        above: NO_UNIT,
        below: NO_UNIT,
        x: 0,
        y: 0,
        kind: 0,
        owner_and_flags: 0,
        condition: 0,
        cargo_count: 0,
        specialty: 0,
    };
}

#[derive(Clone, Copy)]
struct StackCase {
    units: [StackUnit; STACK_UNIT_COUNT],
    type_attack: [u8; UNIT_TYPE_COUNT],
    type_defence: [u8; UNIT_TYPE_COUNT],
    type_holds: [u8; UNIT_TYPE_COUNT],
    type_hammers: [u8; UNIT_TYPE_COUNT],
    father_bits: [[u8; FATHER_BYTES]; EUROPEAN_NATION_COUNT],
}

impl StackCase {
    fn oracle_input(&self) -> Vec<u8> {
        const UNUSED: u8 = 0;

        let mut input = Vec::new();
        input.extend(small_map_terrain());
        input.extend(small_map_continents());
        for unit in self.units {
            extend_with_i16s(&mut input, &[unit.above, unit.below]);
            input.extend([
                unit.x,
                unit.y,
                unit.kind,
                unit.owner_and_flags,
                unit.condition,
                unit.cargo_count,
                unit.specialty,
                UNUSED,
            ]);
        }
        input.extend(self.type_attack);
        input.extend(self.type_defence);
        input.extend(self.type_holds);
        input.extend(self.type_hammers);
        input.extend(self.father_bits.concat());
        input
    }

    fn game(&self) -> Game {
        let mut game = game_with_small_map();
        for (record, unit) in game.units.records.iter_mut().zip(self.units) {
            record.0[UNIT_X_OFFSET] = unit.x;
            record.0[UNIT_Y_OFFSET] = unit.y;
            record.0[UNIT_KIND_OFFSET] = unit.kind;
            record.0[UNIT_OWNER_AND_FLAGS_OFFSET] = unit.owner_and_flags;
            record.0[UNIT_CONDITION_OFFSET] = unit.condition;
            record.0[UNIT_CARGO_COUNT_OFFSET] = unit.cargo_count;
            record.0[UNIT_SPECIALTY_OFFSET] = unit.specialty;
            record.0[UNIT_ABOVE_OFFSET..UNIT_ABOVE_OFFSET + 2]
                .copy_from_slice(&unit.above.to_le_bytes());
            record.0[UNIT_BELOW_OFFSET..UNIT_BELOW_OFFSET + 2]
                .copy_from_slice(&unit.below.to_le_bytes());
        }
        for (kind, unit_type) in game.unit_types.iter_mut().enumerate() {
            unit_type.0[UNIT_TYPE_ATTACK_OFFSET] = self.type_attack[kind];
            unit_type.0[UNIT_TYPE_DEFENCE_OFFSET] = self.type_defence[kind];
            unit_type.0[UNIT_TYPE_HOLDS_OFFSET] = self.type_holds[kind];
            unit_type.0[UNIT_TYPE_HAMMERS_OFFSET] = self.type_hammers[kind];
        }
        for (nation, father_bits) in game.nations.iter_mut().zip(self.father_bits) {
            nation.0[NATION_FATHER_BITS_OFFSET..NATION_FATHER_BITS_OFFSET + FATHER_BYTES]
                .copy_from_slice(&father_bits);
        }
        game
    }
}

/// Joins the units of each chain to each other, the first of a chain on top.
fn units_chained(mut units: [StackUnit; STACK_UNIT_COUNT], chains: &[&[usize]]) -> [StackUnit; 8] {
    for chain in chains {
        for pair in chain.windows(2) {
            units[pair[0]].below = pair[1] as i16;
            units[pair[1]].above = pair[0] as i16;
        }
    }
    units
}

/// How the eight units are joined: all on one square, on two squares, and each alone.
const CHAIN_ARRANGEMENTS: [&[&[usize]]; 3] = [
    &[&[3, 1, 4, 0, 6, 2, 7, 5]],
    &[&[2, 5, 0, 7, 1], &[6, 3, 4]],
    &[],
];

/// A land square, an ocean square, off the map, and the map's border.
const UNIT_PLACES: [(u8, u8); 4] = [(2, 2), (6, 3), (OFF_MAP, OFF_MAP), (0, 3)];

/// Eight units of the given kinds. `variant` moves each unit's place, specialty, damage,
/// cargo and owner along, so that over the variants every kind meets every mix of them.
fn stack_case(kinds: [u8; STACK_UNIT_COUNT], variant: usize, chains: &[&[usize]]) -> StackCase {
    const VETERAN_SOLDIER: u8 = 21;
    const EXPERT_FARMER: u8 = 0;
    const DAMAGED: u8 = 0x80;
    const FLAG_ABOVE_OWNER: u8 = 0x40;
    const ATTACKS: [u8; 4] = [0, 1, 2, 5];
    const HOLDS: [u8; 6] = [2, 4, 6, 1, 3, 5];
    /// Francis Drake is father 13; the second and the fourth nation have him.
    const DRAKE_BITS: [u8; FATHER_BYTES] = [0, 0x20, 0, 0];

    let units = std::array::from_fn(|unit| {
        let turn = unit + variant;
        let (x, y) = UNIT_PLACES[turn % UNIT_PLACES.len()];
        StackUnit {
            x,
            y,
            kind: kinds[unit],
            owner_and_flags: (turn % 4) as u8 | FLAG_ABOVE_OWNER,
            condition: if (unit / 2 + variant).is_multiple_of(2) {
                DAMAGED
            } else {
                0
            },
            cargo_count: (turn % 3) as u8,
            specialty: if turn.is_multiple_of(2) {
                VETERAN_SOLDIER
            } else {
                EXPERT_FARMER
            },
            ..StackUnit::ALONE_AT_ORIGIN
        }
    });
    StackCase {
        units: units_chained(units, chains),
        type_attack: std::array::from_fn(|kind| ATTACKS[(kind + variant) % ATTACKS.len()]),
        type_defence: std::array::from_fn(|kind| (kind % 5) as u8 + 1),
        type_holds: std::array::from_fn(|kind| HOLDS[(kind + variant) % HOLDS.len()]),
        type_hammers: std::array::from_fn(|kind| (kind * 9 + 1) as u8),
        father_bits: [[0; FATHER_BYTES], DRAKE_BITS, [0; FATHER_BYTES], DRAKE_BITS],
    }
}

/// Every kind of unit in three squads, and a squad of the kinds the tallies single out,
/// each in every variant and joined in every arrangement.
fn stack_cases() -> Vec<StackCase> {
    const SQUADS: [[u8; STACK_UNIT_COUNT]; 4] = [
        [0, 1, 2, 3, 4, 5, 6, 7],
        [8, 9, 10, 11, 12, 13, 14, 15],
        [16, 17, 18, 19, 20, 21, 22, 23],
        [1, 4, 16, 16, 13, 11, 6, 18],
    ];
    const VARIANT_COUNT: usize = 4;

    let mut cases = Vec::new();
    for kinds in SQUADS {
        for variant in 0..VARIANT_COUNT {
            cases.extend(CHAIN_ARRANGEMENTS.map(|chains| stack_case(kinds, variant, chains)));
        }
    }
    cases
}

/// Each stack case, started from each of its units and from no unit, with every tally the
/// routine knows and the numbers around and between them.
///
/// Left out: unit kinds past the last, whose numbers would be read outside the table of
/// unit types.
#[test]
fn stack_check_matches_the_original() {
    let tallies = (-1..=15).chain([100]);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for tally in tallies {
        for case in stack_cases() {
            for unit in NO_UNIT..STACK_UNIT_COUNT as i16 {
                oracle_input.extend(case.oracle_input());
                extend_with_i16s(&mut oracle_input, &[unit, tally]);
                let mut game = case.game();
                let total = stack_check(&mut game, unit, tally);
                extend_with_i16s(&mut ported_results, &[total]);
                extend_with_i16s(&mut ported_results, &game.combat.flags);
                extend_with_i16s(&mut ported_results, &game.combat.base_strengths);
            }
        }
    }
    assert_matches_original("stack_check", &oracle_input, &ported_results);
}

/// A map as wide as a plane allows, so that columns past 127 are on it.
const WIDE_MAP: MapSize = MapSize {
    width: 200,
    height: 20,
};

/// A unit on every square of the small map, one column and row past it, and off the map;
/// then on squares of a wide map in columns past 127, where a column read as a signed byte
/// would be off the map.
#[test]
fn get_unit_region_matches_the_original() {
    const UNIT: i16 = 0;
    const KINDS: [u8; STACK_UNIT_COUNT] = [0; STACK_UNIT_COUNT];

    let small_map_coordinates = (0..=8).chain([OFF_MAP]);
    let mut squares = Vec::new();
    for y in small_map_coordinates.clone() {
        for x in small_map_coordinates.clone() {
            squares.push((SMALL_MAP_WITH_PLACES, x, y));
        }
    }
    for y in 1..WIDE_MAP.height as u8 {
        for x in (128..WIDE_MAP.width as u8).step_by(7) {
            squares.push((WIDE_MAP, x, y));
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (map_size, x, y) in squares {
        let mut case = stack_case(KINDS, 0, &[]);
        case.units[UNIT as usize].x = x;
        case.units[UNIT as usize].y = y;
        oracle_input.extend(case.oracle_input());
        extend_with_i16s(&mut oracle_input, &[UNIT, map_size.width, map_size.height]);
        let mut game = case.game();
        game.map_size = map_size;
        extend_with_i16s(&mut ported_results, &[get_unit_region(&game, UNIT)]);
    }
    assert_matches_original("get_unit_region", &oracle_input, &ported_results);
}

/// Each unit of eight picked up: from the top, the middle and the bottom of a square, and
/// standing alone, on land, on the ocean, on the border and off the map.
#[test]
fn pick_up_unit_matches_the_original() {
    const KINDS: [u8; STACK_UNIT_COUNT] = [0, 1, 2, 3, 13, 14, 15, 16];
    const VARIANT_COUNT: usize = 4;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chains in CHAIN_ARRANGEMENTS {
        for variant in 0..VARIANT_COUNT {
            let case = stack_case(KINDS, variant, chains);
            for unit in 0..STACK_UNIT_COUNT as i16 {
                oracle_input.extend(case.oracle_input());
                extend_with_i16s(&mut oracle_input, &[unit]);
                let mut game = case.game();
                pick_up_unit(&mut game, unit);
                for record in &game.units.records[..STACK_UNIT_COUNT] {
                    ported_results.extend(record.0);
                }
                ported_results.extend(&game.map.features[..SMALL_MAP_BYTES]);
            }
        }
    }
    assert_matches_original("pick_up_unit", &oracle_input, &ported_results);
}

const LISTED_PLACE_COUNT: usize = 6;
const HEADER_VIEW_NATION_OFFSET: usize = 22;
const HEADER_SETTLEMENT_COUNT_OFFSET: usize = 26;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;
const COLONY_NATION_OFFSET: usize = 26;
const COLONY_STATUS_OFFSET: usize = 28;
const SETTLEMENT_OWNER_OFFSET: usize = 2;
const PLACE_X_OFFSET: usize = 0;
const PLACE_Y_OFFSET: usize = 1;

#[derive(Clone, Copy)]
struct Place {
    x: u8,
    y: u8,
    owner: u8,
    status: u8,
}

#[derive(Clone, Copy)]
struct NearestCase {
    places: [Place; LISTED_PLACE_COUNT],
    count: i16,
    x: i16,
    y: i16,
    nation: i16,
    land: i16,
    view_nation: i16,
    controls: [i8; EUROPEAN_NATION_COUNT],
}

impl NearestCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        input.extend(small_map_terrain());
        input.extend(small_map_continents());
        for place in self.places {
            input.extend([place.x, place.y, place.owner, place.status]);
        }
        extend_with_i16s(
            &mut input,
            &[
                self.count,
                self.x,
                self.y,
                self.nation,
                self.land,
                self.view_nation,
            ],
        );
        input.extend(self.controls.map(|control| control as u8));
        input
    }

    fn game(&self) -> Game {
        let mut game = game_with_small_map();
        set_header_i16(&mut game, HEADER_VIEW_NATION_OFFSET, self.view_nation);
        for (nation_text, control) in game.nation_texts.iter_mut().zip(self.controls) {
            nation_text.set_control(NationControl(control));
        }
        game.nearest_distance = NOT_SET;
        game
    }
}

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

/// Six places: two on the same square, so the later one wins the tie; one on a square of
/// ocean; one on the map's border; owners that repeat; and ports and others.
fn places_owned_by(owners: [u8; LISTED_PLACE_COUNT]) -> [Place; LISTED_PLACE_COUNT] {
    const SQUARES: [(u8, u8); LISTED_PLACE_COUNT] =
        [(1, 1), (2, 6), (5, 2), (1, 5), (1, 1), (0, 0)];
    const STATUSES: [u8; LISTED_PLACE_COUNT] = [0x40, 0x00, 0x40, 0x41, 0xbf, 0xff];

    std::array::from_fn(|place| Place {
        x: SQUARES[place].0,
        y: SQUARES[place].1,
        owner: owners[place],
        status: STATUSES[place],
    })
}

/// No, one, some and all of the places existing; squares on the map, on its border and off
/// it; each of the given nations; and no body of land, each one of the map, the request for
/// ports on the square's own, and bodies no place is on.
fn nearest_cases(owners: [u8; LISTED_PLACE_COUNT], nations: [i16; 6]) -> Vec<NearestCase> {
    const COUNTS: [i16; 4] = [0, 1, 3, 6];
    const SQUARES: [(i16, i16); 7] = [(1, 1), (3, 3), (6, 5), (0, 0), (7, 7), (-3, 4), (20, 20)];
    const LANDS: [i16; 7] = [-1, 1, 2, 3, -2, 0, 7];
    const VIEWS: [(i16, [i8; EUROPEAN_NATION_COUNT]); 2] = [(0, [0, 1, 1, 1]), (1, [1, 1, 0, 2])];

    let mut cases = Vec::new();
    for count in COUNTS {
        for (x, y) in SQUARES {
            for nation in nations {
                for land in LANDS {
                    cases.extend(VIEWS.map(|(view_nation, controls)| NearestCase {
                        places: places_owned_by(owners),
                        count,
                        x,
                        y,
                        nation,
                        land,
                        view_nation,
                        controls,
                    }));
                }
            }
        }
    }
    cases
}

/// Colonies of three nations, asked for with no nation, each of them, a nation with none,
/// and a number whose low byte is a nation.
#[test]
fn find_close_colony_matches_the_original() {
    const OWNERS: [u8; LISTED_PLACE_COUNT] = [0, 1, 0, 2, 1, 0];
    const NATIONS: [i16; 6] = [-1, 0, 1, 2, 3, 0x101];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in nearest_cases(OWNERS, NATIONS) {
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        set_header_i16(&mut game, HEADER_COLONY_COUNT_OFFSET, case.count);
        for (colony, place) in game.colonies.iter_mut().zip(case.places) {
            colony.0[PLACE_X_OFFSET] = place.x;
            colony.0[PLACE_Y_OFFSET] = place.y;
            colony.0[COLONY_NATION_OFFSET] = place.owner;
            colony.0[COLONY_STATUS_OFFSET] = place.status;
        }
        game.current.are_grid_marks_done = true;

        let found = find_close_colony(&mut game, case.x, case.y, case.nation, case.land);

        let current = game.current;
        extend_with_i16s(
            &mut ported_results,
            &[
                found,
                game.nearest_distance,
                current.colony_requested,
                current.colony_record as i16,
            ],
        );
        ported_results.push(u8::from(current.is_colony_of_viewing_player));
        ported_results.push(u8::from(current.are_grid_marks_done));
    }
    assert_matches_original("find_close_colony", &oracle_input, &ported_results);
}

const SETTLER_UNIT: usize = 2;
const REGION_COUNT: usize = 16;
const CENSUS_SPREAD_COUNT: usize = 3;
const HEADER_TURN_COUNTER_OFFSET: usize = 14;
const NATION_FOUNDED_OFFSET: usize = 70;

/// What a power's computer player knows of the power when it judges a founder.
#[derive(Clone, Copy)]
struct PowerStanding {
    colony_count: u8,
    population: u8,
    cargo_capacity: u8,
    colonies_with_room: i8,
    average_colony_size: i16,
    expansion: i8,
}

/// A power with no colony; one with colonies and none with room; one that wants no other
/// colony; and one that does. The first two have the flat wish of `build_another_colony`.
const POWER_STANDINGS: [PowerStanding; 4] = [
    PowerStanding {
        colony_count: 0,
        population: 9,
        cargo_capacity: 4,
        colonies_with_room: 1,
        average_colony_size: 3,
        expansion: 1,
    },
    PowerStanding {
        colony_count: 2,
        population: 9,
        cargo_capacity: 4,
        colonies_with_room: 0,
        average_colony_size: 5,
        expansion: -1,
    },
    PowerStanding {
        colony_count: 2,
        population: 2,
        cargo_capacity: 0,
        colonies_with_room: 1,
        average_colony_size: 9,
        expansion: 0,
    },
    PowerStanding {
        colony_count: 3,
        population: 30,
        cargo_capacity: 8,
        colonies_with_room: 2,
        average_colony_size: 9,
        expansion: 2,
    },
];

/// The nation asked about has the standing numbered `standing_of_nation`, and each other
/// power one of the other three, so that reading the wrong power's shows.
fn standing_of_each_power(nation: i16, standing_of_nation: usize) -> [PowerStanding; 4] {
    std::array::from_fn(|power| {
        let places_after_nation = (power + 4 - nation as usize) % 4;
        POWER_STANDINGS[(standing_of_nation + places_after_nation) % 4]
    })
}

/// A unit of each kind the routine tells apart and of one it does not, and colonists of
/// every speciality it tells apart: untrained ones, trained ones, a convert, and a
/// speciality below nought.
const SETTLERS: [(u8, i8); 13] = [
    (0, 0),
    (0, 20),
    (0, 24),
    (0, 25),
    (0, 26),
    (0, 27),
    (0, 28),
    (0, -1),
    (1, 27),
    (2, 27),
    (3, 0),
    (4, 5),
    (19, 27),
];

/// Gives `visit` each settler case: what the oracle reads for it, the game it describes, its
/// nation, its body of land, and which standing the nation has.
///
/// Each settler of each nation, on squares near colonies and far from them, with no colony
/// on the map, some and all six, for no body of land, bodies with and without a colony of
/// the nation, and the request for ports; for each standing of the nation; and for a count
/// of turns above and below the count its record keeps as `founded`.
///
/// Left out: counts of turns whose difference does not fit 16 bits, which wraps in the 1995
/// program and not in the oracle's wider `int`; and a leader whose expansion is 4, for whom
/// `build_another_colony` divides by nought.
fn for_each_settler_case(mut visit: impl FnMut(&[u8], Game, i16, i16, usize)) {
    const OWNERS: [u8; LISTED_PLACE_COUNT] = [0, 1, 0, 2, 1, 0];
    const COUNTS: [i16; 3] = [0, 3, 6];
    const SQUARES: [(u8, u8); 5] = [(1, 1), (6, 5), (0, 0), (7, 7), (4, 5)];
    const LANDS: [i16; 4] = [-1, 1, 3, -2];
    const TURNS_AND_FOUNDED: [(i16, i16); 2] = [(100, 20), (5, 300)];

    for count in COUNTS {
        for (x, y) in SQUARES {
            for nation in 0..4i16 {
                for land in LANDS {
                    let nearest_case = NearestCase {
                        places: places_owned_by(OWNERS),
                        count,
                        x: i16::from(x),
                        y: i16::from(y),
                        nation,
                        land,
                        view_nation: 0,
                        controls: [0, 1, 1, 1],
                    };
                    for standing_of_nation in 0..POWER_STANDINGS.len() {
                        let standings = standing_of_each_power(nation, standing_of_nation);
                        for (turn_counter, founded) in TURNS_AND_FOUNDED {
                            for (kind, specialty) in SETTLERS {
                                let mut case_input = nearest_case.oracle_input();
                                case_input.extend([kind, specialty as u8]);
                                extend_with_i16s(&mut case_input, &[turn_counter, founded]);
                                case_input.extend(standings.map(|power| power.colony_count));
                                case_input.extend(standings.map(|power| power.population));
                                case_input.extend(standings.map(|power| power.cargo_capacity));
                                case_input
                                    .extend(standings.map(|power| power.colonies_with_room as u8));
                                extend_with_i16s(
                                    &mut case_input,
                                    &standings.map(|power| power.average_colony_size),
                                );
                                for power in standings {
                                    case_input.extend([0, power.expansion as u8, 0, 0]);
                                }

                                let mut game = nearest_case.game();
                                set_header_i16(&mut game, HEADER_COLONY_COUNT_OFFSET, count);
                                set_header_i16(&mut game, HEADER_TURN_COUNTER_OFFSET, turn_counter);
                                for (colony, place) in
                                    game.colonies.iter_mut().zip(nearest_case.places)
                                {
                                    colony.0[PLACE_X_OFFSET] = place.x;
                                    colony.0[PLACE_Y_OFFSET] = place.y;
                                    colony.0[COLONY_NATION_OFFSET] = place.owner;
                                    colony.0[COLONY_STATUS_OFFSET] = place.status;
                                }
                                let settler = &mut game.units.records[SETTLER_UNIT].0;
                                settler[UNIT_X_OFFSET] = x;
                                settler[UNIT_Y_OFFSET] = y;
                                settler[UNIT_KIND_OFFSET] = kind;
                                settler[UNIT_SPECIALTY_OFFSET] = specialty as u8;
                                game.nations[nation as usize].0
                                    [NATION_FOUNDED_OFFSET..NATION_FOUNDED_OFFSET + 2]
                                    .copy_from_slice(&founded.to_le_bytes());
                                game.standings.colony_counts =
                                    standings.map(|power| power.colony_count);
                                game.standings.populations =
                                    standings.map(|power| power.population);
                                game.standings.cargo_capacities =
                                    standings.map(|power| power.cargo_capacity);
                                game.standings.colonies_with_room =
                                    standings.map(|power| power.colonies_with_room);
                                game.standings.average_colony_sizes =
                                    standings.map(|power| power.average_colony_size);
                                game.leader_traits = standings
                                    .map(|power| LeaderTraits([0, power.expansion as u8, 0, 0]));
                                game.current.colony_requested = NOT_SET;

                                visit(&case_input, game, nation, land, standing_of_nation);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn unit_build_factor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for_each_settler_case(|case_input, mut game, nation, land, _| {
        oracle_input.extend(case_input);
        let points = unit_build_factor(&mut game, nation, SETTLER_UNIT as i16, land);
        extend_with_i16s(
            &mut ported_results,
            &[points, game.nearest_distance, game.current.colony_requested],
        );
    });
    assert_matches_original("unit_build_factor", &oracle_input, &ported_results);
}

/// A census of the bodies of land that differs with `spread`: bodies with no place, with
/// only settlements, with only another nation's colonies and with more places than room.
fn region_census(spread: usize) -> RegionCensus {
    const SIZES: [i16; REGION_COUNT] = [
        0, 11, 12, 13, 23, 24, 25, 36, 48, 120, 1200, -1, -12, -13, 35, 60,
    ];
    RegionCensus {
        sizes: SIZES,
        settlement_counts: std::array::from_fn(|region| ((region + spread) % 4) as u8),
        colony_counts: std::array::from_fn(|nation| {
            std::array::from_fn(|region| {
                let has_colonies = (region / 2 + nation + spread).is_multiple_of(5);
                if has_colonies {
                    (1 + nation + spread) as u8
                } else {
                    0
                }
            })
        }),
        ..RegionCensus::BLANK
    }
}

fn extend_with_census(bytes: &mut Vec<u8>, census: &RegionCensus) {
    extend_with_i16s(bytes, &census.sizes);
    bytes.extend(census.settlement_counts);
    bytes.extend(census.colony_counts.as_flattened());
}

/// The settler cases of `unit_build_factor`, whose unit stands on land of the first body,
/// on land of the fourth whose column and row exchanged are ocean, on ocean and on the
/// map's border; each with a census of the bodies of land that changes
/// with the standing of the nation. The body of land a settler case names is not used: the
/// routine takes the one under the unit.
///
/// Left out: what the settler cases leave out.
#[test]
fn unit_build_another_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for_each_settler_case(|case_input, mut game, nation, _, variant| {
        game.regions = region_census(variant % CENSUS_SPREAD_COUNT);
        oracle_input.extend(case_input);
        extend_with_census(&mut oracle_input, &game.regions);
        let wish = unit_build_another(&mut game, nation, SETTLER_UNIT as i16);
        extend_with_i16s(
            &mut ported_results,
            &[wish, game.nearest_distance, game.current.colony_requested],
        );
    });
    assert_matches_original("unit_build_another", &oracle_input, &ported_results);
}

/// Settlements of four tribes, asked for with no nation, each of three of them, a tribe
/// with none, and a number whose low byte is a tribe's nation. The request for ports is
/// only another negative number here.
#[test]
fn find_close_village_matches_the_original() {
    const OWNERS: [u8; LISTED_PLACE_COUNT] = [4, 5, 4, 6, 5, 11];
    const NATIONS: [i16; 6] = [-1, 4, 5, 6, 9, 0x105];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in nearest_cases(OWNERS, NATIONS) {
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        set_header_i16(&mut game, HEADER_SETTLEMENT_COUNT_OFFSET, case.count);
        for (settlement, place) in game.settlements.iter_mut().zip(case.places) {
            settlement.0[PLACE_X_OFFSET] = place.x;
            settlement.0[PLACE_Y_OFFSET] = place.y;
            settlement.0[SETTLEMENT_OWNER_OFFSET] = place.owner;
        }
        game.current.settlement_requested = NOT_SET;
        game.current.settlement_record = SETTLEMENT_RECORD_BEFORE;
        set_tribe(&mut game, TRIBE_BEFORE);

        let found = find_close_village(&mut game, case.x, case.y, case.nation, case.land);

        let current = game.current;
        extend_with_i16s(
            &mut ported_results,
            &[
                found,
                game.nearest_distance,
                current.settlement_requested,
                current.settlement_record as i16,
                current.tribe_requested,
                current.tribe_nation,
                current.tribe_record as i16,
            ],
        );
    }
    assert_matches_original("find_close_village", &oracle_input, &ported_results);
}

fn assert_holder_matches(routine: &str, holder_of_square: fn(&Game, i16, i16) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (square, are_planes_locked) in squares_and_lock_states() {
        extend_with_i16s(&mut oracle_input, &square_arguments(square));
        extend_with_i16s(&mut oracle_input, &[are_planes_locked]);
        let game = game_with_patterned_planes(square.map_size);
        extend_with_i16s(
            &mut ported_results,
            &[holder_of_square(&game, square.x, square.y)],
        );
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// The four readers of who holds a square, on every square of three maps and around them.
/// The patterned planes give every mix of feature bits and every owner.
#[test]
fn is_city_matches_the_original() {
    assert_holder_matches("is_city", planes::is_city);
}

#[test]
fn is_colony_matches_the_original() {
    assert_holder_matches("is_colony", planes::is_colony);
}

#[test]
fn is_village_matches_the_original() {
    assert_holder_matches("is_village", planes::is_village);
}

#[test]
fn is_unit_matches_the_original() {
    assert_holder_matches("is_unit", planes::is_unit);
}

const NATION_TREATIES_OFFSET: usize = 52;
const HOSTILITY_FLAG: u8 = 0x40;

/// Each European nation asking about squares inside the border, on it and off the map;
/// the square having a road, a plowed field, both, neither and every other feature; held
/// by each European power, a tribe and nobody; with two tables of treaties in which a
/// nation's treaty with another differs from the other's with it, some having only the flag
/// the routine looks for and the rest every flag but it.
#[test]
fn is_hostile_matches_the_original() {
    const FEATURES: [u8; 7] = [0x00, 0x08, 0x40, 0x48, 0xb7, 0xff, 0x01];
    const CONTINENTS: [u8; 6] = [0x01, 0x12, 0x21, 0x3f, 0x41, 0xf1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for square in squares_to_change() {
        for table in 0..2 {
            let treaties: [[u8; EUROPEAN_NATION_COUNT]; EUROPEAN_NATION_COUNT] =
                std::array::from_fn(|holder| {
                    std::array::from_fn(|other| {
                        if (3 * holder + other + table) % 4 < 2 {
                            HOSTILITY_FLAG
                        } else {
                            !HOSTILITY_FLAG
                        }
                    })
                });
            for nation in 0..EUROPEAN_NATION_COUNT as i16 {
                for feature in FEATURES {
                    for continent in CONTINENTS {
                        extend_with_i16s(&mut oracle_input, &square_arguments(square));
                        extend_with_i16s(
                            &mut oracle_input,
                            &[nation, i16::from(feature), i16::from(continent)],
                        );
                        oracle_input.extend(treaties.concat());
                        let mut game = game_with_patterned_planes(square.map_size);
                        if square.is_on_the_map() {
                            let position = (square.x + square.y * square.map_size.width) as usize;
                            game.map.features[position] = feature;
                            game.map.continents[position] = continent;
                        }
                        for (record, treaties_of_nation) in game.nations.iter_mut().zip(treaties) {
                            record.0[NATION_TREATIES_OFFSET
                                ..NATION_TREATIES_OFFSET + EUROPEAN_NATION_COUNT]
                                .copy_from_slice(&treaties_of_nation);
                        }
                        extend_with_i16s(
                            &mut ported_results,
                            &[planes::is_hostile(&game, square.x, square.y, nation)],
                        );
                    }
                }
            }
        }
    }
    assert_matches_original("is_hostile", &oracle_input, &ported_results);
}

/// Every terrain byte on one square, and a spread of them on and around the small map.
#[test]
fn is_forest_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in terrain_cases() {
        oracle_input.extend(case.oracle_input());
        let game = case.game();
        ported_results.push(u8::from(planes::is_forest(
            &game,
            case.square.x,
            case.square.y,
        )));
    }
    assert_matches_original("is_forest", &oracle_input, &ported_results);
}

/// Squares inside the border, on it and off the map, given each nation, nobody, and numbers
/// wider than four bits.
#[test]
fn owner_set_matches_the_original() {
    const NATIONS: [i16; 9] = [0, 1, 3, 4, 11, 15, 16, -1, 0x1f7];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for square in squares_to_change() {
        for nation in NATIONS {
            extend_with_i16s(&mut oracle_input, &square_arguments(square));
            extend_with_i16s(&mut oracle_input, &[nation]);
            let mut game = game_with_patterned_planes(square.map_size);
            planes::owner_set(&mut game, square.x, square.y, nation);
            ported_results.extend(&game.map.continents);
        }
    }
    assert_matches_original("owner_set", &oracle_input, &ported_results);
}

/// Every square of a map of twenty by twenty and one column and row around it, so that
/// every place in a block of four by four and several blocks are seen; with no seed, small
/// seeds, a negative one and the largest; on land nobody holds, land somebody holds, and
/// arctic, ocean and sea lane nobody holds, with and without flags above the terrain kind.
#[test]
fn lost_city_at_matches_the_original() {
    const MAP: MapSize = MapSize {
        width: 20,
        height: 20,
    };
    const SEEDS: [i16; 6] = [0, 1, 2, 77, -300, i16::MAX];
    const NOBODYS_LAND: u8 = 0xf1;
    const SOMEBODYS_LAND: u8 = 0x21;
    const GROUNDS: [(u8, u8); 7] = [
        (GRASSLAND, NOBODYS_LAND),
        (GRASSLAND | 0xc0, NOBODYS_LAND),
        (23, NOBODYS_LAND),
        (GRASSLAND, SOMEBODYS_LAND),
        (24, NOBODYS_LAND),
        (OCEAN, NOBODYS_LAND),
        (SEA_LANE, NOBODYS_LAND),
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for y in -1..=MAP.height {
        for x in -1..=MAP.width {
            for seed in SEEDS {
                for (terrain, continent) in GROUNDS {
                    let square = Square {
                        map_size: MAP,
                        x,
                        y,
                    };
                    extend_with_i16s(&mut oracle_input, &square_arguments(square));
                    extend_with_i16s(
                        &mut oracle_input,
                        &[i16::from(terrain), i16::from(continent), seed],
                    );
                    let mut game = game_with_patterned_planes(MAP);
                    if square.is_on_the_map() {
                        let position = (x + y * MAP.width) as usize;
                        game.map.terrain[position] = terrain;
                        game.map.continents[position] = continent;
                    }
                    game.scenery_seed = seed;
                    ported_results.push(u8::from(planes::lost_city_at(&game, x, y)));
                }
            }
        }
    }
    assert_matches_original("lost_city_at", &oracle_input, &ported_results);
}

const SETTLEMENT_FEATURE: u8 = 0x02;

/// Six settlements, two of them on one square so the earlier is found, one on the border;
/// with none, one, some and all of them existing; asked about every square of the small map
/// and around it. The map marks a settlement on two squares of every three, and the owner
/// changes from square to square, so settlements stand on squares the map marks as a
/// tribe's, as a European power's and not at all.
#[test]
fn find_village_matches_the_original() {
    const VILLAGE_SQUARES: [(u8, u8); LISTED_PLACE_COUNT] =
        [(1, 1), (2, 6), (5, 2), (1, 5), (1, 1), (0, 0)];
    const COUNTS: [i16; 4] = [0, 1, 3, 6];

    let features: [u8; SMALL_MAP_BYTES] = std::array::from_fn(|position| {
        let marks_settlement = !(position % 8 + position / 8).is_multiple_of(3);
        if marks_settlement {
            SETTLEMENT_FEATURE | 0x80
        } else {
            !SETTLEMENT_FEATURE
        }
    });
    let mut continents = small_map_continents();
    for (x, y) in [(1, 1), (2, 6), (1, 5)] {
        continents[x + y * 8] = 0x51;
    }
    continents[5 + 2 * 8] = 0x21;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for count in COUNTS {
        for y in -1..=8 {
            for x in -1..=8 {
                oracle_input.extend(features);
                oracle_input.extend(continents);
                for (village_x, village_y) in VILLAGE_SQUARES {
                    oracle_input.extend([village_x, village_y]);
                }
                extend_with_i16s(&mut oracle_input, &[count, x, y]);
                let mut game = game_with_patterned_planes(SMALL_MAP_WITH_PLACES);
                game.map.features[..SMALL_MAP_BYTES].copy_from_slice(&features);
                game.map.continents[..SMALL_MAP_BYTES].copy_from_slice(&continents);
                set_header_i16(&mut game, HEADER_SETTLEMENT_COUNT_OFFSET, count);
                for (settlement, (village_x, village_y)) in
                    game.settlements.iter_mut().zip(VILLAGE_SQUARES)
                {
                    settlement.0[PLACE_X_OFFSET] = village_x;
                    settlement.0[PLACE_Y_OFFSET] = village_y;
                }
                extend_with_i16s(&mut ported_results, &[find_village(&game, x, y)]);
            }
        }
    }
    assert_matches_original("find_village", &oracle_input, &ported_results);
}

fn extend_with_units_and_features(results: &mut Vec<u8>, game: &Game) {
    for record in &game.units.records[..STACK_UNIT_COUNT] {
        results.extend(record.0);
    }
    results.extend(&game.map.features[..SMALL_MAP_BYTES]);
}

/// Each unit of eight sent to the bottom: from the top, the middle and the bottom of a
/// square, and standing alone, on land, on the ocean, on the border and off the map.
#[test]
fn move_to_bottom_matches_the_original() {
    const KINDS: [u8; STACK_UNIT_COUNT] = [0, 1, 2, 3, 13, 14, 15, 16];
    const VARIANT_COUNT: usize = 4;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chains in CHAIN_ARRANGEMENTS {
        for variant in 0..VARIANT_COUNT {
            let case = stack_case(KINDS, variant, chains);
            for unit in 0..STACK_UNIT_COUNT as i16 {
                oracle_input.extend(case.oracle_input());
                extend_with_i16s(&mut oracle_input, &[unit]);
                let mut game = case.game();
                move_to_bottom(&mut game, unit);
                extend_with_units_and_features(&mut ported_results, &game);
            }
        }
    }
    assert_matches_original("move_to_bottom", &oracle_input, &ported_results);
}

const UNIT_HOME_OFFSET: usize = 6;
const HEADER_SELECTED_UNIT_OFFSET: usize = 18;
const HEADER_UNIT_COUNT_OFFSET: usize = 28;
const SETTLEMENT_FLAGS_OFFSET: usize = 3;
const SETTLEMENT_FLAGS_BEFORE: u8 = 0x80;

const HOMES: [i8; STACK_UNIT_COUNT] = [0, -1, 5, 7, -128, 2, 2, 4];
const UNITS_OF_NATIONS: [u8; EUROPEAN_NATION_COUNT] = [5, 0, 255, 9];

/// A stack case whose units have homes, with a count of units, a selected unit and each
/// nation's count of units.
struct RemovalCase {
    stack: StackCase,
    unit: i16,
    unit_count: i16,
    selected_unit: i16,
}

impl RemovalCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.stack.oracle_input();
        extend_with_i16s(
            &mut input,
            &[self.unit, self.unit_count, self.selected_unit],
        );
        input.extend(HOMES.map(|home| home as u8));
        input.extend(UNITS_OF_NATIONS);
        input
    }

    fn game(&self) -> Game {
        let mut game = self.stack.game();
        for (record, home) in game.units.records.iter_mut().zip(HOMES) {
            record.0[UNIT_HOME_OFFSET] = home as u8;
        }
        for settlement in &mut game.settlements[..STACK_UNIT_COUNT] {
            settlement.0[SETTLEMENT_FLAGS_OFFSET] = SETTLEMENT_FLAGS_BEFORE;
        }
        set_header_i16(&mut game, HEADER_UNIT_COUNT_OFFSET, self.unit_count);
        set_header_i16(&mut game, HEADER_SELECTED_UNIT_OFFSET, self.selected_unit);
        game.standings.unit_counts = UNITS_OF_NATIONS;
        game
    }
}

fn extend_with_removal_answer(results: &mut Vec<u8>, game: &Game) {
    extend_with_units_and_features(results, game);
    extend_with_i16s(
        results,
        &[game.header.unit_count(), game.header.selected_unit()],
    );
    results.extend(game.standings.unit_counts);
    for settlement in &game.settlements[..STACK_UNIT_COUNT] {
        results.push(settlement.0[SETTLEMENT_FLAGS_OFFSET]);
    }
}

/// Each unit of eight and no unit deleted, joined in every arrangement, with all eight
/// units existing, seven, three and none; with no unit selected, the first, the deleted
/// one and those around it, and the last; the units being European powers' in two variants
/// and tribes' in two, with homes that are settlements and no home; and a nation's count of
/// units at nought, so that it wraps. Where each unit stands alone, one of them still names
/// another as the unit above and below it, though that one does not name it back.
///
/// Left out: a count of units past the eight the oracle answers with, and a home past the
/// table of settlements, which the port refuses.
#[test]
fn delete_unit_matches_the_original() {
    const KINDS: [u8; STACK_UNIT_COUNT] = [0, 1, 2, 3, 13, 14, 15, 16];
    const VARIANT_COUNT: usize = 4;
    const UNIT_COUNTS: [i16; 4] = [8, 7, 3, 0];
    const TRIBE_FLAG: u8 = 0x04;
    const STRAY_UNIT: usize = 7;
    const UNIT_THE_STRAY_NAMES: i16 = 2;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chains in CHAIN_ARRANGEMENTS {
        for variant in 0..VARIANT_COUNT {
            let mut case = stack_case(KINDS, variant, chains);
            if chains.is_empty() {
                case.units[STRAY_UNIT].above = UNIT_THE_STRAY_NAMES;
                case.units[STRAY_UNIT].below = UNIT_THE_STRAY_NAMES;
            }
            let are_units_tribes = variant >= 2;
            if are_units_tribes {
                for unit in &mut case.units {
                    unit.owner_and_flags |= TRIBE_FLAG;
                }
            }
            for unit in NO_UNIT..STACK_UNIT_COUNT as i16 {
                for unit_count in UNIT_COUNTS {
                    for selected_unit in [0, 1, unit - 1, unit, unit + 1, 7] {
                        let removal = RemovalCase {
                            stack: case,
                            unit,
                            unit_count,
                            selected_unit,
                        };
                        oracle_input.extend(removal.oracle_input());
                        let mut game = removal.game();
                        delete_unit(&mut game, unit);
                        extend_with_removal_answer(&mut ported_results, &game);
                    }
                }
            }
        }
    }
    assert_matches_original("delete_unit", &oracle_input, &ported_results);
}

const TREATY_BYTES_WITH_EUROPEANS: usize = 4;
const TREATIES_BEFORE: [[u8; TREATY_BYTES_WITH_EUROPEANS]; EUROPEAN_NATION_COUNT] = [
    [0x00, 0xff, 0x0b, 0x60],
    [0x6b, 0x04, 0x94, 0x01],
    [0x02, 0x08, 0x20, 0x40],
    [0xf4, 0x9f, 0x10, 0x80],
];
const CONTROLS_BEFORE: [i8; EUROPEAN_NATION_COUNT] = [0, 1, 2, -3];

/// Each European power taken out, with the units joined in every arrangement and owned by
/// the four powers in turn, by tribes, and all by the power itself; with all eight units
/// existing, seven, three and none, and the selected unit none, the first and the last; the
/// two sides of the war being every pair of powers, the power itself included. Every treaty
/// a power holds with another starts with a different set of terms, and the powers start
/// played in every way and one in none the game knows.
///
/// Left out: sides that are not European powers, which the game never has; a nation that is
/// no European power and a count of units past the table, which the port refuses.
#[test]
fn intern_matches_the_original() {
    const KINDS: [u8; STACK_UNIT_COUNT] = [0, 1, 2, 3, 13, 14, 15, 16];
    const VARIANT_COUNT: usize = 3;
    const UNIT_COUNTS: [i16; 4] = [8, 7, 3, 0];
    const TRIBE_FLAG: u8 = 0x04;
    const OWNER_MASK: u8 = 0x0f;
    const HEADER_PLAYER_NATION_OFFSET: usize = 24;
    const HEADER_MOTHER_COUNTRY_OFFSET: usize = 82;
    const NATION_TEXT_CONTROL_OFFSET: usize = 49;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (arrangement, chains) in CHAIN_ARRANGEMENTS.into_iter().enumerate() {
        for variant in 0..VARIANT_COUNT {
            for nation in 0..EUROPEAN_NATION_COUNT as i16 {
                let mut case = stack_case(KINDS, variant + arrangement, chains);
                for unit in &mut case.units {
                    match variant {
                        1 => unit.owner_and_flags |= TRIBE_FLAG,
                        2 => {
                            unit.owner_and_flags =
                                (unit.owner_and_flags & !OWNER_MASK) | nation as u8
                        }
                        _ => {}
                    }
                }
                for unit_count in UNIT_COUNTS {
                    for selected_unit in [0, 1, 7] {
                        for player_nation in 0..EUROPEAN_NATION_COUNT as i16 {
                            for mother_country in 0..EUROPEAN_NATION_COUNT as i16 {
                                let removal = RemovalCase {
                                    stack: case,
                                    unit: nation,
                                    unit_count,
                                    selected_unit,
                                };
                                oracle_input.extend(removal.oracle_input());
                                extend_with_i16s(
                                    &mut oracle_input,
                                    &[player_nation, mother_country],
                                );
                                oracle_input.extend(TREATIES_BEFORE.concat());
                                oracle_input.extend(CONTROLS_BEFORE.map(|control| control as u8));

                                let mut game = removal.game();
                                set_header_i16(
                                    &mut game,
                                    HEADER_PLAYER_NATION_OFFSET,
                                    player_nation,
                                );
                                set_header_i16(
                                    &mut game,
                                    HEADER_MOTHER_COUNTRY_OFFSET,
                                    mother_country,
                                );
                                for (index, record) in game.nations.iter_mut().enumerate() {
                                    record.0[NATION_TREATIES_OFFSET..]
                                        [..TREATY_BYTES_WITH_EUROPEANS]
                                        .copy_from_slice(&TREATIES_BEFORE[index]);
                                    game.nation_texts[index].0[NATION_TEXT_CONTROL_OFFSET] =
                                        CONTROLS_BEFORE[index] as u8;
                                }
                                intern(&mut game, nation);
                                extend_with_removal_answer(&mut ported_results, &game);
                                for record in &game.nations {
                                    ported_results.extend(
                                        &record.0[NATION_TREATIES_OFFSET..]
                                            [..TREATY_BYTES_WITH_EUROPEANS],
                                    );
                                }
                                for text in &game.nation_texts {
                                    ported_results.push(text.0[NATION_TEXT_CONTROL_OFFSET]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("intern", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "intern marks nation 4 defeated in a table that holds 4")]
fn intern_refuses_a_nation_that_is_no_european_power() {
    intern(&mut Game::blank(), 4);
}

/// Every unit of a square removed, started from each unit of eight and from no unit, with
/// the units joined in every arrangement, all eight existing, and the selected unit the
/// first, one in the middle and the last.
///
/// Left out: fewer units existing than are joined on the square. Records past the count
/// are not moved when the table closes, so the square's links come to name stale copies,
/// the count runs down past nought and the original then copies records far outside the
/// table.
#[test]
fn kill_stack_matches_the_original() {
    const KINDS: [u8; STACK_UNIT_COUNT] = [0, 1, 2, 3, 13, 14, 15, 16];
    const VARIANT_COUNT: usize = 4;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chains in CHAIN_ARRANGEMENTS {
        for variant in 0..VARIANT_COUNT {
            for unit in NO_UNIT..STACK_UNIT_COUNT as i16 {
                for (unit_count, selected_unit) in [(8, 0), (8, 3), (8, 7)] {
                    let removal = RemovalCase {
                        stack: stack_case(KINDS, variant, chains),
                        unit,
                        unit_count,
                        selected_unit,
                    };
                    oracle_input.extend(removal.oracle_input());
                    let mut game = removal.game();
                    kill_stack(&mut game, unit);
                    extend_with_removal_answer(&mut ported_results, &game);
                }
            }
        }
    }
    assert_matches_original("kill_stack", &oracle_input, &ported_results);
}

/// The last unit of the table being the throwaway unit, the kind before it and a colonist,
/// with one unit existing, some and all eight, joined in every arrangement.
///
/// Left out: no unit existing, where the routine reads the record before the table.
#[test]
fn blow_fake_unit_matches_the_original() {
    const THROWAWAY: u8 = 23;
    const NOT_USED: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chains in CHAIN_ARRANGEMENTS {
        for unit_count in [1, 4, 8] {
            for kind_of_last in [THROWAWAY, THROWAWAY - 1, 0] {
                let mut kinds = [0, 1, 2, 3, 13, 14, 15, 16];
                kinds[unit_count as usize - 1] = kind_of_last;
                let removal = RemovalCase {
                    stack: stack_case(kinds, 0, chains),
                    unit: NOT_USED,
                    unit_count,
                    selected_unit: unit_count - 1,
                };
                oracle_input.extend(removal.oracle_input());
                let mut game = removal.game();
                blow_fake_unit(&mut game);
                extend_with_removal_answer(&mut ported_results, &game);
            }
        }
    }
    assert_matches_original("blow_fake_unit", &oracle_input, &ported_results);
}

const UNIT_TYPE_SIZE_OFFSET: usize = 8;

/// Squads with no ship, one ship and several among colonists, wagons and artillery, joined
/// in every arrangement and started from each unit; the kinds' sizes being one for all,
/// mixed with sizes that fill a ship and sizes never carried, and too big to fit; ships'
/// holds and loads in every variant, among them a ship holding more than it has room for;
/// asked for no room, some, more than any ship has and a number wider than a byte; for any
/// ship and for the last only.
#[test]
fn cargo_check_matches_the_original() {
    const SQUADS: [[u8; STACK_UNIT_COUNT]; 4] = [
        [0, 1, 2, 3, 4, 5, 6, 7],
        [13, 0, 1, 14, 2, 15, 3, 16],
        [0, 13, 9, 10, 11, 12, 17, 18],
        [13, 14, 15, 16, 17, 18, 13, 14],
    ];
    const SIZES: [[u8; 4]; 4] = [
        [1, 1, 1, 1],
        [1, 2, 0x62, 0x63],
        [0, 3, 1, 0xff],
        [6, 5, 4, 2],
    ];
    const ROOMS_NEEDED: [i16; 5] = [0, 1, 3, 200, 0x101];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kinds in SQUADS {
        for (variant, sizes_in_turn) in SIZES.iter().enumerate() {
            for chains in CHAIN_ARRANGEMENTS {
                let case = stack_case(kinds, variant, chains);
                let sizes: [u8; UNIT_TYPE_COUNT] =
                    std::array::from_fn(|kind| sizes_in_turn[kind % 4]);
                for unit in 0..STACK_UNIT_COUNT as i16 {
                    for room_needed in ROOMS_NEEDED {
                        for only_last_ship in [0, 1, 2] {
                            oracle_input.extend(case.oracle_input());
                            oracle_input.extend(sizes);
                            extend_with_i16s(
                                &mut oracle_input,
                                &[unit, room_needed, only_last_ship],
                            );
                            let mut game = case.game();
                            for (unit_type, size) in game.unit_types.iter_mut().zip(sizes) {
                                unit_type.0[UNIT_TYPE_SIZE_OFFSET] = size;
                            }
                            let room =
                                cargo_check(&mut game, unit, room_needed, only_last_ship != 0);
                            extend_with_i16s(&mut ported_results, &[room]);
                            extend_with_units_and_features(&mut ported_results, &game);
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("cargo_check", &oracle_input, &ported_results);
}

#[test]
fn is_anything_matches_the_original() {
    assert_holder_matches("is_anything", planes::is_anything);
}

/// Two sets of steps: the eight neighbours of a square, with a ring of twenty squares
/// around it; and steps that repeat, stand still and reach further than a neighbour.
fn step_tables() -> [StepTables; 2] {
    const NEIGHBOUR_COLUMNS: [i8; 9] = [0, 1, 1, 1, 0, -1, -1, -1, 0];
    const NEIGHBOUR_ROWS: [i8; 9] = [-1, -1, 0, 1, 1, 1, 0, -1, 0];
    const RING_COLUMNS: [i8; 21] = [
        0, 1, 1, 1, 0, -1, -1, -1, 0, 2, 2, 2, 0, -2, -2, -2, -1, 1, 1, -1, 0,
    ];
    const RING_ROWS: [i8; 21] = [
        -1, -1, 0, 1, 1, 1, 0, -1, -2, -1, 0, 1, 2, 1, 0, -1, -2, -2, 2, 2, 0,
    ];

    [
        StepTables {
            column_steps: NEIGHBOUR_COLUMNS,
            row_steps: NEIGHBOUR_ROWS,
            field_column_steps: RING_COLUMNS,
            field_row_steps: RING_ROWS,
            ..StepTables::BLANK
        },
        StepTables {
            column_steps: [1, 1, 0, -1, 0, 2, -1, 0, 1],
            row_steps: [0, 0, 0, 1, -3, 0, 1, 1, 1],
            field_column_steps: std::array::from_fn(|field| (field % 3) as i8 - 1),
            field_row_steps: std::array::from_fn(|field| (field % 5) as i8 - 2),
            ..StepTables::BLANK
        },
    ]
}

/// The small map's features: a unit on every third square, a settlement on every fifth,
/// both on every fifteenth, and the other bits changing from square to square.
fn small_map_features() -> [u8; SMALL_MAP_BYTES] {
    std::array::from_fn(|position| {
        let unit = u8::from(position.is_multiple_of(3));
        let settlement = u8::from(position.is_multiple_of(5)) << 1;
        (position as u8) << 2 | settlement | unit
    })
}

/// Continent bytes whose body of water or land goes from none to four along each row.
fn small_map_continents_with_no_region() -> [u8; SMALL_MAP_BYTES] {
    std::array::from_fn(|position| {
        let region = (position % 8 + position / 8 * 3) % 5;
        let owner = (position * 5 + 1) % 16;
        (owner << 4 | region) as u8
    })
}

#[derive(Clone, Copy)]
struct SurroundingsCase {
    steps: StepTables,
    continents: [u8; SMALL_MAP_BYTES],
    arguments: [i16; 3],
}

impl SurroundingsCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        let step_bytes = |steps: &[i8]| steps.iter().map(|step| *step as u8).collect::<Vec<u8>>();
        input.extend(step_bytes(&self.steps.column_steps));
        input.extend(step_bytes(&self.steps.row_steps));
        input.extend(step_bytes(&self.steps.field_column_steps));
        input.extend(step_bytes(&self.steps.field_row_steps));
        input.extend(small_map_terrain());
        input.extend(small_map_features());
        input.extend(self.continents);
        extend_with_i16s(&mut input, &self.arguments);
        input
    }

    fn game(&self) -> Game {
        let mut game = game_with_small_map();
        game.map.features[..SMALL_MAP_BYTES].copy_from_slice(&small_map_features());
        game.map.continents[..SMALL_MAP_BYTES].copy_from_slice(&self.continents);
        game.steps = self.steps;
        game
    }
}

/// Every square of the small map and one column and row around it, with each of the given
/// third numbers, both sets of steps and both sets of continent bytes.
fn surroundings_cases(third_arguments: &[i16]) -> Vec<SurroundingsCase> {
    let mut cases = Vec::new();
    for steps in step_tables() {
        for continents in [
            small_map_continents(),
            small_map_continents_with_no_region(),
        ] {
            for y in -1..=8 {
                for x in -1..=8 {
                    cases.extend(third_arguments.iter().map(|third| SurroundingsCase {
                        steps,
                        continents,
                        arguments: [x, y, *third],
                    }));
                }
            }
        }
    }
    cases
}

/// Differences of columns and rows from far one way to far the other, with both sets of
/// steps: in the second, two directions share their steps and some steps no difference
/// can point along.
#[test]
fn which_move_matches_the_original() {
    const DIFFERENCES: [i16; 7] = [i16::MIN, -40, -1, 0, 1, 3, i16::MAX];
    const NOT_USED: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for steps in step_tables() {
        for column_difference in DIFFERENCES {
            for row_difference in DIFFERENCES {
                let case = SurroundingsCase {
                    steps,
                    continents: small_map_continents(),
                    arguments: [column_difference, row_difference, NOT_USED],
                };
                oracle_input.extend(case.oracle_input());
                extend_with_i16s(
                    &mut ported_results,
                    &[which_move(&steps, column_difference, row_difference)],
                );
            }
        }
    }
    assert_matches_original("which_move", &oracle_input, &ported_results);
}

/// Every place of the colony screen's map and two around it, and places whose low bytes
/// are places of the map, with both sets of steps: in the second the same steps come more
/// than once.
#[test]
fn field_index_matches_the_original() {
    const NOT_USED: i16 = 0;

    let places = (-2..=6).chain([0x102, 0x7f02, -0x100 + 3]);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for steps in step_tables() {
        for column in places.clone() {
            for row in places.clone() {
                let case = SurroundingsCase {
                    steps,
                    continents: small_map_continents(),
                    arguments: [column, row, NOT_USED],
                };
                oracle_input.extend(case.oracle_input());
                extend_with_i16s(&mut ported_results, &[field_index(&steps, column, row)]);
            }
        }
    }
    assert_matches_original("field_index", &oracle_input, &ported_results);
}

/// Each surroundings case asked about each European power, two tribes that have
/// settlements on the map, a nation nobody is, and nobody.
#[test]
fn in_view_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[0, 1, 2, 3, 5, 9, 15, -1]) {
        oracle_input.extend(case.oracle_input());
        let [x, y, nation] = case.arguments;
        ported_results.push(u8::from(in_view(&case.game(), x, y, nation)));
    }
    assert_matches_original("in_view", &oracle_input, &ported_results);
}

#[test]
fn water_access_matches_the_original() {
    const NOT_USED: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[NOT_USED]) {
        oracle_input.extend(case.oracle_input());
        let [x, y, _] = case.arguments;
        let mut game = case.game();
        game.ocean_x = NOT_SET;
        game.ocean_y = NOT_SET;
        ported_results.push(u8::from(water_access(&mut game, x, y)));
        extend_with_i16s(&mut ported_results, &[game.ocean_x, game.ocean_y]);
    }
    assert_matches_original("water_access", &oracle_input, &ported_results);
}

/// Each surroundings case asked for each European power, two tribes that have settlements
/// on the map, a nation nobody is, and nobody.
#[test]
fn zoc_4_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[0, 1, 2, 3, 5, 9, 15, -1]) {
        oracle_input.extend(case.oracle_input());
        let [x, y, nation] = case.arguments;
        let mut game = case.game();
        game.foreign_owner = NOT_SET;
        ported_results.push(u8::from(zoc_4(&mut game, x, y, nation)));
        extend_with_i16s(&mut ported_results, &[game.foreign_owner]);
    }
    assert_matches_original("zoc_4", &oracle_input, &ported_results);
}

/// Each surroundings case's square as the corner of a block, wanting land, ocean, and
/// numbers that are neither.
#[test]
fn get_valid_square_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[0, 1, 2, -1]) {
        oracle_input.extend(case.oracle_input());
        let [corner_x, corner_y, wanted_ocean] = case.arguments;
        let found = planes::get_valid_square(&case.game(), corner_x, corner_y, wanted_ocean);
        ported_results.push(u8::from(found.is_some()));
        let (x, y) = found.unwrap_or((NOT_SET, NOT_SET));
        extend_with_i16s(&mut ported_results, &[x, y]);
    }
    assert_matches_original("get_valid_square", &oracle_input, &ported_results);
}

/// Every pair of a resource and a kind of goods, from one before the first of each to past
/// the last.
#[test]
fn resource_bonus_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for resource in -1..=15 {
        for goods in -1..=17 {
            extend_with_i16s(&mut oracle_input, &[resource, goods]);
            extend_with_i16s(&mut ported_results, &[resource_bonus(resource, goods)]);
        }
    }
    assert_matches_original("resource_bonus", &oracle_input, &ported_results);
}

const TERRAIN_BONUS_COUNT: usize = 32;
const DEPLETED_FEATURE: u8 = 0x04;

/// Every square of a map of twenty by twenty and one column and row around it, with no
/// seed and four seeds; on open ground, forest, hills, mountains and water, whose entries
/// in the table of bonuses are nought, the resource that can be depleted and others; whole
/// and depleted; held by nobody, and with a tribe's settlement and a colony on it.
fn assert_resource_routine_matches(routine: &str, ported_routine: fn(&Game, i16, i16) -> i16) {
    const MAP: MapSize = MapSize {
        width: 20,
        height: 20,
    };
    const SEEDS: [i16; 5] = [0, 1, 77, -300, i16::MAX];
    const NOBODYS: u8 = 0xf1;
    const TRIBES: u8 = 0x51;
    const POWERS: u8 = 0x11;
    const GROUNDS: [(u8, u8, u8); 16] = [
        (0, 0, NOBODYS),
        (7, 0, NOBODYS),
        (24, 0, NOBODYS),
        (1, 0, NOBODYS),
        (1, DEPLETED_FEATURE, NOBODYS),
        (2, 0, NOBODYS),
        (2, DEPLETED_FEATURE | 0x81, NOBODYS),
        (2 | 0x40, 0, NOBODYS),
        (10, 0, NOBODYS),
        (23, DEPLETED_FEATURE, NOBODYS),
        (10 | 0x20, 0, NOBODYS),
        (3 | 0xa0, 0, NOBODYS),
        (OCEAN, 0, NOBODYS),
        (SEA_LANE, 0, NOBODYS),
        (1, SETTLEMENT_FEATURE, TRIBES),
        (1, SETTLEMENT_FEATURE, POWERS),
    ];
    const BONUSES_IN_TURN: [i16; 4] = [0, 12, 7, 3];

    let bonuses: [i16; TERRAIN_BONUS_COUNT] =
        std::array::from_fn(|terrain| BONUSES_IN_TURN[terrain % 4]);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for y in -1..=MAP.height {
        for x in -1..=MAP.width {
            for seed in SEEDS {
                for (terrain, feature, continent) in GROUNDS {
                    let square = Square {
                        map_size: MAP,
                        x,
                        y,
                    };
                    extend_with_i16s(&mut oracle_input, &square_arguments(square));
                    extend_with_i16s(
                        &mut oracle_input,
                        &[
                            i16::from(terrain),
                            i16::from(feature),
                            i16::from(continent),
                            seed,
                        ],
                    );
                    extend_with_i16s(&mut oracle_input, &bonuses);
                    let mut game = game_with_patterned_planes(MAP);
                    if square.is_on_the_map() {
                        let position = (x + y * MAP.width) as usize;
                        game.map.terrain[position] = terrain;
                        game.map.features[position] = feature;
                        game.map.continents[position] = continent;
                    }
                    game.scenery_seed = seed;
                    game.terrain_bonuses = bonuses;
                    extend_with_i16s(&mut ported_results, &[ported_routine(&game, x, y)]);
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn resource_at_matches_the_original() {
    assert_resource_routine_matches("resource_at", resource_at);
}

#[test]
fn ocean_tile_yield_matches_the_original() {
    assert_resource_routine_matches("ocean_tile_yield", ocean_tile_yield);
}

/// Bodies of land of sizes around each multiple of twelve, large and negative; with three
/// spreads of settlements and colonies, among them bodies with no place, with only
/// settlements, with only another nation's colonies and with more places than room, and a
/// body of a negative size with no place on it; for
/// each European power, each body of land and none.
///
/// Left out: nations outside the four and bodies of land past the sixteenth, whose counts
/// the original reads from outside its tables.
#[test]
fn region_build_factor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for spread in 0..CENSUS_SPREAD_COUNT {
        let census = region_census(spread);
        for nation in 0..EUROPEAN_NATION_COUNT as i16 {
            for region in [-5, -1].into_iter().chain(0..REGION_COUNT as i16) {
                extend_with_census(&mut oracle_input, &census);
                extend_with_i16s(&mut oracle_input, &[nation, region]);
                extend_with_i16s(
                    &mut ported_results,
                    &[region_build_factor(&census, nation, region)],
                );
            }
        }
    }
    assert_matches_original("region_build_factor", &oracle_input, &ported_results);
}

const UNIT_ORDERS_OFFSET: usize = 8;

/// The small map as ocean with sea lanes on the squares that are picked.
fn ocean_with_sea_lanes(is_sea_lane: fn(usize, usize) -> bool) -> [u8; SMALL_MAP_BYTES] {
    std::array::from_fn(|position| {
        if is_sea_lane(position % 8, position / 8) {
            SEA_LANE
        } else {
            OCEAN
        }
    })
}

/// A ship on every square of the small map, off it, and past its edge exactly as far from
/// the last column as the search does not reach; owned by each European power, with
/// no orders, a trade route and other orders; the map having no sea lane, sea lanes
/// everywhere, one, and sea lanes in two columns, in two rows and on a few squares, so that
/// each part of a ring finds one first somewhere; units of every nation standing on every
/// third square; and two spreads of who plays which power.
///
/// Left out: a ship of a tribe's nation, whose count of ships on their way the original
/// keeps outside its table.
#[test]
fn set_course_for_europe_matches_the_original() {
    const SHIP: i16 = 0;
    const SEA_LANE_SPREADS: [fn(usize, usize) -> bool; 6] = [
        |_, _| false,
        |_, _| true,
        |x, y| (x, y) == (7, 3),
        |x, _| x == 1 || x == 6,
        |_, y| y == 1 || y == 6,
        |x, y| [(2, 5), (5, 2), (3, 3), (3, 0)].contains(&(x, y)),
    ];
    const ORDERS: [u8; 3] = [0, 2, 5];
    const CONTROLS: [[i8; EUROPEAN_NATION_COUNT]; 2] = [[0, 1, 1, 2], [1, 0, 0, 0]];
    const IN_TRANSIT: [u8; EUROPEAN_NATION_COUNT] = [0, 3, 255, 9];
    const FLAG_ABOVE_OWNER: u8 = 0x40;
    const COLUMN_EIGHT_FROM_THE_LAST: u8 = 15;

    let places = (0..8u8).chain([COLUMN_EIGHT_FROM_THE_LAST, OFF_MAP]);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for is_sea_lane in SEA_LANE_SPREADS {
        let terrain = ocean_with_sea_lanes(is_sea_lane);
        for y in places.clone() {
            for x in places.clone() {
                for owner in 0..EUROPEAN_NATION_COUNT as u8 {
                    let orders = ORDERS[(usize::from(x) + usize::from(owner)) % ORDERS.len()];
                    let controls = CONTROLS[usize::from(y) % CONTROLS.len()];
                    oracle_input.extend(terrain);
                    oracle_input.extend(small_map_features());
                    oracle_input.extend(small_map_continents());
                    oracle_input.extend([x, y, owner | FLAG_ABOVE_OWNER, orders]);
                    oracle_input.extend(controls.map(|control| control as u8));
                    oracle_input.extend(IN_TRANSIT);

                    let mut game = game_with_small_map();
                    game.map.terrain[..SMALL_MAP_BYTES].copy_from_slice(&terrain);
                    game.map.features[..SMALL_MAP_BYTES].copy_from_slice(&small_map_features());
                    let ship = &mut game.units.records[SHIP as usize];
                    ship.0[UNIT_X_OFFSET] = x;
                    ship.0[UNIT_Y_OFFSET] = y;
                    ship.0[UNIT_OWNER_AND_FLAGS_OFFSET] = owner | FLAG_ABOVE_OWNER;
                    ship.0[UNIT_ORDERS_OFFSET] = orders;
                    for (nation_text, control) in game.nation_texts.iter_mut().zip(controls) {
                        nation_text.set_control(NationControl(control));
                    }
                    game.standings.ships_in_transit = IN_TRANSIT;

                    set_course_for_europe(&mut game, SHIP);

                    ported_results.extend(game.units.records[SHIP as usize].0);
                    ported_results.extend(game.standings.ships_in_transit);
                }
            }
        }
    }
    assert_matches_original("set_course_for_europe", &oracle_input, &ported_results);
}

struct ClockReporting {
    ticks: i32,
}

impl TickClock for ClockReporting {
    fn ticks(&mut self) -> i32 {
        self.ticks
    }
}

/// Four hundred clock readings, so that rolls on both sides of ninety come up, each with a
/// column at and around the one where the second roll is made; a ship of each kind the
/// routine names and another, owned by each European power; nations with two ships, three
/// and more; with and without Ferdinand Magellan; played by a person and not. Then every
/// seed a clock reading can give, for a nation whose voyage the roll alone decides.
///
/// Left out: a ship of a tribe's nation, whose count of ships the original reads from
/// outside its table.
#[test]
fn get_voyage_delay_matches_the_original() {
    const SHIP: i16 = 0;
    const COLUMNS: [i16; 5] = [-1, 0, 2, 3, 40];
    const KINDS: [u8; 4] = [13, 15, 16, 14];
    const SHIP_COUNTS: [[u8; EUROPEAN_NATION_COUNT]; 2] = [[2, 3, 4, 200], [3, 2, 3, 0]];
    const MAGELLAN_BITS: [u8; FATHER_BYTES] = [0x20, 0, 0, 0];
    const EVERY_FATHER_BUT_MAGELLAN: [u8; FATHER_BYTES] = [0xdf, 0xff, 0xff, 0xff];
    const CONTROLS: [[i8; EUROPEAN_NATION_COUNT]; 2] = [[0, 1, 1, 2], [1, 0, 0, 0]];
    const FLAG_ABOVE_OWNER: u8 = 0x40;
    const EVERY_SEED_A_CLOCK_GIVES: i32 = 0x7fff;

    struct VoyageCase {
        ticks: i32,
        column: i16,
        kind: u8,
        owner: u8,
        ship_counts: [u8; EUROPEAN_NATION_COUNT],
        father_bits: [[u8; FATHER_BYTES]; EUROPEAN_NATION_COUNT],
        controls: [i8; EUROPEAN_NATION_COUNT],
    }

    let mut cases = Vec::new();
    for ticks in 0..400i32 {
        for column in COLUMNS {
            for owner in 0..EUROPEAN_NATION_COUNT as u8 {
                let turn = ticks as usize + usize::from(owner);
                cases.push(VoyageCase {
                    ticks,
                    column,
                    kind: KINDS[turn % KINDS.len()],
                    owner,
                    ship_counts: SHIP_COUNTS[(turn / 4) % 2],
                    father_bits: std::array::from_fn(|nation| {
                        if (nation + turn / 16).is_multiple_of(4) {
                            MAGELLAN_BITS
                        } else {
                            EVERY_FATHER_BUT_MAGELLAN
                        }
                    }),
                    controls: CONTROLS[(turn / 8) % 2],
                });
            }
        }
    }
    cases.extend((0..=EVERY_SEED_A_CLOCK_GIVES).map(|ticks| VoyageCase {
        ticks,
        column: 3,
        kind: KINDS[0],
        owner: 1,
        ship_counts: SHIP_COUNTS[0],
        father_bits: [EVERY_FATHER_BUT_MAGELLAN; EUROPEAN_NATION_COUNT],
        controls: CONTROLS[0],
    }));

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        oracle_input.extend(case.ticks.to_le_bytes());
        extend_with_i16s(&mut oracle_input, &[case.column]);
        oracle_input.extend([case.kind, case.owner | FLAG_ABOVE_OWNER]);
        oracle_input.extend(case.ship_counts);
        oracle_input.extend(case.father_bits.concat());
        oracle_input.extend(case.controls.map(|control| control as u8));

        let mut game = Game::blank();
        game.random = RandomGenerator { state: 0xdead_beef };
        let ship = &mut game.units.records[SHIP as usize];
        ship.0[UNIT_KIND_OFFSET] = case.kind;
        ship.0[UNIT_OWNER_AND_FLAGS_OFFSET] = case.owner | FLAG_ABOVE_OWNER;
        game.standings.ship_counts = case.ship_counts;
        for (nation, bits) in game.nations.iter_mut().zip(case.father_bits) {
            nation.0[NATION_FATHER_BITS_OFFSET..NATION_FATHER_BITS_OFFSET + FATHER_BYTES]
                .copy_from_slice(&bits);
        }
        for (nation_text, control) in game.nation_texts.iter_mut().zip(case.controls) {
            nation_text.set_control(NationControl(control));
        }

        let mut clock = ClockReporting { ticks: case.ticks };
        let delay = get_voyage_delay(&mut game, &mut clock, SHIP, case.column);

        extend_with_i16s(&mut ported_results, &[delay]);
        ported_results.extend(game.random.state.to_le_bytes());
    }
    assert_matches_original("get_voyage_delay", &oracle_input, &ported_results);
}

const CURRENT_COLONY: usize = 1;
const FIELD_COUNT: usize = 20;
const COLONY_WORKPLACES_OFFSET: usize = 112;

/// A surroundings case with a current colony at a square, its fields worked by colonists
/// whose numbers go from below nought upwards.
struct FieldCase {
    surroundings: SurroundingsCase,
    colony_square: (u8, u8),
}

impl FieldCase {
    fn workers() -> [i8; FIELD_COUNT] {
        std::array::from_fn(|field| field as i8 * 3 - 4)
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.surroundings.oracle_input();
        input.extend([self.colony_square.0, self.colony_square.1]);
        input.extend(FieldCase::workers().map(|worker| worker as u8));
        input
    }

    fn game(&self) -> Game {
        let mut game = self.surroundings.game();
        game.current.colony_record = CURRENT_COLONY;
        let colony = &mut game.colonies[CURRENT_COLONY];
        colony.0[PLACE_X_OFFSET] = self.colony_square.0;
        colony.0[PLACE_Y_OFFSET] = self.colony_square.1;
        for (field, worker) in FieldCase::workers().into_iter().enumerate() {
            colony.0[COLONY_WORKPLACES_OFFSET + field] = worker as u8;
        }
        game
    }
}

/// Every place of the colony screen's map, one around it and a place whose low byte is on
/// the map, each with each of the given third numbers, both sets of steps, and the colony
/// on each of the given squares.
fn field_cases(third_arguments: &[i16], colony_squares: &[(u8, u8)]) -> Vec<FieldCase> {
    let places = (-1..=5).chain([0x102]);
    let mut cases = Vec::new();
    for steps in step_tables() {
        for colony_square in colony_squares {
            for row in places.clone() {
                for column in places.clone() {
                    cases.extend(third_arguments.iter().map(|third| FieldCase {
                        surroundings: SurroundingsCase {
                            steps,
                            continents: small_map_continents(),
                            arguments: [column, row, *third],
                        },
                        colony_square: *colony_square,
                    }));
                }
            }
        }
    }
    cases
}

#[test]
fn get_field_matches_the_original() {
    const NOT_USED: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in field_cases(&[NOT_USED], &[(3, 3)]) {
        oracle_input.extend(case.oracle_input());
        let [column, row, _] = case.surroundings.arguments;
        ported_results.push(get_field(&case.game(), column, row) as u8);
    }
    assert_matches_original("get_field", &oracle_input, &ported_results);
}

/// Every colonist who works a field, the numbers between them that work none, and nobody,
/// whom the places that are not fields name as well; with both sets of steps, in a colony
/// where each field has its own worker and in one where every field names the same two.
#[test]
fn colonist_find_matches_the_original() {
    const NOT_USED: i16 = 0;

    let workers_of_two: [i8; FIELD_COUNT] = std::array::from_fn(|field| 7 + (field % 2) as i8);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for steps in step_tables() {
        for workers in [FieldCase::workers(), workers_of_two] {
            for colonist in -6..=55 {
                let case = FieldCase {
                    surroundings: SurroundingsCase {
                        steps,
                        continents: small_map_continents(),
                        arguments: [colonist, NOT_USED, NOT_USED],
                    },
                    colony_square: (3, 3),
                };
                let mut case_input = case.oracle_input();
                let workers_start = case_input.len() - FIELD_COUNT;
                let mut game = case.game();
                for (field, worker) in workers.into_iter().enumerate() {
                    case_input[workers_start + field] = worker as u8;
                    game.colonies[CURRENT_COLONY].0[COLONY_WORKPLACES_OFFSET + field] =
                        worker as u8;
                }
                oracle_input.extend(case_input);
                let place = colonist_find(&game, colonist as i8);
                let (column, row) = place.unwrap_or((NOT_SET, NOT_SET));
                let is_found = i16::from(place.is_some());
                extend_with_i16s(&mut ported_results, &[is_found, column, row]);
            }
        }
    }
    assert_matches_original("colonist_find", &oracle_input, &ported_results);
}

/// The colony in the middle of the small map, by its edge and in two of its corners, each
/// place marked as settled, with another non-zero number, and as not.
#[test]
fn set_indian_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in field_cases(&[0, 1, 2], &[(3, 3), (1, 6), (0, 0), (7, 7)]) {
        oracle_input.extend(case.oracle_input());
        let [column, row, is_settled] = case.surroundings.arguments;
        let mut game = case.game();
        set_indian(&mut game, column, row, is_settled != 0);
        ported_results.extend(&game.map.features[..SMALL_MAP_BYTES]);
    }
    assert_matches_original("set_indian", &oracle_input, &ported_results);
}

/// A surroundings case with eight units on it.
struct UnitsInSurroundings {
    surroundings: SurroundingsCase,
    units: [StackUnit; STACK_UNIT_COUNT],
    orders: [u8; STACK_UNIT_COUNT],
    type_attack: [u8; UNIT_TYPE_COUNT],
}

impl UnitsInSurroundings {
    fn oracle_input(&self) -> Vec<u8> {
        const UNUSED: u8 = 0;

        let mut input = self.surroundings.oracle_input();
        for unit in self.units {
            extend_with_i16s(&mut input, &[unit.above, unit.below]);
            input.extend([
                unit.x,
                unit.y,
                unit.kind,
                unit.owner_and_flags,
                UNUSED,
                UNUSED,
                UNUSED,
                UNUSED,
            ]);
        }
        input.extend(self.orders);
        input.extend(self.type_attack);
        input
    }

    fn game(&self) -> Game {
        let mut game = self.surroundings.game();
        for (index, unit) in self.units.into_iter().enumerate() {
            let record = &mut game.units.records[index];
            record.0[UNIT_X_OFFSET] = unit.x;
            record.0[UNIT_Y_OFFSET] = unit.y;
            record.0[UNIT_KIND_OFFSET] = unit.kind;
            record.0[UNIT_OWNER_AND_FLAGS_OFFSET] = unit.owner_and_flags;
            record.0[UNIT_ORDERS_OFFSET] = self.orders[index];
            record.0[UNIT_ABOVE_OFFSET..UNIT_ABOVE_OFFSET + 2]
                .copy_from_slice(&unit.above.to_le_bytes());
            record.0[UNIT_BELOW_OFFSET..UNIT_BELOW_OFFSET + 2]
                .copy_from_slice(&unit.below.to_le_bytes());
        }
        for (kind, unit_type) in game.unit_types.iter_mut().enumerate() {
            unit_type.0[UNIT_TYPE_ATTACK_OFFSET] = self.type_attack[kind];
        }
        game
    }

    fn unit_records(game: &Game) -> Vec<u8> {
        game.units.records[..STACK_UNIT_COUNT]
            .iter()
            .flat_map(|record| record.0)
            .collect()
    }
}

/// Three units joined on every square of the small map in turn and five standing alone
/// elsewhere, with no power having seen them and with some having; started from the top of
/// the square, its middle and a unit alone; with both sets of steps and of continent bytes,
/// so that powers' units and colonies stand beside some squares and not others.
#[test]
fn possibly_spot_stack_matches_the_original() {
    const NOT_USED: i16 = 0;
    const SEEN_BY_SOME: u8 = 0x50;
    const UNITS_STARTED_FROM: [i16; 3] = [0, 1, 5];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for surroundings in surroundings_cases(&[NOT_USED]) {
        let [x, y, _] = surroundings.arguments;
        if !(0..8).contains(&x) || !(0..8).contains(&y) {
            continue;
        }
        for seen_flags in [0, SEEN_BY_SOME] {
            for unit in UNITS_STARTED_FROM {
                let units = std::array::from_fn(|index| {
                    let (unit_x, unit_y) = if index < 3 {
                        (x as u8, y as u8)
                    } else {
                        (index as u8, 7 - index as u8)
                    };
                    StackUnit {
                        x: unit_x,
                        y: unit_y,
                        owner_and_flags: (index % 4) as u8 | seen_flags,
                        ..StackUnit::ALONE_AT_ORIGIN
                    }
                });
                let case = UnitsInSurroundings {
                    surroundings: SurroundingsCase {
                        arguments: [unit, NOT_USED, NOT_USED],
                        ..surroundings
                    },
                    units: units_chained(units, &[&[0, 1, 2]]),
                    orders: [0; STACK_UNIT_COUNT],
                    type_attack: [0; UNIT_TYPE_COUNT],
                };
                oracle_input.extend(case.oracle_input());
                let mut game = case.game();
                possibly_spot_stack(&mut game, unit);
                ported_results.extend(UnitsInSurroundings::unit_records(&game));
            }
        }
    }
    assert_matches_original("possibly_spot_stack", &oracle_input, &ported_results);
}

/// Eight units spread over the small map in sixteen ways: soldiers, a unit whose attack is
/// one, a ship, artillery and a colonist, fortified, fortifying and under other orders,
/// owned by each European power; asked to rouse each owner's units from beside each
/// nation's colonies, with an owner whose low byte is a power, two tribes that have
/// settlements and nobody; with all eight units existing and five of them.
#[test]
fn unfortify_matches_the_original() {
    const KINDS: [u8; STACK_UNIT_COUNT] = [1, 2, 13, 5, 11, 1, 9, 0];
    const ORDERS: [u8; STACK_UNIT_COUNT] = [5, 6, 5, 6, 1, 0, 5, 6];
    const ATTACKS_IN_TURN: [u8; 4] = [0, 2, 1, 3];
    const SPREAD_COUNT: usize = 16;
    const NATIONS: [i16; 7] = [0, 1, 2, 3, 5, 9, -1];
    const OWNERS: [i16; 5] = [0, 1, 2, 3, 0x101];
    const FLAG_ABOVE_OWNER: u8 = 0x40;

    let type_attack: [u8; UNIT_TYPE_COUNT] = std::array::from_fn(|kind| ATTACKS_IN_TURN[kind % 4]);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for steps in step_tables() {
        for continents in [
            small_map_continents(),
            small_map_continents_with_no_region(),
        ] {
            for spread in 0..SPREAD_COUNT {
                let units = std::array::from_fn(|index| {
                    let position = (index * 11 + spread * 7) % SMALL_MAP_BYTES;
                    StackUnit {
                        x: (position % 8) as u8,
                        y: (position / 8) as u8,
                        kind: KINDS[index],
                        owner_and_flags: ((index + spread) % 4) as u8 | FLAG_ABOVE_OWNER,
                        ..StackUnit::ALONE_AT_ORIGIN
                    }
                });
                let orders = std::array::from_fn(|index| ORDERS[(index + spread) % ORDERS.len()]);
                for nation in NATIONS {
                    for owner in OWNERS {
                        for unit_count in [8, 5] {
                            let case = UnitsInSurroundings {
                                surroundings: SurroundingsCase {
                                    steps,
                                    continents,
                                    arguments: [nation, owner, unit_count],
                                },
                                units,
                                orders,
                                type_attack,
                            };
                            oracle_input.extend(case.oracle_input());
                            let mut game = case.game();
                            set_header_i16(&mut game, HEADER_UNIT_COUNT_OFFSET, unit_count);
                            unfortify(&mut game, nation, owner);
                            ported_results.extend(UnitsInSurroundings::unit_records(&game));
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("unfortify", &oracle_input, &ported_results);
}

const BUILDING_COUNT: i16 = 42;
const CONSTRUCTION_ITEM_COUNT: i16 = 49;
const BUILDING_BYTE_COUNT: usize = 6;
const MAP_STATUS_COUNT: usize = 4;
const NO_BUILDING: i8 = -1;
const SECOND_TOWN_HALL: usize = 10;
const THIRD_TOWN_HALL: usize = 11;
const USUAL_FIELDS_REACHED: [u8; MAP_STATUS_COUNT] = [4, 8, 12, 20];

fn standing(buildings: &[usize]) -> [u8; BUILDING_BYTE_COUNT] {
    let mut building_bits = [0; BUILDING_BYTE_COUNT];
    for building in buildings {
        building_bits[building / 8] |= 1 << (building % 8);
    }
    building_bits
}

/// The current colony and what the game's files say of the item it is asked about. These
/// match `struct construction_site` of `oracle/groups/map_planes.c`.
#[derive(Clone, Copy)]
struct ConstructionSite {
    square: (u8, u8),
    population: i8,
    status: u8,
    nation: u8,
    item_under_construction: i8,
    warehouse_level: u8,
    first_father_byte: u8,
    buildings: [u8; BUILDING_BYTE_COUNT],
    fields_reached: [u8; MAP_STATUS_COUNT],
    least_population: i8,
    lesser_building: i8,
    kind_of_unit_numbered_as_item: u8,
}

impl ConstructionSite {
    const COLONY_POPULATION_OFFSET: usize = 31;
    const COLONY_BUILDINGS_OFFSET: usize = 132;
    const COLONY_ITEM_OFFSET: usize = 148;
    const COLONY_WAREHOUSE_LEVEL_OFFSET: usize = 149;
    const BUILDING_LESSER_OFFSET: usize = 3;
    const BUILDING_GREATER_OFFSET: usize = 4;
    const BUILDING_LEAST_POPULATION_OFFSET: usize = 8;

    fn oracle_input(&self) -> Vec<u8> {
        const UNUSED: u8 = 0;

        let mut input = vec![
            self.square.0,
            self.square.1,
            self.population as u8,
            self.status,
            self.nation,
            self.item_under_construction as u8,
            self.warehouse_level,
            self.first_father_byte,
        ];
        input.extend(self.buildings);
        input.extend(self.fields_reached);
        input.extend([
            self.least_population as u8,
            self.lesser_building as u8,
            self.kind_of_unit_numbered_as_item,
            UNUSED,
        ]);
        input
    }

    /// Builds the site into a game; `item` is the construction item the case asks about,
    /// if it asks about one.
    fn build_into(&self, game: &mut Game, item: Option<i16>) {
        game.current.colony_requested = CURRENT_COLONY as i16;
        game.current.colony_record = CURRENT_COLONY;
        let colony = &mut game.colonies[CURRENT_COLONY].0;
        colony[PLACE_X_OFFSET] = self.square.0;
        colony[PLACE_Y_OFFSET] = self.square.1;
        colony[ConstructionSite::COLONY_POPULATION_OFFSET] = self.population as u8;
        colony[COLONY_STATUS_OFFSET] = self.status;
        colony[COLONY_NATION_OFFSET] = self.nation;
        colony[ConstructionSite::COLONY_ITEM_OFFSET] = self.item_under_construction as u8;
        colony[ConstructionSite::COLONY_WAREHOUSE_LEVEL_OFFSET] = self.warehouse_level;
        colony[ConstructionSite::COLONY_BUILDINGS_OFFSET..][..BUILDING_BYTE_COUNT]
            .copy_from_slice(&self.buildings);
        game.fields_reached = self.fields_reached;
        for building in &mut game.buildings {
            building.0[ConstructionSite::BUILDING_LESSER_OFFSET] = NO_BUILDING as u8;
            building.0[ConstructionSite::BUILDING_GREATER_OFFSET] = NO_BUILDING as u8;
        }
        game.buildings[SECOND_TOWN_HALL].0[ConstructionSite::BUILDING_GREATER_OFFSET] =
            THIRD_TOWN_HALL as u8;
        if usize::from(self.nation) < EUROPEAN_NATION_COUNT {
            let nation = &mut game.nations[usize::from(self.nation)].0;
            nation[NATION_FATHER_BITS_OFFSET..][..FATHER_BYTES].fill(0);
            nation[NATION_FATHER_BITS_OFFSET] = self.first_father_byte;
        }
        let Some(item) = item else {
            return;
        };
        if (0..BUILDING_COUNT).contains(&item) {
            let building = &mut game.buildings[item as usize].0;
            building[ConstructionSite::BUILDING_LEAST_POPULATION_OFFSET] =
                self.least_population as u8;
            building[ConstructionSite::BUILDING_LESSER_OFFSET] = self.lesser_building as u8;
        }
        if (0..CONSTRUCTION_ITEM_COUNT).contains(&item) {
            game.units.records[item as usize].0[UNIT_KIND_OFFSET] =
                self.kind_of_unit_numbered_as_item;
        }
    }
}

const USUAL_SITE: ConstructionSite = ConstructionSite {
    square: (3, 3),
    population: 5,
    status: 0x40,
    nation: 2,
    item_under_construction: NO_BUILDING,
    warehouse_level: 1,
    first_father_byte: 0xff,
    buildings: [0; BUILDING_BYTE_COUNT],
    fields_reached: USUAL_FIELDS_REACHED,
    least_population: 5,
    lesser_building: NO_BUILDING,
    kind_of_unit_numbered_as_item: 0,
};

/// Every square of the small map and one column and row around it, for a colony in the
/// middle of the map, by its edge and in two of its corners, with one, two and three town
/// halls, both sets of steps, and the usual numbers of fields reached and unusual ones.
#[test]
fn colony_owns_tile_matches_the_original() {
    const COLONY_SQUARES: [(u8, u8); 4] = [(3, 3), (1, 6), (0, 0), (7, 7)];
    const FIELDS_REACHED: [[u8; MAP_STATUS_COUNT]; 2] = [USUAL_FIELDS_REACHED, [9, 1, 21, 0]];

    let town_halls = [
        standing(&[]),
        standing(&[SECOND_TOWN_HALL]),
        standing(&[SECOND_TOWN_HALL, THIRD_TOWN_HALL]),
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for steps in step_tables() {
        for square in COLONY_SQUARES {
            for buildings in town_halls {
                for fields_reached in FIELDS_REACHED {
                    let site = ConstructionSite {
                        square,
                        buildings,
                        fields_reached,
                        ..USUAL_SITE
                    };
                    for y in -1..=8 {
                        for x in -1..=8 {
                            let surroundings = SurroundingsCase {
                                steps,
                                continents: small_map_continents(),
                                arguments: [x, y, 0],
                            };
                            oracle_input.extend(surroundings.oracle_input());
                            oracle_input.extend(site.oracle_input());
                            let mut game = surroundings.game();
                            site.build_into(&mut game, None);
                            ported_results.push(u8::from(colony_owns_tile(&game, x, y)));
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("colony_owns_tile", &oracle_input, &ported_results);
}

/// Cases about every construction item, the numbers on each side of them and one far past them. Each
/// is asked about in a colony where the rules allow all that can be allowed, and in
/// colonies that differ from it in one thing: too few people, as a signed and as an
/// unsigned byte; the building it is built up from standing and missing; the building, or
/// the building numbered as the unit's kind, already standing; no shipyard, armoury or
/// lumber mill; not a port; each of two founding fathers alone, and none; another European
/// owner and a native one;
/// storage not yet and fully grown. Each of those with the item not under construction,
/// under construction while the unit numbered as the item is a soldier, and while it is
/// not. The docks are also asked about with the colony on four squares, with one to three
/// town halls, both sets of steps and two sets of numbers of fields reached.
fn construction_item_cases() -> Vec<(SurroundingsCase, ConstructionSite)> {
    const ARMOURY: usize = 3;
    const DOCKS: i16 = 6;
    const SHIPYARD: usize = 8;
    const LUMBER_MILL: usize = 36;
    const FIRST_UNIT_ITEM: i16 = 42;
    const FIRST_BUILDABLE_UNIT_KIND: i16 = 11;
    const SOLDIERS: u8 = 1;
    const COLONY_SQUARES: [(u8, u8); 4] = [(3, 3), (1, 6), (0, 0), (7, 7)];
    const FIELDS_REACHED: [[u8; MAP_STATUS_COUNT]; 2] = [USUAL_FIELDS_REACHED, [9, 1, 21, 0]];

    let mut cases: Vec<(SurroundingsCase, ConstructionSite)> = Vec::new();
    let [usual_steps, other_steps] = step_tables();
    let surroundings_for = |steps, item| SurroundingsCase {
        steps,
        continents: small_map_continents(),
        arguments: [item, 0, 0],
    };

    for item in (-1..=CONSTRUCTION_ITEM_COUNT).chain([300]) {
        let workshops: Vec<usize> = [ARMOURY, SHIPYARD, LUMBER_MILL]
            .into_iter()
            .filter(|workshop| *workshop as i16 != item)
            .collect();
        let numbered_as_item = if item > CONSTRUCTION_ITEM_COUNT {
            0
        } else if item >= FIRST_UNIT_ITEM {
            (item - FIRST_UNIT_ITEM + FIRST_BUILDABLE_UNIT_KIND) as usize
        } else {
            item.max(0) as usize
        };
        let lesser_building = if item == 20 { 21 } else { 20 };
        let with = |extra: &[usize]| standing(&[workshops.as_slice(), extra].concat());
        let without = |missing: usize| {
            let left: Vec<usize> = workshops
                .iter()
                .copied()
                .filter(|workshop| *workshop != missing)
                .collect();
            standing(&left)
        };
        let favourable = ConstructionSite {
            buildings: with(&[]),
            ..USUAL_SITE
        };
        let sites = [
            favourable,
            ConstructionSite {
                least_population: 6,
                ..favourable
            },
            ConstructionSite {
                population: -1,
                least_population: 0,
                ..favourable
            },
            ConstructionSite {
                lesser_building: lesser_building as i8,
                buildings: with(&[lesser_building]),
                ..favourable
            },
            ConstructionSite {
                lesser_building: lesser_building as i8,
                ..favourable
            },
            ConstructionSite {
                buildings: with(&[numbered_as_item]),
                ..favourable
            },
            ConstructionSite {
                buildings: without(SHIPYARD),
                ..favourable
            },
            ConstructionSite {
                buildings: without(ARMOURY),
                ..favourable
            },
            ConstructionSite {
                buildings: without(LUMBER_MILL),
                ..favourable
            },
            ConstructionSite {
                status: 0xbf,
                ..favourable
            },
            ConstructionSite {
                first_father_byte: 0x01,
                ..favourable
            },
            ConstructionSite {
                first_father_byte: 0x08,
                ..favourable
            },
            ConstructionSite {
                first_father_byte: 0x00,
                ..favourable
            },
            ConstructionSite {
                nation: 1,
                ..favourable
            },
            ConstructionSite {
                nation: 5,
                ..favourable
            },
            ConstructionSite {
                warehouse_level: 0,
                ..favourable
            },
            ConstructionSite {
                warehouse_level: 2,
                ..favourable
            },
        ];
        for site in sites {
            for (item_under_construction, kind_of_unit_numbered_as_item) in
                [(NO_BUILDING, 0), (item as i8, SOLDIERS), (item as i8, 0)]
            {
                cases.push((
                    surroundings_for(usual_steps, item),
                    ConstructionSite {
                        item_under_construction,
                        kind_of_unit_numbered_as_item,
                        ..site
                    },
                ));
            }
        }
    }

    for steps in [usual_steps, other_steps] {
        for square in COLONY_SQUARES {
            for town_halls in [
                standing(&[]),
                standing(&[SECOND_TOWN_HALL]),
                standing(&[SECOND_TOWN_HALL, THIRD_TOWN_HALL]),
            ] {
                for fields_reached in FIELDS_REACHED {
                    cases.push((
                        surroundings_for(steps, DOCKS),
                        ConstructionSite {
                            square,
                            buildings: town_halls,
                            fields_reached,
                            ..USUAL_SITE
                        },
                    ));
                }
            }
        }
    }

    cases
}

#[test]
fn eligible_to_build_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (surroundings, site) in construction_item_cases() {
        let item = surroundings.arguments[0];
        oracle_input.extend(surroundings.oracle_input());
        oracle_input.extend(site.oracle_input());
        let mut game = surroundings.game();
        site.build_into(&mut game, Some(item));
        extend_with_i16s(&mut ported_results, &[eligible_to_build(&game, item)]);
    }
    assert_matches_original("eligible_to_build", &oracle_input, &ported_results);
}

/// The cases about every construction item, each in a colony whose status has its top flag
/// set and one where it is clear.
///
/// Left out: an item past the buildings that the colony lacks and may not build, whose
/// line would be read from past the buildings' table.
#[test]
fn try_to_build_matches_the_original() {
    const BEING_PLANNED_FLAG: u8 = 0x80;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (surroundings, site_as_given) in construction_item_cases() {
        for status in [
            site_as_given.status | BEING_PLANNED_FLAG,
            site_as_given.status & !BEING_PLANNED_FLAG,
        ] {
            let site = ConstructionSite {
                status,
                ..site_as_given
            };
            let item = surroundings.arguments[0];
            let mut game = surroundings.game();
            site.build_into(&mut game, Some(item));
            let is_line_past_the_table = item >= BUILDING_COUNT
                && has_building(&game, item) == 0
                && eligible_to_build(&game, item) == 0;
            if is_line_past_the_table {
                continue;
            }
            oracle_input.extend(surroundings.oracle_input());
            oracle_input.extend(site.oracle_input());
            ported_results.push(u8::from(try_to_build(&mut game, item)));
            let colony = &game.colonies[CURRENT_COLONY].0;
            ported_results.push(colony[ConstructionSite::COLONY_ITEM_OFFSET]);
            ported_results.push(colony[COLONY_STATUS_OFFSET]);
        }
    }
    assert_matches_original("try_to_build", &oracle_input, &ported_results);
}

/// Colonies that may build much, little and nothing but "nothing": with every workshop and
/// founding father, with none, with too few people for anything, and already building an
/// item the rules refuse.
fn sites_with_different_choices() -> [ConstructionSite; 4] {
    const ARMOURY: usize = 3;
    const SHIPYARD: usize = 8;
    const LUMBER_MILL: usize = 36;
    const COLONIAL_ASSEMBLY: i8 = 11;

    [
        ConstructionSite {
            buildings: standing(&[ARMOURY, SHIPYARD, LUMBER_MILL]),
            least_population: 0,
            ..USUAL_SITE
        },
        ConstructionSite {
            first_father_byte: 0,
            status: 0,
            least_population: 0,
            ..USUAL_SITE
        },
        ConstructionSite {
            population: -1,
            least_population: 0,
            ..USUAL_SITE
        },
        ConstructionSite {
            item_under_construction: COLONIAL_ASSEMBLY,
            least_population: 0,
            ..USUAL_SITE
        },
    ]
}

fn choice_case(argument: i16) -> SurroundingsCase {
    let [usual_steps, _] = step_tables();
    SurroundingsCase {
        steps: usual_steps,
        continents: small_map_continents(),
        arguments: [argument, 0, 0],
    }
}

#[test]
fn count_eligible_builds_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for site in sites_with_different_choices() {
        let surroundings = choice_case(0);
        oracle_input.extend(surroundings.oracle_input());
        oracle_input.extend(site.oracle_input());
        let mut game = surroundings.game();
        site.build_into(&mut game, None);
        extend_with_i16s(&mut ported_results, &[count_eligible_builds(&game)]);
    }
    assert_matches_original("count_eligible_builds", &oracle_input, &ported_results);
}

/// Every number a colony's choices could have, one before the first and some past the last.
#[test]
fn nth_eligible_build_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for site in sites_with_different_choices() {
        for number in (-2..=51).chain([i16::MIN, i16::MAX]) {
            let surroundings = choice_case(number);
            oracle_input.extend(surroundings.oracle_input());
            oracle_input.extend(site.oracle_input());
            let mut game = surroundings.game();
            site.build_into(&mut game, None);
            extend_with_i16s(&mut ported_results, &[nth_eligible_build(&game, number)]);
        }
    }
    assert_matches_original("nth_eligible_build", &oracle_input, &ported_results);
}

/// The colony on four squares of the small map.
///
/// Left out: colonies so near the edge that a field is off the map, where the port refuses
/// to read from outside the plane.
#[test]
fn get_indian_matches_the_original() {
    const NOT_USED: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in field_cases(&[NOT_USED], &[(3, 3), (2, 5), (5, 2), (4, 4)]) {
        oracle_input.extend(case.oracle_input());
        let [column, row, _] = case.surroundings.arguments;
        ported_results.push(u8::from(get_indian(&case.game(), column, row)));
    }
    assert_matches_original("get_indian", &oracle_input, &ported_results);
}

/// Each surroundings case asked by each European power, a tribe and nobody; the squares
/// are held by every nation and by nobody.
#[test]
fn get_spotting_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[0, 1, 3, 4, 9, -1]) {
        oracle_input.extend(case.oracle_input());
        let [x, y, nation] = case.arguments;
        let seen_by = get_spotting(&case.game(), x, y, nation);
        extend_with_i16s(&mut ported_results, &[seen_by]);
    }
    assert_matches_original("get_spotting", &oracle_input, &ported_results);
}

/// Every place of the colony screen's map and one around it, in a colony whose jobs and
/// specialities hold a pattern and which has more people than any field names; the fields
/// are worked by the usual people and by a run of them that has the first colonist in it.
#[test]
fn get_yield_type_matches_the_original() {
    const WORK_PATTERN_SALT: usize = 157;
    const WORK_PATTERN_BYTES: usize = 64;
    const EVERYONE_WORKS_INSIDE: u8 = 127;
    const SPECIALTY_NOT_SET: i16 = 0x5555;
    const NOBODY: i16 = -1;
    const COLONY_POPULATION_OFFSET: usize = 31;
    const COLONY_JOBS_OFFSET: usize = 32;
    const NOT_USED: i16 = 0;

    let workers_from_the_first: [i8; FIELD_COUNT] = std::array::from_fn(|field| field as i8 - 2);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for workers in [FieldCase::workers(), workers_from_the_first] {
        for case in field_cases(&[NOT_USED], &[(3, 3)]) {
            let mut case_input = case.oracle_input();
            let workers_start = case_input.len() - FIELD_COUNT;
            case_input.truncate(workers_start);
            case_input.extend(workers.map(|worker| worker as u8));
            oracle_input.extend(case_input);

            let mut game = case.game();
            let colony = &mut game.colonies[CURRENT_COLONY].0;
            colony[COLONY_POPULATION_OFFSET] = EVERYONE_WORKS_INSIDE;
            for position in 0..WORK_PATTERN_BYTES {
                colony[COLONY_JOBS_OFFSET + position] = pattern_byte(position, WORK_PATTERN_SALT);
            }
            for (field, worker) in workers.into_iter().enumerate() {
                colony[COLONY_WORKPLACES_OFFSET + field] = worker as u8;
            }
            let [column, row, _] = case.surroundings.arguments;
            let answers = match get_yield_type(&game, column, row) {
                Some(work) => [work.job, work.specialty],
                None => [NOBODY, SPECIALTY_NOT_SET],
            };
            extend_with_i16s(&mut ported_results, &answers);
        }
    }
    assert_matches_original("get_yield_type", &oracle_input, &ported_results);
}

/// Each surroundings case's square as the corner of a block, wanting land, ocean, and
/// numbers that are neither.
#[test]
fn get_valid_square_2_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[0, 1, 2, -1]) {
        oracle_input.extend(case.oracle_input());
        let [corner_x, corner_y, wanted_ocean] = case.arguments;
        let found = planes::get_valid_square_2(&case.game(), corner_x, corner_y, wanted_ocean);
        let (x, y) = found.square.unwrap_or((NOT_SET, NOT_SET));
        extend_with_i16s(&mut ported_results, &[found.region, x, y]);
    }
    assert_matches_original("get_valid_square_2", &oracle_input, &ported_results);
}

/// A surroundings case with terrain and features of the test's own in place of the small
/// map's: what the original is sent, and the game the port is given.
fn surroundings_with_planes(
    case: &SurroundingsCase,
    terrain: &[u8; SMALL_MAP_BYTES],
    features: &[u8; SMALL_MAP_BYTES],
) -> (Vec<u8>, Game) {
    const ARGUMENT_BYTES: usize = 6;
    const PLANES_IN_A_CASE: usize = 3;

    let mut oracle_input = case.oracle_input();
    let terrain_start = oracle_input.len() - ARGUMENT_BYTES - PLANES_IN_A_CASE * SMALL_MAP_BYTES;
    let features_start = terrain_start + SMALL_MAP_BYTES;
    oracle_input[terrain_start..features_start].copy_from_slice(terrain);
    oracle_input[features_start..features_start + SMALL_MAP_BYTES].copy_from_slice(features);
    let mut game = case.game();
    game.map.terrain[..SMALL_MAP_BYTES].copy_from_slice(terrain);
    game.map.features[..SMALL_MAP_BYTES].copy_from_slice(features);
    (oracle_input, game)
}

/// Each square of a map that is sea lanes but for some ocean and some land, a third of them
/// holding units of nations that change from square to square, for a unit of each European
/// power, of nations past them, and with other flags beside its nation.
#[test]
fn square_ok_matches_the_original() {
    const UNIT: i16 = 0;
    const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
    const OWNER_BYTES: [i16; 9] = [0, 1, 2, 3, 0x13, 0x28, 0x0e, 0xf0, 0xff];

    let terrain: [u8; SMALL_MAP_BYTES] = std::array::from_fn(|position| match position % 7 {
        0 => OCEAN,
        4 => GRASSLAND,
        _ => SEA_LANE,
    });
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&OWNER_BYTES) {
        let (case_input, mut game) =
            surroundings_with_planes(&case, &terrain, &small_map_features());
        oracle_input.extend(case_input);
        let [x, y, owner_byte] = case.arguments;
        game.units.records[UNIT as usize].0[UNIT_OWNER_AND_FLAGS_OFFSET] = owner_byte as u8;
        ported_results.push(u8::from(planes::square_ok(&game, UNIT, x, y)));
    }
    assert_matches_original("square_ok", &oracle_input, &ported_results);
}

/// Bounds for a terrain byte, the lowest in a number's low byte and the highest in its
/// high byte: every terrain, the flat ones, the wooded ones, the water, single kinds, and
/// bounds that cross.
fn terrain_bounds_as_numbers() -> Vec<i16> {
    const BOUNDS: [(u8, u8); 8] = [
        (0, 31),
        (0, 7),
        (8, 23),
        (24, 26),
        (25, 25),
        (26, 26),
        (3, 3),
        (27, 5),
    ];

    BOUNDS
        .iter()
        .map(|(lowest, highest)| i16::from_le_bytes([*lowest, *highest]))
        .collect()
}

/// Each square of a map whose terrain bytes take every kind with hills, mountains and the
/// bits above them set and clear, asked about every terrain, the flat ones, the wooded
/// ones, the water, single kinds, and bounds that cross.
#[test]
fn scan_for_one_terrain_matches_the_original() {
    let terrain: [u8; SMALL_MAP_BYTES] = std::array::from_fn(|position| (position * 37 + 11) as u8);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&terrain_bounds_as_numbers()) {
        let (case_input, game) = surroundings_with_planes(&case, &terrain, &small_map_features());
        oracle_input.extend(case_input);
        let [x, y, bounds] = case.arguments;
        let [lowest, highest] = bounds.to_le_bytes();
        let is_found = planes::scan_for_one_terrain(&game, x, y, lowest, highest);
        ported_results.push(u8::from(is_found));
    }
    assert_matches_original("scan_for_one_terrain", &oracle_input, &ported_results);
}

/// Each surroundings case's square, counting neighbours with units, settlements, either,
/// roads, plowed ground, any feature at all and none; and a number whose low byte is the
/// feature for units: the original is handed one byte.
#[test]
fn count_plane1_around_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[1, 2, 3, 8, 0x40, 0xff, 0, 0x101]) {
        oracle_input.extend(case.oracle_input());
        let [x, y, features] = case.arguments;
        let count = count_plane1_around(&case.game(), x, y, features as u8);
        extend_with_i16s(&mut ported_results, &[count]);
    }
    assert_matches_original("count_plane1_around", &oracle_input, &ported_results);
}

/// Each square of the map of every terrain byte, asked how many neighbours have a terrain
/// between the bounds scan_for_one_terrain is asked about.
#[test]
fn scan_for_terrain_matches_the_original() {
    let terrain: [u8; SMALL_MAP_BYTES] = std::array::from_fn(|position| (position * 37 + 11) as u8);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&terrain_bounds_as_numbers()) {
        let (case_input, game) = surroundings_with_planes(&case, &terrain, &small_map_features());
        oracle_input.extend(case_input);
        let [x, y, bounds] = case.arguments;
        let [lowest, highest] = bounds.to_le_bytes();
        let count = scan_for_terrain(&game, x, y, lowest, highest);
        extend_with_i16s(&mut ported_results, &[count]);
    }
    assert_matches_original("scan_for_terrain", &oracle_input, &ported_results);
}

/// Each surroundings case asked, for each European power, two tribes, a nation nobody is,
/// and nobody, by a routine that notes the nation it finds beside a square.
fn assert_noted_neighbour_routine_matches(
    routine: &str,
    ported_routine: fn(&mut Game, i16, i16, i16) -> bool,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[0, 1, 2, 3, 5, 9, 15, -1]) {
        oracle_input.extend(case.oracle_input());
        let [x, y, nation] = case.arguments;
        let mut game = case.game();
        game.foreign_owner = NOT_SET;
        ported_results.push(u8::from(ported_routine(&mut game, x, y, nation)));
        extend_with_i16s(&mut ported_results, &[game.foreign_owner]);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn adjacent_foreign_owner_matches_the_original() {
    assert_noted_neighbour_routine_matches("adjacent_foreign_owner", adjacent_foreign_owner);
}

#[test]
fn zoc_2_matches_the_original() {
    assert_noted_neighbour_routine_matches("zoc_2", zoc_2);
}

#[test]
fn zoc_matches_the_original() {
    assert_noted_neighbour_routine_matches("zoc", zoc);
}

/// The usual map, a small one, one of a single square and one with no squares.
#[test]
fn map_init_matches_the_original() {
    const ONE_SQUARE: MapSize = MapSize {
        width: 1,
        height: 1,
    };

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in [USUAL_MAP, SMALL_MAP, ONE_SQUARE, NO_MAP] {
        extend_with_i16s(&mut oracle_input, &[map_size.width, map_size.height]);
        let mut game = game_with_patterned_planes(map_size);
        planes::map_init(&mut game);
        ported_results.extend(&game.map.continents);
    }
    assert_matches_original("map_init", &oracle_input, &ported_results);
}

/// For each tribe and a number whose low byte is the first tribe's: a village in a corner
/// of the map, inside it, and at squares the small map does not have; as the first
/// settlement, after one, after some, as the last the table holds, and when the table is
/// full and over-full.
///
/// Left out: nations that are not tribes, whose tribe record lies outside the tribes'
/// table; a negative number of settlements, which the port refuses; and squares outside the
/// map's planes.
#[test]
fn create_village_matches_the_original() {
    const SETTLEMENT_RECORD_BYTES: usize = 18;
    const TRIBE_RECORD_BYTES: usize = 78;
    const TRIBE_PATTERN_SALT: usize = 53;
    const NEW_VILLAGE_PATTERN_SALT: usize = 229;
    const SETTLEMENT_BEFORE: usize = 7;
    const TRIBE_BEFORE: usize = 2;
    const HEADER_SETTLEMENT_COUNT_OFFSET: usize = 26;
    const NATION_WITH_THE_LOW_BYTE_OF_THE_FIRST_TRIBE: i16 = 0x104;
    const PLACES: [(i16, i16); 5] = [(0, 0), (5, 4), (2, 3), (57, 71), (20, 30)];
    const SETTLEMENT_COUNTS: [i16; 6] = [0, 1, 5, 83, 84, 85];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in [USUAL_MAP, SMALL_MAP] {
        for nation in (4..=11).chain([NATION_WITH_THE_LOW_BYTE_OF_THE_FIRST_TRIBE]) {
            for (x, y) in PLACES {
                for settlement_count in SETTLEMENT_COUNTS {
                    extend_with_i16s(
                        &mut oracle_input,
                        &[
                            map_size.width,
                            map_size.height,
                            nation,
                            x,
                            y,
                            settlement_count,
                        ],
                    );
                    let mut game = game_with_patterned_planes(map_size);
                    for (tribe, record) in game.tribes.iter_mut().enumerate() {
                        for (offset, byte) in record.0.iter_mut().enumerate() {
                            *byte = pattern_byte(
                                tribe * TRIBE_RECORD_BYTES + offset,
                                TRIBE_PATTERN_SALT,
                            );
                        }
                    }
                    for (settlement, record) in game.settlements.iter_mut().enumerate() {
                        for (offset, byte) in record.0.iter_mut().enumerate() {
                            *byte = pattern_byte(
                                settlement * SETTLEMENT_RECORD_BYTES + offset,
                                NEW_VILLAGE_PATTERN_SALT,
                            );
                        }
                    }
                    game.header.0[HEADER_SETTLEMENT_COUNT_OFFSET..][..2]
                        .copy_from_slice(&settlement_count.to_le_bytes());
                    game.current.settlement_requested = SETTLEMENT_BEFORE as i16;
                    game.current.settlement_record = SETTLEMENT_BEFORE;
                    game.current.tribe_requested = TRIBE_BEFORE as i16;
                    game.current.tribe_record = TRIBE_BEFORE;
                    game.current.tribe_nation = TRIBE_BEFORE as i16 + 4;

                    let village = create_village(&mut game, nation, x, y);
                    extend_with_i16s(
                        &mut ported_results,
                        &[
                            village,
                            game.header.settlement_count(),
                            game.current.settlement_requested,
                            game.current.settlement_record as i16,
                            game.current.tribe_requested,
                            game.current.tribe_nation,
                            game.current.tribe_record as i16,
                        ],
                    );
                    ported_results.extend(game.settlements.iter().flat_map(|record| record.0));
                    ported_results.extend(&game.map.features);
                    ported_results.extend(&game.map.continents);
                }
            }
        }
    }
    assert_matches_original("create_village", &oracle_input, &ported_results);
}

/// Left out of the comparison: a negative number of settlements, with which the new
/// record would lie before the settlements' table.
#[test]
#[should_panic(expected = "base_defenders")]
fn no_village_is_created_before_the_table() {
    let mut game = game_with_patterned_planes(USUAL_MAP);
    game.header.0[26..28].copy_from_slice(&(-1i16).to_le_bytes());
    create_village(&mut game, 4, 0, 0);
}

/// The first colony, the next and the last, standing on each surroundings case's square.
#[test]
fn colony_tile_nibble_matches_the_original() {
    const COLONY_X_OFFSET: usize = 0;
    const COLONY_Y_OFFSET: usize = 1;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in surroundings_cases(&[0, 1, 47]) {
        oracle_input.extend(case.oracle_input());
        let [x, y, colony] = case.arguments;
        let mut game = case.game();
        game.colonies[colony as usize].0[COLONY_X_OFFSET] = x as u8;
        game.colonies[colony as usize].0[COLONY_Y_OFFSET] = y as u8;
        let region = planes::colony_tile_nibble(&game, colony);
        extend_with_i16s(&mut ported_results, &[region]);
    }
    assert_matches_original("colony_tile_nibble", &oracle_input, &ported_results);
}

/// A unit or a colony put on the map for valid_port: its column, its row, and its kind or
/// its nation.
type PortPlace = (u8, u8, u8);

/// With both sets of steps and of continent bytes: the first colony, the second, a colony
/// that does not exist and no colony; a unit and none; the colonies' nation on turn and
/// another; a colonist, a wagon train, the first ship, the last, and the kinds on either
/// side of the ships; standing inland, on the coast, at sea, on a lake, on the map's border
/// and off the map; and the first colony inland, on the coast, beside a lake and beside the
/// sea lane.
#[test]
fn valid_port_matches_the_original() {
    const PORT_UNIT: i16 = 3;
    const NO_UNIT: i16 = -1;
    const COLONY_CURRENT_BEFORE: usize = 1;
    const COLONY_COUNT: i16 = 2;
    const COLONIES_NATION: u8 = 1;
    const UNIT_X_OFFSET: usize = 0;
    const UNIT_Y_OFFSET: usize = 1;
    const UNIT_KIND_OFFSET: usize = 2;
    const COLONY_X_OFFSET: usize = 0;
    const COLONY_Y_OFFSET: usize = 1;
    const COLONY_NATION_OFFSET: usize = 26;
    const HEADER_TURN_NATION_OFFSET: usize = 20;
    const HEADER_COLONY_COUNT_OFFSET: usize = 30;
    const COLONIES_ASKED: [i16; 4] = [0, 1, 5, NO_COLONY];
    const UNIT_KINDS: [u8; 6] = [0, 10, 12, 13, 18, 19];
    const UNIT_SQUARES: [(u8, u8); 6] = [(2, 2), (4, 3), (6, 3), (1, 5), (0, 4), (255, 255)];
    const FIRST_COLONY_SQUARES: [(u8, u8); 4] = [(2, 2), (4, 3), (1, 4), (3, 5)];
    const SECOND_COLONY: PortPlace = (4, 6, COLONIES_NATION);

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for steps in step_tables() {
        for continents in [
            small_map_continents(),
            small_map_continents_with_no_region(),
        ] {
            for colony in COLONIES_ASKED {
                for unit_index in [PORT_UNIT, NO_UNIT] {
                    for nation_on_turn in [i16::from(COLONIES_NATION), 2] {
                        let case = SurroundingsCase {
                            steps,
                            continents,
                            arguments: [colony, unit_index, nation_on_turn],
                        };
                        for unit_kind in UNIT_KINDS {
                            for (unit_x, unit_y) in UNIT_SQUARES {
                                for (colony_x, colony_y) in FIRST_COLONY_SQUARES {
                                    let unit: PortPlace = (unit_x, unit_y, unit_kind);
                                    let colonies: [PortPlace; 2] =
                                        [(colony_x, colony_y, COLONIES_NATION), SECOND_COLONY];
                                    oracle_input.extend(case.oracle_input());
                                    oracle_input.extend([unit.0, unit.1, unit.2]);
                                    for (x, y, nation) in colonies {
                                        oracle_input.extend([x, y, nation]);
                                    }

                                    let mut game = case.game();
                                    let record = &mut game.units.records[PORT_UNIT as usize];
                                    record.0[UNIT_X_OFFSET] = unit.0;
                                    record.0[UNIT_Y_OFFSET] = unit.1;
                                    record.0[UNIT_KIND_OFFSET] = unit.2;
                                    for (record, (x, y, nation)) in
                                        game.colonies.iter_mut().zip(colonies)
                                    {
                                        record.0[COLONY_X_OFFSET] = x;
                                        record.0[COLONY_Y_OFFSET] = y;
                                        record.0[COLONY_NATION_OFFSET] = nation;
                                    }
                                    game.header.0[HEADER_TURN_NATION_OFFSET..][..2]
                                        .copy_from_slice(&nation_on_turn.to_le_bytes());
                                    game.header.0[HEADER_COLONY_COUNT_OFFSET..][..2]
                                        .copy_from_slice(&COLONY_COUNT.to_le_bytes());
                                    game.current.colony_record = COLONY_CURRENT_BEFORE;
                                    game.ocean_x = NOT_SET;
                                    game.ocean_y = NOT_SET;
                                    let is_valid = valid_port(&mut game, colony, unit_index);
                                    ported_results.push(u8::from(is_valid));
                                    extend_with_i16s(
                                        &mut ported_results,
                                        &[
                                            game.ocean_x,
                                            game.ocean_y,
                                            game.current.colony_record as i16,
                                        ],
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("valid_port", &oracle_input, &ported_results);
}

/// Picks from lists in a fixed order that looks shuffled, so that the cases of one test mix
/// their choices without the test listing every combination.
struct Shuffler(u32);

impl Shuffler {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[(self.next() >> 8) as usize % choices.len()]
    }
}

struct YieldCase {
    field: FieldCase,
    terrain_byte: u8,
    feature_byte: u8,
    job: u8,
    specialty: u8,
    population: u8,
    nation: u8,
    status: u8,
    has_docks: bool,
    father_bits: [u8; 4],
    bells: i32,
    bells_for_full_support: i32,
    control: i16,
    difficulty: i16,
    scenery_seed: i16,
    is_catch_counted_as_food: i16,
    bonus_resource: i16,
    yield_modulus: i16,
}

impl YieldCase {
    const WORKER_COUNT: usize = 3;
    const NOBODY: i8 = -1;
    const TERRAIN_FACTS_PATTERN_SALT: usize = 293;
    const DEPLETION_ROLLS_BEFORE: u8 = 254;
    const DOCKS_BIT: u8 = 0x40;

    /// The first colonists take turns at the fields, and every fifth field is left alone.
    fn workers() -> [i8; FIELD_COUNT] {
        std::array::from_fn(|field| {
            if field % 5 == 4 {
                YieldCase::NOBODY
            } else {
                (field % YieldCase::WORKER_COUNT) as i8
            }
        })
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.field.oracle_input();
        input.truncate(input.len() - FIELD_COUNT);
        input.extend(YieldCase::workers().map(|worker| worker as u8));
        input.extend([
            self.terrain_byte,
            self.feature_byte,
            self.job,
            self.specialty,
            self.population,
            self.nation,
            self.status,
            u8::from(self.has_docks),
        ]);
        input.extend(self.father_bits);
        input.extend(self.bells.to_le_bytes());
        input.extend(self.bells_for_full_support.to_le_bytes());
        extend_with_i16s(
            &mut input,
            &[
                self.control,
                self.difficulty,
                self.scenery_seed,
                self.is_catch_counted_as_food,
                self.bonus_resource,
                self.yield_modulus,
            ],
        );
        input
    }

    fn game(&self) -> Game {
        const COLONY_NATION_OFFSET: usize = 26;
        const COLONY_STATUS_OFFSET: usize = 28;
        const COLONY_POPULATION_OFFSET: usize = 31;
        const COLONY_JOBS_OFFSET: usize = 32;
        const COLONY_SPECIALTIES_OFFSET: usize = 64;
        const COLONY_BUILDING_BITS_OFFSET: usize = 132;
        const COLONY_BELLS_OFFSET: usize = 194;
        const COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET: usize = 198;
        const NATION_TEXT_CONTROL_OFFSET: usize = 49;
        const HEADER_DIFFICULTY_OFFSET: usize = 38;

        let mut game = self.field.game();
        let [column, row, _] = self.field.surroundings.arguments;
        let x = i16::from(self.field.colony_square.0) + column - 2;
        let y = i16::from(self.field.colony_square.1) + row - 2;
        let square = (x + y * SMALL_MAP_WITH_PLACES.width) as usize;
        game.map.terrain[square] = self.terrain_byte;
        game.map.features[square] = self.feature_byte;
        for (kind, facts) in game.terrain_facts.iter_mut().enumerate() {
            for (offset, byte) in facts.0.iter_mut().enumerate() {
                let patterned =
                    pattern_byte(kind * 16 + offset, YieldCase::TERRAIN_FACTS_PATTERN_SALT);
                *byte = (i16::from(patterned) % self.yield_modulus) as u8;
            }
        }
        game.terrain_bonuses = [self.bonus_resource; 32];
        game.current.colony_requested = CURRENT_COLONY as i16;
        let colony = &mut game.colonies[CURRENT_COLONY].0;
        for worker in 0..YieldCase::WORKER_COUNT {
            colony[COLONY_JOBS_OFFSET + worker] = self.job;
            colony[COLONY_SPECIALTIES_OFFSET + worker] = self.specialty;
        }
        for (field, worker) in YieldCase::workers().into_iter().enumerate() {
            colony[COLONY_WORKPLACES_OFFSET + field] = worker as u8;
        }
        colony[COLONY_POPULATION_OFFSET] = self.population;
        colony[COLONY_NATION_OFFSET] = self.nation;
        colony[COLONY_STATUS_OFFSET] = self.status;
        colony[COLONY_BUILDING_BITS_OFFSET] = if self.has_docks {
            YieldCase::DOCKS_BIT
        } else {
            0
        };
        colony[COLONY_BELLS_OFFSET..][..4].copy_from_slice(&self.bells.to_le_bytes());
        colony[COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET..][..4]
            .copy_from_slice(&self.bells_for_full_support.to_le_bytes());
        let nation = usize::from(self.nation);
        game.nations[nation].0[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&self.father_bits);
        game.nation_texts[nation].0[NATION_TEXT_CONTROL_OFFSET] = self.control as u8;
        game.header.0[HEADER_DIFFICULTY_OFFSET] = self.difficulty as u8;
        game.scenery_seed = self.scenery_seed;
        game.depletion_rolls = YieldCase::DEPLETION_ROLLS_BEFORE;
        game
    }
}

/// Forty thousand colonists at work: at every place of the colony screen's map, by the land
/// and by the sea, on every kind of terrain with and without rivers, roads, plowing and
/// mined-out ground, at each outdoor job, as experts, converts and neither, in colonies of different sizes and loyalties, with and
/// without docks, Henry Hudson and Simon Bolivar, played by a person or the computer at
/// every level of difficulty, with each bonus resource and with terrain that yields little,
/// more, and a lot. Every eighth is a fisherman where every square with a resource has
/// fish, which add nothing to a catch of nothing.
///
/// Left out: colonies whose fields lie off the map, where the port refuses to read from
/// outside the plane; fields worked by a unit on the colony's square; a nation past the
/// four powers; and jobs done indoors, whose yield on hills the original reads from past
/// the facts about terrain.
#[test]
fn compute_yield_matches_the_original() {
    const CASE_COUNT: usize = 40_000;
    const NOT_USED: i16 = 0;
    const TERRAIN_BYTES: [u8; 24] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 16, 23, 24, 25, 26, 0x42, 0xc2, 0x49, 0x21, 0xa3, 0x59,
        0xd9, 0x45, 0xc4,
    ];
    const FEATURE_BYTES: [u8; 8] = [0, 0x02, 0x08, 0x04, 0x40, 0x4c, 0x44, 0x0c];
    const JOBS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 4, 7, 8];
    const OTHER_SPECIALTIES: [u8; 4] = [27, 19, 0, 8];
    const POPULATIONS: [u8; 4] = [3, 8, 30, 127];
    const STATUSES: [u8; 5] = [0, 0x02, 0x04, 0x06, 0x80];
    const BELLS: [(i32, i32); 5] = [(0, 0), (50, 100), (100, 100), (10, 200), (300, 200)];
    const FATHERS: [[u8; 4]; 4] = [[0; 4], [0, 0x01, 0, 0], [0, 0, 0x04, 0], [0xff; 4]];
    const FLAGS: [i16; 3] = [0, 1, 0x100];
    const BONUS_RESOURCES: [i16; 9] = [0, 1, 2, 4, 6, 7, 9, 12, 13];
    const YIELD_MODULI: [i16; 3] = [3, 7, 256];
    const FISHERMAN: u8 = 8;
    const FISH_RESOURCE: i16 = 7;

    let fields: Vec<FieldCase> = field_cases(&[NOT_USED], &[(3, 3), (5, 4)])
        .into_iter()
        .filter(|field| {
            let [column, row, _] = field.surroundings.arguments;
            (0..=4).contains(&column) && (0..=4).contains(&row)
        })
        .collect();
    let mut shuffler = Shuffler(0x2545_f491);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case_number in 0..CASE_COUNT {
        let field = &fields[case_number % fields.len()];
        let [column, row, _] = field.surroundings.arguments;
        let is_fishing_for_the_resource = case_number.is_multiple_of(8);
        let job = if is_fishing_for_the_resource {
            FISHERMAN
        } else {
            shuffler.pick(&JOBS)
        };
        let is_expert = shuffler.next().is_multiple_of(3);
        let (bells, bells_for_full_support) = shuffler.pick(&BELLS);
        let case = YieldCase {
            field: FieldCase {
                surroundings: SurroundingsCase {
                    steps: field.surroundings.steps,
                    continents: field.surroundings.continents,
                    arguments: field.surroundings.arguments,
                },
                colony_square: field.colony_square,
            },
            terrain_byte: shuffler.pick(&TERRAIN_BYTES),
            feature_byte: shuffler.pick(&FEATURE_BYTES),
            job,
            specialty: if is_expert {
                job
            } else {
                shuffler.pick(&OTHER_SPECIALTIES)
            },
            population: shuffler.pick(&POPULATIONS),
            nation: shuffler.pick(&[0, 1, 2, 3]),
            status: shuffler.pick(&STATUSES),
            has_docks: shuffler.pick(&[false, true, true]),
            father_bits: shuffler.pick(&FATHERS),
            bells,
            bells_for_full_support,
            control: shuffler.pick(&[0, 1]),
            difficulty: shuffler.pick(&[0, 1, 2, 3, 4]),
            scenery_seed: (shuffler.next() % 48) as i16 - 3,
            is_catch_counted_as_food: shuffler.pick(&FLAGS),
            bonus_resource: if is_fishing_for_the_resource {
                FISH_RESOURCE
            } else {
                shuffler.pick(&BONUS_RESOURCES)
            },
            yield_modulus: shuffler.pick(&YIELD_MODULI),
        };
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        let made = compute_yield(&mut game, column, row, case.is_catch_counted_as_food != 0);
        extend_with_i16s(&mut ported_results, &[made.amount, made.kind]);
        ported_results.push(game.depletion_rolls);
    }
    assert_matches_original("compute_yield", &oracle_input, &ported_results);
}

/// A colony with its surroundings, its nation and the tables its production is read from.
struct ProductionCase {
    steps: StepTables,
    terrain: [u8; SMALL_MAP_BYTES],
    features: [u8; SMALL_MAP_BYTES],
    colony: [u8; ProductionCase::COLONY_BYTES],
    nation_flags: u8,
    tax: i8,
    father_bits: [u8; 4],
    control: u8,
    difficulty: u8,
    last_tribe_adjective_high_byte: u8,
    upkeep: fn(usize) -> i8,
    scenery_seed: i16,
    bonus_resource: i16,
    yield_modulus: i16,
}

impl ProductionCase {
    const COLONY_BYTES: usize = 202;
    const BUILDING_COUNT: usize = 42;
    const BUILDING_JOB_COUNT: usize = 19;
    const BUILDINGS_IN_A_LINE: usize = 3;
    const NO_BUILDING: i8 = -1;
    const FIRST_JOB_IN_A_BUILDING: usize = 9;
    const LAST_TRIBE: usize = 7;
    const TRIBE_WORDS_BYTES: usize = 6;
    const TRIBE_ADJECTIVE_HIGH_BYTE_OFFSET: usize = 3;
    const TERRAIN_FACTS_PATTERN_SALT: usize = 293;
    const TALLIED_GOODS_COUNT: usize = 20;
    const PRODUCTION_BEFORE: i16 = 400;
    const CONSUMPTION_BEFORE: i16 = 100;
    const DEFICIT_BEFORE: i16 = 200;
    const SHORTFALL_BEFORE: i16 = 300;
    const BYTE_BEFORE: u8 = 0x77;

    /// The buildings come in lines of three, each built up into the next.
    fn greater_building(building: usize) -> i8 {
        if building % Self::BUILDINGS_IN_A_LINE == Self::BUILDINGS_IN_A_LINE - 1 {
            Self::NO_BUILDING
        } else {
            building as i8 + 1
        }
    }

    /// The jobs done in a building each have a line of their own; the others have none.
    fn building_of_job(job: usize) -> i8 {
        if job < Self::FIRST_JOB_IN_A_BUILDING {
            Self::NO_BUILDING
        } else {
            ((job - Self::FIRST_JOB_IN_A_BUILDING + 1) * Self::BUILDINGS_IN_A_LINE) as i8
        }
    }

    fn tally_before(first: i16) -> [i16; Self::TALLIED_GOODS_COUNT] {
        std::array::from_fn(|goods| first + goods as i16)
    }

    fn nation(&self) -> usize {
        const COLONY_NATION_OFFSET: usize = 26;

        usize::from(self.colony[COLONY_NATION_OFFSET])
    }

    fn oracle_input(&self) -> Vec<u8> {
        const NOT_USED: [i16; 3] = [0; 3];

        let mut input = Vec::new();
        let step_bytes = |steps: &[i8]| steps.iter().map(|step| *step as u8).collect::<Vec<u8>>();
        input.extend(step_bytes(&self.steps.column_steps));
        input.extend(step_bytes(&self.steps.row_steps));
        input.extend(step_bytes(&self.steps.field_column_steps));
        input.extend(step_bytes(&self.steps.field_row_steps));
        input.extend(self.terrain);
        input.extend(self.features);
        input.extend(small_map_continents());
        extend_with_i16s(&mut input, &NOT_USED);

        input.extend(self.colony);
        input.push(self.nation_flags);
        input.push(self.tax as u8);
        input.extend(self.father_bits);
        input.push(self.control);
        input.push(self.difficulty);
        let mut last_tribe_words = [0; Self::TRIBE_WORDS_BYTES];
        last_tribe_words[Self::TRIBE_ADJECTIVE_HIGH_BYTE_OFFSET] =
            self.last_tribe_adjective_high_byte;
        input.extend(last_tribe_words);
        for building in 0..Self::BUILDING_COUNT {
            input.push(Self::greater_building(building) as u8);
            input.push((self.upkeep)(building) as u8);
        }
        input.extend((0..Self::BUILDING_JOB_COUNT).map(|job| Self::building_of_job(job) as u8));
        extend_with_i16s(
            &mut input,
            &[self.scenery_seed, self.bonus_resource, self.yield_modulus],
        );
        input
    }

    fn game(&self) -> Game {
        const NATION_FLAGS_OFFSET: usize = 0;
        const NATION_TAX_OFFSET: usize = 1;
        const NATION_TEXT_CONTROL_OFFSET: usize = 49;
        const HEADER_DIFFICULTY_OFFSET: usize = 38;
        const BUILDING_GREATER_OFFSET: usize = 4;
        const BUILDING_UPKEEP_OFFSET: usize = 9;

        let mut game = game_with_small_map();
        game.map.terrain[..SMALL_MAP_BYTES].copy_from_slice(&self.terrain);
        game.map.features[..SMALL_MAP_BYTES].copy_from_slice(&self.features);
        game.steps = self.steps;
        game.colonies[CURRENT_COLONY].0 = self.colony;
        game.current.colony_record = CURRENT_COLONY;
        game.current.colony_requested = CURRENT_COLONY as i16;

        let nation = self.nation();
        game.nations[nation].0[NATION_FLAGS_OFFSET] = self.nation_flags;
        game.nations[nation].0[NATION_TAX_OFFSET] = self.tax as u8;
        game.nations[nation].0[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&self.father_bits);
        game.nation_texts[nation].0[NATION_TEXT_CONTROL_OFFSET] = self.control;
        game.header.0[HEADER_DIFFICULTY_OFFSET] = self.difficulty;
        game.tribe_words[Self::LAST_TRIBE].0[Self::TRIBE_ADJECTIVE_HIGH_BYTE_OFFSET] =
            self.last_tribe_adjective_high_byte;
        let lined_buildings = game.buildings.iter_mut().take(Self::BUILDING_COUNT);
        for (building, facts) in lined_buildings.enumerate() {
            facts.0[BUILDING_GREATER_OFFSET] = Self::greater_building(building) as u8;
            facts.0[BUILDING_UPKEEP_OFFSET] = (self.upkeep)(building) as u8;
        }
        for (job, building) in game.building_of_job.iter_mut().enumerate() {
            *building = Self::building_of_job(job) as u8;
        }
        for (kind, facts) in game.terrain_facts.iter_mut().enumerate() {
            for (offset, byte) in facts.0.iter_mut().enumerate() {
                let patterned = pattern_byte(kind * 16 + offset, Self::TERRAIN_FACTS_PATTERN_SALT);
                *byte = (i16::from(patterned) % self.yield_modulus) as u8;
            }
        }
        game.terrain_bonuses = [self.bonus_resource; 32];
        game.scenery_seed = self.scenery_seed;

        game.cash_flow.production = Self::tally_before(Self::PRODUCTION_BEFORE);
        game.cash_flow.consumption = Self::tally_before(Self::CONSUMPTION_BEFORE);
        game.cash_flow.deficit = Self::tally_before(Self::DEFICIT_BEFORE);
        game.cash_flow.shortfall = Self::tally_before(Self::SHORTFALL_BEFORE);
        game.center_food = Self::BYTE_BEFORE;
        game.center_goods = Self::BYTE_BEFORE as i8;
        game.center_amount = Self::BYTE_BEFORE as i8;
        game.fish_food = Self::BYTE_BEFORE;
        game.depletion_rolls = Self::BYTE_BEFORE;
        game.bells_extra = Self::BYTE_BEFORE;
        game
    }

    fn answer_of(game: &Game) -> Vec<u8> {
        let mut answer = Vec::new();
        let cash_flow = &game.cash_flow;
        for tally in [
            &cash_flow.production,
            &cash_flow.consumption,
            &cash_flow.deficit,
            &cash_flow.shortfall,
        ] {
            extend_with_i16s(&mut answer, tally);
        }
        answer.extend([
            game.center_food,
            game.center_goods as u8,
            game.center_amount as u8,
            game.fish_food,
            game.depletion_rolls,
            game.bells_extra,
        ]);
        answer
    }
}

fn upkeep_by_level(building: usize) -> i8 {
    [0, 5, -5][building % ProductionCase::BUILDINGS_IN_A_LINE]
}

fn upkeep_everywhere(_building: usize) -> i8 {
    10
}

/// The record of a colony whose first people work fields at outdoor jobs and whose other
/// people have jobs done in buildings, or none.
fn colony_at_work(shuffler: &mut Shuffler, population: i8) -> [u8; ProductionCase::COLONY_BYTES] {
    const COLONY_PATTERN_SALT: usize = 311;
    const COLONY_NATION_OFFSET: usize = 26;
    const COLONY_STATUS_OFFSET: usize = 28;
    const COLONY_POPULATION_OFFSET: usize = 31;
    const COLONY_JOBS_OFFSET: usize = 32;
    const COLONY_SPECIALTIES_OFFSET: usize = 64;
    const COLONY_BUILDING_BITS_OFFSET: usize = 132;
    const COLONY_BUILDING_BYTES: usize = 6;
    const COLONY_WAREHOUSE_LEVEL_OFFSET: usize = 149;
    const COLONY_STOCK_OFFSET: usize = 154;
    const COLONY_BELLS_OFFSET: usize = 194;
    const COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET: usize = 198;
    const HORSES: usize = 8;
    const STOCKED_GOODS_COUNT: usize = 16;
    const PEOPLE_WITH_A_JOB_OF_THEIR_OWN: usize = 32;
    const NOBODY: i8 = -1;

    const COLONY_SQUARES: [(u8, u8); 2] = [(3, 3), (4, 4)];
    const STATUSES: [u8; 5] = [0, 0x02, 0x04, 0x06, 0xf9];
    const OUTDOOR_JOBS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 0, 6];
    const OTHER_JOBS: [u8; 14] = [9, 10, 11, 12, 13, 14, 15, 16, 17, 17, 16, 13, 0, 200];
    const OTHER_SPECIALTIES: [u8; 5] = [25, 26, 27, 19, 0];
    const BUILDING_BYTES: [u8; 5] = [0x00, 0xff, 0x6d, 0x92, 0x40];
    const STOCKS: [i16; 5] = [0, 5, 50, 300, -4];
    const HERDS: [i16; 14] = [-5, 0, 1, 2, 25, 26, 50, 51, 99, 100, 150, 250, 301, 32_000];
    const BELLS: [(i32, i32); 5] = [(0, 0), (50, 100), (100, 100), (10, 200), (300, 200)];

    let mut colony: [u8; ProductionCase::COLONY_BYTES] =
        std::array::from_fn(|position| pattern_byte(position, COLONY_PATTERN_SALT));
    let (x, y) = shuffler.pick(&COLONY_SQUARES);
    colony[PLACE_X_OFFSET] = x;
    colony[PLACE_Y_OFFSET] = y;
    colony[COLONY_NATION_OFFSET] = shuffler.pick(&[0, 1, 2, 3]);
    colony[COLONY_STATUS_OFFSET] = shuffler.pick(&STATUSES);
    colony[COLONY_POPULATION_OFFSET] = population as u8;

    let people = usize::try_from(population).unwrap_or(0);
    let mut field_workers = 0;
    for field in 0..FIELD_COUNT {
        let is_worked = field_workers < people && shuffler.next().is_multiple_of(2);
        colony[COLONY_WORKPLACES_OFFSET + field] = if is_worked {
            field_workers += 1;
            (field_workers - 1) as u8
        } else {
            NOBODY as u8
        };
    }
    for person in 0..PEOPLE_WITH_A_JOB_OF_THEIR_OWN {
        let job = if person < field_workers {
            shuffler.pick(&OUTDOOR_JOBS)
        } else {
            shuffler.pick(&OTHER_JOBS)
        };
        let is_expert = shuffler.next().is_multiple_of(3);
        colony[COLONY_JOBS_OFFSET + person] = job;
        colony[COLONY_SPECIALTIES_OFFSET + person] = if is_expert {
            job
        } else {
            shuffler.pick(&OTHER_SPECIALTIES)
        };
    }
    for byte in 0..COLONY_BUILDING_BYTES {
        colony[COLONY_BUILDING_BITS_OFFSET + byte] = shuffler.pick(&BUILDING_BYTES);
    }
    colony[COLONY_WAREHOUSE_LEVEL_OFFSET] = shuffler.pick(&[0, 1, 2]);
    for goods in 0..STOCKED_GOODS_COUNT {
        let stock = if goods == HORSES {
            shuffler.pick(&HERDS)
        } else {
            shuffler.pick(&STOCKS)
        };
        colony[COLONY_STOCK_OFFSET + goods * 2..][..2].copy_from_slice(&stock.to_le_bytes());
    }
    let (bells, bells_for_full_support) = shuffler.pick(&BELLS);
    colony[COLONY_BELLS_OFFSET..][..4].copy_from_slice(&bells.to_le_bytes());
    colony[COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET..][..4]
        .copy_from_slice(&bells_for_full_support.to_le_bytes());
    colony
}

/// Eight thousand colonies' turns: on both squares that keep every field on the small map,
/// over terrain of every kind with and without rivers, roads, plowing and mined-out ground,
/// with nobody, one, a few, many and more people than have a job of their own, some working
/// fields at outdoor jobs as experts, servants, criminals, converts and others, the rest at
/// the jobs done in buildings, at an outdoor job without a field and at a number that is no
/// job; with every mix of buildings, three levels of warehouse, herds that cannot breed,
/// that breed with and without stables and that outgrow the warehouse, stocks that cover
/// what is used and that do not, rebels of every mark, each nation led by a person or the
/// computer at every level of difficulty, with and without Thomas Jefferson, Thomas Paine
/// and the other fathers, taxed nothing, a little and a lot, with each bonus resource, and
/// with terrain that yields nothing, little, more, and (for small colonies) more than a
/// signed byte holds.
///
/// Left out: colonies whose fields lie off the map, people working a field at a job done in
/// a building, a nation past the four powers and a difficulty past the hardest, all of
/// which the routines beneath refuse; a negative tax rate and bells past what 16 bits hold
/// once multiplied by the tax rate, where the original's 16-bit product differs from the
/// oracle's; and big colonies on the richest terrain, whose production of one kind of goods
/// would pass 16 bits.
#[test]
fn compute_colony_yield_matches_the_original() {
    const CASE_COUNT: usize = 8_000;
    const TERRAIN_BYTES: [u8; 27] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 16, 17, 23, 24, 25, 26, 0x42, 0xc2, 0x49, 0x51, 0x21,
        0xa3, 0x59, 0xd9, 0x45, 0xc4,
    ];
    const FEATURE_BYTES: [u8; 8] = [0, 0x02, 0x08, 0x04, 0x40, 0x4c, 0x44, 0x0c];
    const POPULATIONS: [i8; 8] = [0, 1, 3, 3, 8, 20, 32, 40];
    const FEW_PEOPLE: i8 = 3;
    const FATHERS: [[u8; 4]; 6] = [
        [0; 4],
        [0, 0x80, 0, 0],
        [0, 0, 0x02, 0],
        [0, 0x80, 0x02, 0],
        [0, 0x01, 0x04, 0],
        [0xff; 4],
    ];
    const NATION_FLAGS: [u8; 3] = [0x00, 0x10, 0xef];
    const TAXES: [i8; 3] = [0, 7, 30];
    const BONUS_RESOURCES: [i16; 9] = [0, 1, 2, 4, 6, 7, 9, 12, 13];
    const MODEST_YIELD_MODULI: [i16; 4] = [1, 3, 7, 40];
    const EVERY_BYTE: i16 = 256;

    let mut shuffler = Shuffler(0x6c07_8965);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case_number in 0..CASE_COUNT {
        let population = shuffler.pick(&POPULATIONS);
        let is_richest_terrain = population <= FEW_PEOPLE && case_number.is_multiple_of(2);
        let case = ProductionCase {
            steps: step_tables()[0],
            terrain: std::array::from_fn(|_| shuffler.pick(&TERRAIN_BYTES)),
            features: std::array::from_fn(|_| shuffler.pick(&FEATURE_BYTES)),
            colony: colony_at_work(&mut shuffler, population),
            nation_flags: shuffler.pick(&NATION_FLAGS),
            tax: shuffler.pick(&TAXES),
            father_bits: shuffler.pick(&FATHERS),
            control: shuffler.pick(&[0, 1]),
            difficulty: shuffler.pick(&[0, 1, 2, 3, 4]),
            last_tribe_adjective_high_byte: shuffler.pick(&[0, 1, 0x80]),
            upkeep: shuffler.pick(&[upkeep_by_level as fn(usize) -> i8, upkeep_everywhere]),
            scenery_seed: (shuffler.next() % 48) as i16 - 3,
            bonus_resource: shuffler.pick(&BONUS_RESOURCES),
            yield_modulus: if is_richest_terrain {
                EVERY_BYTE
            } else {
                shuffler.pick(&MODEST_YIELD_MODULI)
            },
        };
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        compute_colony_yield(&mut game);
        ported_results.extend(ProductionCase::answer_of(&game));
    }
    assert_matches_original("compute_colony_yield", &oracle_input, &ported_results);
}

/// A settlement asked for a square of its land, and everything the price depends on.
struct BribeCase {
    square: (i16, i16),
    nation: i16,
    settlements: [[u8; BribeCase::SETTLEMENT_BYTES]; BribeCase::SETTLEMENT_COUNT],
    settlement_count: i16,
    settlement: i16,
    turn_nation: i16,
    anger: i16,
    scenery_seed: i16,
    bonus_resource: i16,
    level: u8,
    land_sales: u8,
    difficulty: u8,
    control: u8,
    population: u8,
    father_bits: [u8; 4],
}

impl BribeCase {
    const SETTLEMENT_BYTES: usize = 18;
    const SETTLEMENT_COUNT: usize = 3;
    const TRIBE_BYTES: usize = 78;
    const TRIBE_PATTERN_SALT: usize = 331;
    const TRIBE_LEVEL_OFFSET: usize = 2;
    const TRIBE_LAND_SALES_OFFSET: usize = 5;
    const TRIBE_ANGER_OFFSET: usize = 70;
    /// Each tribe differs from the one before by a level, a square of land sold and this
    /// much anger.
    const LEVEL_COUNT: u8 = 4;
    const ANGER_STEP: i16 = 25;
    const NOT_USED: u8 = 0;

    fn oracle_input(&self) -> Vec<u8> {
        let surroundings = SurroundingsCase {
            steps: step_tables()[0],
            continents: small_map_continents(),
            arguments: [self.square.0, self.square.1, self.nation],
        };
        let mut input = surroundings.oracle_input();
        for settlement in self.settlements {
            input.extend(settlement);
        }
        extend_with_i16s(
            &mut input,
            &[
                self.settlement_count,
                self.settlement,
                self.turn_nation,
                self.anger,
                self.scenery_seed,
                self.bonus_resource,
            ],
        );
        input.extend([
            self.level,
            self.land_sales,
            self.difficulty,
            self.control,
            self.population,
        ]);
        input.extend(self.father_bits);
        input.push(BribeCase::NOT_USED);
        input
    }

    fn game(&self) -> Game {
        const NATION_TEXT_CONTROL_OFFSET: usize = 49;
        const HEADER_DIFFICULTY_OFFSET: usize = 38;
        const HEADER_TURN_NATION_OFFSET: usize = 20;

        let surroundings = SurroundingsCase {
            steps: step_tables()[0],
            continents: small_map_continents(),
            arguments: [self.square.0, self.square.1, self.nation],
        };
        let mut game = surroundings.game();
        for (tribe_number, tribe) in game.tribes.iter_mut().enumerate() {
            for (offset, byte) in tribe.0.iter_mut().enumerate() {
                *byte = pattern_byte(
                    tribe_number * BribeCase::TRIBE_BYTES + offset,
                    BribeCase::TRIBE_PATTERN_SALT,
                );
            }
            tribe.0[BribeCase::TRIBE_LEVEL_OFFSET] =
                (self.level + tribe_number as u8) % BribeCase::LEVEL_COUNT;
            tribe.0[BribeCase::TRIBE_LAND_SALES_OFFSET] = self.land_sales + tribe_number as u8;
            let anger = self.anger + tribe_number as i16 * BribeCase::ANGER_STEP;
            let anger_entry = BribeCase::TRIBE_ANGER_OFFSET + self.turn_nation as usize * 2;
            tribe.0[anger_entry..][..2].copy_from_slice(&anger.to_le_bytes());
        }
        for (record, settlement) in self.settlements.into_iter().enumerate() {
            game.settlements[record].0 = settlement;
        }
        set_header_i16(
            &mut game,
            HEADER_SETTLEMENT_COUNT_OFFSET,
            self.settlement_count,
        );
        set_header_i16(&mut game, HEADER_TURN_NATION_OFFSET, self.turn_nation);
        game.header.0[HEADER_DIFFICULTY_OFFSET] = self.difficulty;
        let nation = self.nation as usize;
        game.nation_texts[nation].0[NATION_TEXT_CONTROL_OFFSET] = self.control;
        game.standings.populations[nation] = self.population;
        game.nations[nation].0[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&self.father_bits);
        game.scenery_seed = self.scenery_seed;
        game.terrain_bonuses = [self.bonus_resource; 32];
        game.current.settlement_requested = NOT_SET;
        game.current.settlement_record = SETTLEMENT_RECORD_BEFORE;
        game.current.tribe_requested = TRIBE_BEFORE;
        game.current.tribe_record = TRIBE_BEFORE as usize;
        game
    }
}

/// Three settlements near one another: an ordinary one, a capital and one of the last
/// tribe with every flag but the capital's.
fn bribe_settlements() -> [[u8; BribeCase::SETTLEMENT_BYTES]; BribeCase::SETTLEMENT_COUNT] {
    const CAPITAL: u8 = 0x04;
    const SETTLEMENT_OWNER_OFFSET: usize = 2;
    const SETTLEMENT_FLAGS_OFFSET: usize = 3;
    const SETTLEMENT_PATTERN_SALT: usize = 337;
    const SQUARES: [(u8, u8); 3] = [(2, 2), (5, 4), (6, 1)];
    const OWNERS: [u8; 3] = [4, 7, 11];
    const FLAGS: [u8; 3] = [0x00, CAPITAL, 0xfb];

    std::array::from_fn(|record| {
        let mut settlement: [u8; BribeCase::SETTLEMENT_BYTES] = std::array::from_fn(|offset| {
            pattern_byte(
                record * BribeCase::SETTLEMENT_BYTES + offset,
                SETTLEMENT_PATTERN_SALT,
            )
        });
        settlement[PLACE_X_OFFSET] = SQUARES[record].0;
        settlement[PLACE_Y_OFFSET] = SQUARES[record].1;
        settlement[SETTLEMENT_OWNER_OFFSET] = OWNERS[record];
        settlement[SETTLEMENT_FLAGS_OFFSET] = FLAGS[record];
        settlement
    })
}

fn shuffled_bribe_case(shuffler: &mut Shuffler) -> BribeCase {
    const SETTLEMENTS_ASKED: [i16; 5] = [0, 1, 2, 3, 80];
    const ANGERS: [i16; 9] = [-3, 0, 24, 25, 49, 50, 74, 75, 100];
    const LAND_SALES: [u8; 5] = [0, 1, 4, 9, 12];
    const POPULATIONS: [u8; 7] = [0, 1, 8, 9, 10, 11, 200];
    const FATHERS: [[u8; 4]; 3] = [[0; 4], [0x04, 0, 0, 0], [0xfb, 0xff, 0xff, 0xff]];
    const BONUS_RESOURCES: [i16; 4] = [0, 1, 6, 12];

    BribeCase {
        square: (
            (shuffler.next() % 10) as i16 - 1,
            (shuffler.next() % 10) as i16 - 1,
        ),
        nation: shuffler.pick(&[0, 1, 2, 3]),
        settlements: bribe_settlements(),
        settlement_count: shuffler.pick(&[3, 3, 2]),
        settlement: shuffler.pick(&SETTLEMENTS_ASKED),
        turn_nation: shuffler.pick(&[0, 1, 2, 3]),
        anger: shuffler.pick(&ANGERS),
        scenery_seed: (shuffler.next() % 48) as i16 - 3,
        bonus_resource: shuffler.pick(&BONUS_RESOURCES),
        level: shuffler.pick(&[0, 1, 2, 3]),
        land_sales: shuffler.pick(&LAND_SALES),
        difficulty: shuffler.pick(&[0, 1, 2, 3, 4]),
        control: shuffler.pick(&[0, 1, 2]),
        population: shuffler.pick(&POPULATIONS),
        father_bits: shuffler.pick(&FATHERS),
    }
}

/// Twenty thousand askings: each power, led by a person or the computer at every level of
/// difficulty, asks each of three settlements, an ordinary one, a capital and one of
/// another tribe, and a settlement past those that exist, about squares near and far, with
/// and without a resource; of tribes of every level that have sold no, some and a lot of
/// land and are content, restless, angry and furious with the nation whose turn it is; as a
/// power with no, few, nearly ten, ten and many colonists, with and without Peter Minuit.
///
/// Left out: a nation that is not one of the four powers, whose population the port refuses
/// to read from outside the table; a negative settlement, which leaves whatever settlement
/// was current; and tribes that have sold so much land that the price passes 16 bits, where
/// the original's wraps and the oracle's does not.
#[test]
fn village_bribe_matches_the_original() {
    const CASE_COUNT: usize = 20_000;

    let mut shuffler = Shuffler(0x1f12_3bb5);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..CASE_COUNT {
        let case = shuffled_bribe_case(&mut shuffler);
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        let (x, y) = case.square;
        let price = village_bribe(&mut game, case.settlement, case.nation, x, y);
        extend_with_i16s(
            &mut ported_results,
            &[
                price,
                game.current.settlement_record as i16,
                game.current.tribe_requested,
            ],
        );
    }
    assert_matches_original("village_bribe", &oracle_input, &ported_results);
}

/// Twenty thousand offers, over the cases of `village_bribe`: by nations with no gold, with
/// the price, with one piece less than the price and half as much again, with exactly that,
/// with plenty and with the most a power holds; two in three led by the computer.
///
/// Left out: what `village_bribe` leaves out.
#[test]
fn buy_this_matches_the_original() {
    const CASE_COUNT: usize = 20_000;
    const NATION_GOLD_OFFSET: usize = 42;
    const TRIBE_LAND_SALES_OFFSET: usize = 5;
    const PLENTY: i32 = 30_000;
    const MOST_GOLD: i32 = 999_999;

    let mut shuffler = Shuffler(0x7a3c_91d5);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..CASE_COUNT {
        let case = BribeCase {
            control: shuffler.pick(&[1, 0, 2]),
            ..shuffled_bribe_case(&mut shuffler)
        };
        let (x, y) = case.square;
        let price = i32::from(village_bribe(
            &mut case.game(),
            case.settlement,
            case.nation,
            x,
            y,
        ));
        let price_and_half_again = price + (price >> 1);
        let gold = shuffler.pick(&[
            0,
            price,
            price_and_half_again - 1,
            price_and_half_again,
            PLENTY,
            MOST_GOLD,
        ]);
        oracle_input.extend(case.oracle_input());
        oracle_input.extend(gold.to_le_bytes());

        let mut game = case.game();
        let nation = case.nation as usize;
        game.nations[nation].0[NATION_GOLD_OFFSET..][..4].copy_from_slice(&gold.to_le_bytes());
        let is_bought = buy_this(&mut game, case.settlement, case.nation, x, y);
        ported_results.push(u8::from(is_bought));
        ported_results.extend(&game.nations[nation].0[NATION_GOLD_OFFSET..][..4]);
        ported_results.extend(
            game.tribes
                .iter()
                .map(|tribe| tribe.0[TRIBE_LAND_SALES_OFFSET]),
        );
        ported_results.extend(&game.map.features[..SMALL_MAP_BYTES]);
    }
    assert_matches_original("buy_this", &oracle_input, &ported_results);
}
