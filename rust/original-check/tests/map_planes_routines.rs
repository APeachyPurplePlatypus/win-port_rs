//! The routines that address and read the map's planes, and the distance between two
//! squares, give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::map_planes::{
    continent_loc, feature_get, feature_loc, map_dist, map_get, map_loc, site_get, site_loc,
    MapPlanes,
};
use original_check::{assert_matches_original, pattern_byte};

/// Match `oracle/groups/map_planes.c`.
const PLANE_BYTES: usize = 12000;
const TERRAIN_PATTERN_SALT: usize = 11;
const FEATURE_PATTERN_SALT: usize = 67;
const CONTINENT_PATTERN_SALT: usize = 131;
const SITE_PATTERN_SALT: usize = 193;

/// The standard map, the size `map_startup` sets first, a map that fills the planes, small
/// and empty maps, and a negative width, which the routines that do not check the square
/// still multiply by.
const MAPS: [MapSize; 8] = [
    map_of(58, 72),
    map_of(120, 75),
    map_of(100, 120),
    map_of(1, 1),
    map_of(3, 2),
    map_of(2, 5),
    map_of(0, 0),
    map_of(-3, 4),
];
/// How far past each edge of a map the rows and columns of the cases go.
const MARGIN: i16 = 3;
/// Columns far enough off the widest map to reach the rows before and after a square's own.
const FAR_COLUMNS: std::ops::RangeInclusive<i16> = -130..=130;
const EXTREME_COORDINATES: [i16; 8] = [
    i16::MIN,
    i16::MIN + 1,
    -257,
    -256,
    255,
    256,
    i16::MAX - 1,
    i16::MAX,
];

const fn map_of(width: i16, height: i16) -> MapSize {
    MapSize { width, height }
}

fn patterned_plane(salt: usize) -> Vec<u8> {
    (0..PLANE_BYTES)
        .map(|position| pattern_byte(position, salt))
        .collect()
}

/// Planes as large as the oracle's, each holding its own pattern, so that a byte read from
/// the wrong plane or the wrong position shows.
fn patterned_planes() -> MapPlanes {
    MapPlanes {
        terrain: patterned_plane(TERRAIN_PATTERN_SALT),
        features: patterned_plane(FEATURE_PATTERN_SALT),
        continents: patterned_plane(CONTINENT_PATTERN_SALT),
        sites: patterned_plane(SITE_PATTERN_SALT),
    }
}

fn with_extremes(coordinates: impl Iterator<Item = i16>) -> Vec<i16> {
    coordinates.chain(EXTREME_COORDINATES).collect()
}

fn rows_around(map_size: MapSize) -> Vec<i16> {
    with_extremes(-MARGIN..=map_size.height.max(0) + MARGIN)
}

fn columns_around(map_size: MapSize) -> Vec<i16> {
    with_extremes(-MARGIN..=map_size.width.max(0) + MARGIN)
}

fn extend_with_case(oracle_input: &mut Vec<u8>, map_size: MapSize, x: i16, y: i16) {
    for value in [map_size.width, map_size.height, x, y] {
        oracle_input.extend(value.to_le_bytes());
    }
}

/// Whether the 32-bit oracle and the 16-bit original find the same byte for a square, and
/// find it inside the plane. That holds when the row's start fits 16 bits and the whole sum,
/// not cut to 16 bits, is a position of the plane.
fn is_square_comparable(map_size: MapSize, x: i16, y: i16) -> bool {
    let row_start = i32::from(y) * i32::from(map_size.width);
    let does_row_start_fit_16_bits = i16::try_from(row_start).is_ok();
    let position = i32::from(x) + row_start;
    does_row_start_fit_16_bits && (0..PLANE_BYTES as i32).contains(&position)
}

type LocRoutine = fn(&MapPlanes, MapSize, i16, i16) -> usize;
type GetRoutine = fn(&MapPlanes, MapSize, i16, i16) -> u8;

/// Every row around each map with every column far to both sides of it, and the extremes.
/// Left out: squares whose byte is outside the plane, which the port refuses (see the tests
/// at the end of this file), and squares whose row starts past what 16 bits hold, where the
/// 1995 program wraps and the oracle does not (`a_row_start_past_16_bits_wraps`).
fn assert_loc_matches(routine: &str, ported_loc: LocRoutine, plane_of: fn(&MapPlanes) -> &[u8]) {
    let planes = patterned_planes();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in MAPS {
        for y in rows_around(map_size) {
            for x in with_extremes(FAR_COLUMNS) {
                if !is_square_comparable(map_size, x, y) {
                    continue;
                }
                extend_with_case(&mut oracle_input, map_size, x, y);
                let position = ported_loc(&planes, map_size, x, y);
                ported_results.extend((position as i16).to_le_bytes());
                ported_results.push(plane_of(&planes)[position]);
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn map_loc_matches_the_original() {
    assert_loc_matches("map_loc", map_loc, |planes| &planes.terrain);
}

#[test]
fn feature_loc_matches_the_original() {
    assert_loc_matches("feature_loc", feature_loc, |planes| &planes.features);
}

#[test]
fn continent_loc_matches_the_original() {
    assert_loc_matches("continent_loc", continent_loc, |planes| &planes.continents);
}

#[test]
fn site_loc_matches_the_original() {
    assert_loc_matches("site_loc", site_loc, |planes| &planes.sites);
}

/// Every square of each map and of a margin around it, and the extremes. Nothing is left
/// out: a square off the map is answered without arithmetic, and a square on these maps is
/// inside the plane at either width.
fn assert_checked_get_matches(routine: &str, ported_get: GetRoutine) {
    let planes = patterned_planes();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in MAPS {
        for y in rows_around(map_size) {
            for x in columns_around(map_size) {
                extend_with_case(&mut oracle_input, map_size, x, y);
                ported_results.push(ported_get(&planes, map_size, x, y));
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn map_get_matches_the_original() {
    assert_checked_get_matches("map_get", map_get);
}

#[test]
fn site_get_matches_the_original() {
    assert_checked_get_matches("site_get", site_get);
}

/// Rows on both sides of the 72 the routine reads, on maps shorter and taller than that,
/// with columns far off the map. Left out: squares in those 72 rows whose byte is outside
/// the plane, which the port refuses. No row start passes 16 bits on these maps.
#[test]
fn feature_get_matches_the_original() {
    const ROWS: std::ops::RangeInclusive<i16> = -MARGIN..=76;

    let planes = patterned_planes();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in MAPS {
        for y in with_extremes(ROWS) {
            for x in with_extremes(FAR_COLUMNS) {
                let is_row_read = (0..72).contains(&y);
                if is_row_read && !is_square_comparable(map_size, x, y) {
                    continue;
                }
                extend_with_case(&mut oracle_input, map_size, x, y);
                ported_results.push(feature_get(&planes, map_size, x, y));
            }
        }
    }
    assert_matches_original("feature_get", &oracle_input, &ported_results);
}

/// Every pair of offsets a map up to 120 by 75 can have between two squares, and extreme
/// coordinates. Left out: pairs of coordinates whose difference is -32768 or does not fit
/// 16 bits; the 1995 program wraps those and the 32-bit oracle does not.
#[test]
fn map_dist_matches_the_original() {
    const COLUMN_OFFSETS: std::ops::RangeInclusive<i16> = -120..=120;
    const ROW_OFFSETS: std::ops::RangeInclusive<i16> = -75..=75;
    const ORIGINS: [(i16, i16); 2] = [(0, 0), (57, 71)];
    const WIDE_COORDINATES: [i16; 13] = [
        i16::MIN,
        i16::MIN + 1,
        -16384,
        -300,
        -1,
        0,
        1,
        2,
        57,
        300,
        16383,
        i16::MAX - 1,
        i16::MAX,
    ];

    let mut cases = Vec::new();
    for (x2, y2) in ORIGINS {
        for column_offset in COLUMN_OFFSETS {
            for row_offset in ROW_OFFSETS {
                cases.push([x2 + column_offset, y2 + row_offset, x2, y2]);
            }
        }
    }
    for x1 in WIDE_COORDINATES {
        for y1 in WIDE_COORDINATES {
            for x2 in WIDE_COORDINATES {
                for y2 in WIDE_COORDINATES {
                    if is_offset_comparable(x1, x2) && is_offset_comparable(y1, y2) {
                        cases.push([x1, y1, x2, y2]);
                    }
                }
            }
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for [x1, y1, x2, y2] in cases {
        for value in [x1, y1, x2, y2] {
            oracle_input.extend(value.to_le_bytes());
        }
        ported_results.extend(map_dist(x1, y1, x2, y2).to_le_bytes());
    }
    assert_matches_original("map_dist", &oracle_input, &ported_results);
}

fn is_offset_comparable(from: i16, to: i16) -> bool {
    let offset = i32::from(from) - i32::from(to);
    offset.abs() <= i32::from(i16::MAX)
}

/// What the oracle cannot show: the 1995 program's 16-bit sums.
#[test]
fn a_row_start_past_16_bits_wraps() {
    const ROW_600_OF_120_COLUMNS_CUT_TO_16_BITS: usize = 600 * 120 - 0x1_0000;

    let planes = patterned_planes();
    let position = map_loc(&planes, map_of(120, 75), 5, 600);
    assert_eq!(position, ROW_600_OF_120_COLUMNS_CUT_TO_16_BITS + 5);
}

/// Worked by hand from the original at 16 bits. 32767 - (-2) wraps to -32767, a span of
/// 32767. 0 - (-32768) wraps to -32768, which has no positive counterpart and so counts as
/// the shorter offset: half of it, -16384, plus the row span of 3.
#[test]
fn an_offset_past_16_bits_wraps() {
    assert_eq!(map_dist(i16::MAX, 0, -2, 0), i16::MAX);
    assert_eq!(map_dist(0, 0, i16::MIN, 3), -16384 + 3);
}

#[test]
fn planes_are_made_with_a_byte_for_each_square() {
    let planes = MapPlanes::for_map(map_of(58, 72));
    for plane in [
        &planes.terrain,
        &planes.features,
        &planes.continents,
        &planes.sites,
    ] {
        assert_eq!(plane.len(), 58 * 72);
    }
    assert_eq!(Game::blank().map_planes, MapPlanes::empty());
}

#[test]
#[should_panic(expected = "map planes cannot be made")]
fn planes_for_more_squares_than_16_bits_count_are_refused() {
    MapPlanes::for_map(map_of(200, 200));
}

fn standard_planes() -> (MapPlanes, MapSize) {
    let map_size = map_of(58, 72);
    (MapPlanes::for_map(map_size), map_size)
}

#[test]
#[should_panic(expected = "map_loc addresses byte 4176 of a plane that holds 4176")]
fn map_loc_refuses_a_square_after_the_plane() {
    let (planes, map_size) = standard_planes();
    map_loc(&planes, map_size, 0, 72);
}

#[test]
#[should_panic(expected = "feature_loc addresses byte 65535")]
fn feature_loc_refuses_a_square_before_the_plane() {
    let (planes, map_size) = standard_planes();
    feature_loc(&planes, map_size, -1, 0);
}

#[test]
#[should_panic(expected = "continent_loc addresses byte 65478")]
fn continent_loc_refuses_a_square_before_the_plane() {
    let (planes, map_size) = standard_planes();
    continent_loc(&planes, map_size, 0, -1);
}

#[test]
#[should_panic(expected = "site_loc addresses byte 4176")]
fn site_loc_refuses_a_square_after_the_plane() {
    let (planes, map_size) = standard_planes();
    site_loc(&planes, map_size, 58, 71);
}

#[test]
#[should_panic(expected = "feature_get addresses byte 65535")]
fn feature_get_refuses_a_column_before_the_first_square() {
    let (planes, map_size) = standard_planes();
    feature_get(&planes, map_size, -1, 0);
}

#[test]
#[should_panic(expected = "feature_get addresses byte 4176")]
fn feature_get_refuses_a_column_after_the_last_square() {
    let (planes, map_size) = standard_planes();
    feature_get(&planes, map_size, 58, 71);
}

#[test]
#[should_panic(expected = "map_get addresses byte 4176")]
fn map_get_refuses_a_map_larger_than_its_planes() {
    let (planes, _) = standard_planes();
    map_get(&planes, map_of(58, 73), 0, 72);
}

#[test]
#[should_panic(expected = "site_get addresses byte 4176")]
fn site_get_refuses_a_map_larger_than_its_planes() {
    let (planes, _) = standard_planes();
    site_get(&planes, map_of(58, 73), 0, 72);
}
