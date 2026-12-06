//! The ported map routines give the same results as the original ones.

use colonization_rules::map::{on_map, MapSize};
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

#[test]
fn on_map_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for width in MAP_DIMENSIONS {
        for height in MAP_DIMENSIONS {
            for x in COORDINATES {
                for y in COORDINATES {
                    for value in [width, height, x, y] {
                        oracle_input.extend(value.to_le_bytes());
                    }
                    ported_results.push(u8::from(on_map(MapSize { width, height }, x, y)));
                }
            }
        }
    }
    assert_matches_original("on_map", &oracle_input, &ported_results);
}
