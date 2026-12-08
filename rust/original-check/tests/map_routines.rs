//! The ported map routines give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::map::{map_dist, map_index_in_range, on_map, MapSize};
use colonization_rules::map_view::{set_cursor_pos, MapCursor};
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

/// Squares of the standard map and its edges, squares off it on both sides, and the two
/// furthest apart whose offset still fits 16 bits.
const DISTANCE_COORDINATES: [i16; 12] = [-16384, -3, -1, 0, 1, 2, 5, 57, 58, 71, 255, 16383];

/// Whether the 32-bit oracle and the 16-bit game agree on the distance for these offsets:
/// the longer offset plus half the shorter must fit 16 bits.
fn distance_fits_sixteen_bits(column_offset: i16, row_offset: i16) -> bool {
    let column_span = i32::from(column_offset).abs();
    let row_span = i32::from(row_offset).abs();
    let distance = column_span.max(row_span) + column_span.min(row_span) / 2;
    distance <= i32::from(i16::MAX)
}

/// Every pair of squares made of those coordinates, in both orders, so each offset is tried
/// positive, negative and zero.
///
/// Left out: pairs whose distance does not fit 16 bits. The coordinates are chosen so that
/// no offset itself overflows.
#[test]
fn map_dist_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first_x in DISTANCE_COORDINATES {
        for first_y in DISTANCE_COORDINATES {
            for second_x in DISTANCE_COORDINATES {
                for second_y in DISTANCE_COORDINATES {
                    if !distance_fits_sixteen_bits(first_x - second_x, first_y - second_y) {
                        continue;
                    }
                    for value in [first_x, first_y, second_x, second_y] {
                        oracle_input.extend(value.to_le_bytes());
                    }
                    let distance = map_dist(first_x, first_y, second_x, second_y);
                    ported_results.extend(distance.to_le_bytes());
                }
            }
        }
    }
    assert_matches_original("map_dist", &oracle_input, &ported_results);
}

/// Every square the tests of `on_map` use, on maps of each of their sizes, with the cursor
/// somewhere else before.
#[test]
fn set_cursor_pos_matches_the_original() {
    const CURSOR_BEFORE: MapCursor = MapCursor {
        column: -77,
        row: 1234,
    };

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for width in MAP_DIMENSIONS {
        for height in MAP_DIMENSIONS {
            for x in COORDINATES {
                for y in COORDINATES {
                    let numbers = [width, height, CURSOR_BEFORE.column, CURSOR_BEFORE.row, x, y];
                    for number in numbers {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    let mut game = Game::blank();
                    game.map_size = MapSize { width, height };
                    game.cursor = CURSOR_BEFORE;
                    set_cursor_pos(&mut game, x, y);
                    ported_results.extend(game.cursor.column.to_le_bytes());
                    ported_results.extend(game.cursor.row.to_le_bytes());
                }
            }
        }
    }
    assert_matches_original("set_cursor_pos", &oracle_input, &ported_results);
}
