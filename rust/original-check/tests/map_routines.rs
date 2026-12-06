//! The ported map routines give the same results as the original ones.

use colonization_rules::map::{map_index_in_range, on_map, MapSize};
use original_check::assert_matches_original;

/// The standard map, degenerate maps, and the largest a 16-bit size can be. The most negative
/// size is left out: subtracting one from it overflows 16 bits, which the 32-bit oracle
/// cannot show.
const MAP_DIMENSIONS: [i16; 8] = [58, 72, 1, 2, 3, 0, -1, i16::MAX];
/// Coordinates around every edge of those maps, and the extremes.
const COORDINATES: [i16; 16] = [
    i16::MIN,
    -2,
    -1,
    0,
    1,
    2,
    3,
    56,
    57,
    58,
    70,
    71,
    72,
    254,
    i16::MAX - 1,
    i16::MAX,
];

fn assert_square_test_matches(routine: &str, ported_routine: fn(MapSize, i16, i16) -> bool) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for width in MAP_DIMENSIONS {
        for height in MAP_DIMENSIONS {
            for x in COORDINATES {
                for y in COORDINATES {
                    for value in [width, height, x, y] {
                        oracle_input.extend(value.to_le_bytes());
                    }
                    ported_results.push(u8::from(ported_routine(MapSize { width, height }, x, y)));
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn on_map_matches_the_original() {
    assert_square_test_matches("on_map", on_map);
}

#[test]
fn map_index_in_range_matches_the_original() {
    assert_square_test_matches("map_index_in_range", map_index_in_range);
}
