//! The routines that read, write and fill one plane of the map give the same results as
//! the original ones.
//!
//! The plane is the oracle group's: 4176 bytes, each depending on its position. Every
//! case keeps the square's place inside the plane; the port refuses a place outside it,
//! which tests at the end show, and the original's sums for such a place would not wrap
//! in the oracle's wider `int` as they did in 1995.

use colonization_rules::map::MapSize;
use colonization_rules::plane_buffer::{
    buffer_draw_box, buffer_fill, buffer_get, buffer_put, buffer_rect_fill,
};
use original_check::{assert_matches_original, pattern_byte};

/// Matches `oracle/groups/plane_buffer.c`.
const PLANE_BYTES: usize = 4176;
const PLANE_PATTERN_SALT: usize = 97;
const MAP_HEIGHT: i16 = 72;

fn patterned_plane() -> Vec<u8> {
    (0..PLANE_BYTES)
        .map(|position| pattern_byte(position, PLANE_PATTERN_SALT))
        .collect()
}

fn map_of_width(width: i16) -> MapSize {
    MapSize {
        width,
        height: MAP_HEIGHT,
    }
}

const WIDTHS: [i16; 2] = [58, 40];
/// Before the first row, the first, the second, one in the middle, the last a plane
/// holds, and past it.
const ROWS: [i16; 8] = [i16::MIN, -1, 0, 1, 35, 71, 72, i16::MAX];
/// The first column, one in the middle, the last of the wider map, and one past it, whose
/// byte is the first of the next row.
const COLUMNS: [i16; 4] = [0, 17, 57, 58];

/// Whether a square's byte would lie past the plane: the last column's neighbour in the
/// plane's last row.
fn is_past_the_plane(width: i16, x: i16, y: i16) -> bool {
    (0..MAP_HEIGHT).contains(&y)
        && i32::from(y) * i32::from(width) + i32::from(x) >= PLANE_BYTES as i32
}

/// Left out: a column before the first in a row the routine writes, whose byte is in the
/// row before for all but the first row written; the second test below covers it.
#[test]
fn buffer_put_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for width in WIDTHS {
        for y in ROWS {
            for x in COLUMNS {
                if is_past_the_plane(width, x, y) {
                    continue;
                }
                for value in [0i16, 0x19, 0xff, 0x1a5] {
                    for number in [width, x, y, value] {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    let mut plane = patterned_plane();
                    buffer_put(&mut plane, map_of_width(width), x, y, value as u8);
                    ported_results.extend(plane);
                }
            }
        }
    }
    assert_matches_original("buffer_put", &oracle_input, &ported_results);
}

/// Columns before the first, in rows whose start is far enough into the plane.
#[test]
fn buffer_put_before_a_rows_first_column_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for y in [1, 2, 71] {
        for x in [-1, -40] {
            for number in [WIDTHS[0], x, y, 0x77] {
                oracle_input.extend(number.to_le_bytes());
            }
            let mut plane = patterned_plane();
            buffer_put(&mut plane, map_of_width(WIDTHS[0]), x, y, 0x77);
            ported_results.extend(plane);
        }
    }
    assert_matches_original("buffer_put", &oracle_input, &ported_results);
}

#[test]
fn buffer_get_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for width in WIDTHS {
        for y in ROWS {
            for x in COLUMNS.into_iter().chain([-1]) {
                if (x < 0 && y == 0) || is_past_the_plane(width, x, y) {
                    continue;
                }
                for number in [width, x, y] {
                    oracle_input.extend(number.to_le_bytes());
                }
                let plane = patterned_plane();
                ported_results.push(buffer_get(&plane, map_of_width(width), x, y));
            }
        }
    }
    assert_matches_original("buffer_get", &oracle_input, &ported_results);
}

/// A block the system says is empty, shorter than the plane, and as long.
///
/// Left out: a block longer than 16 bits count, of which the original fills only what the
/// low 16 bits of its length say; the oracle's wider `int` would fill it all.
#[test]
fn buffer_fill_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for block_bytes in [0, 1, 100, PLANE_BYTES] {
        for value in [0i16, 0x19, 0x1ff] {
            oracle_input.extend((block_bytes as i16).to_le_bytes());
            oracle_input.extend(value.to_le_bytes());
            let mut plane = patterned_plane();
            buffer_fill(&mut plane[..block_bytes], value as u8);
            ported_results.extend(plane);
        }
    }
    assert_matches_original("buffer_fill", &oracle_input, &ported_results);
}

/// No rows, fewer than none, one and several; no bytes of a row, one, a map's width and
/// more than that, which runs on into the next row; starting in the first row, in the
/// middle and so that the last row filled is the plane's last.
#[test]
fn buffer_rect_fill_matches_the_original() {
    const STARTS: [(i16, i16); 4] = [(0, 0), (5, 1), (57, 30), (0, 66)];
    const ROW_COUNTS: [i16; 4] = [-1, 0, 1, 6];
    const BYTE_COUNTS: [u16; 4] = [0, 1, 58, 100];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for width in WIDTHS {
        for (x, y) in STARTS {
            for rows in ROW_COUNTS {
                for columns in BYTE_COUNTS {
                    let last_row = i32::from(y) + i32::from(rows) - 1;
                    let end = last_row * i32::from(width) + i32::from(x) + i32::from(columns);
                    if end > PLANE_BYTES as i32 {
                        continue;
                    }
                    for number in [width, x, y, columns as i16, rows, 0x1c3] {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    let mut plane = patterned_plane();
                    buffer_rect_fill(&mut plane, map_of_width(width), x, y, columns, rows, 0xc3);
                    ported_results.extend(plane);
                }
            }
        }
    }
    assert_matches_original("buffer_rect_fill", &oracle_input, &ported_results);
}

/// Whether every byte a box is drawn on lies in the plane.
fn box_stays_in_the_plane(width: i16, x: i16, y: i16, columns: i16, rows: i16) -> bool {
    let start_of = |column: i16, row: i32| row * i32::from(width) + i32::from(column);
    let lies_in_the_plane =
        |start: i32, byte_count: i32| start >= 0 && start + byte_count <= PLANE_BYTES as i32;
    let rows_drawn = [i32::from(y), i32::from(y) + i32::from(rows)];
    let rows_stay = columns == 0
        || rows_drawn
            .iter()
            .all(|&row| lies_in_the_plane(start_of(x, row), columns.into()));
    let side_rows = (1..i32::from(rows) - 1).map(|side| i32::from(y) + side);
    let sides_stay = side_rows
        .flat_map(|row| [start_of(x, row), start_of(x + columns, row)])
        .all(|start| lies_in_the_plane(start, 1));
    rows_stay && sides_stay
}

/// Boxes of fewer rows than none, none, one, two, three and many; of no bytes across, one,
/// many and a map's width; starting in the first row and column, in the middle, and as
/// build_map draws its frames, so that the bottom row is the plane's last.
///
/// Left out: a box with a byte before or past the plane, which the port refuses.
#[test]
fn buffer_draw_box_matches_the_original() {
    const STARTS: [(i16, i16); 4] = [(0, 0), (2, 0), (5, 1), (30, 20)];
    const ROW_COUNTS: [i16; 7] = [-1, 0, 1, 2, 3, 9, 71];
    const BYTE_COUNTS: [i16; 5] = [0, 1, 7, 39, 57];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for width in WIDTHS {
        for (x, y) in STARTS {
            for rows in ROW_COUNTS {
                for columns in BYTE_COUNTS {
                    if !box_stays_in_the_plane(width, x, y, columns, rows) {
                        continue;
                    }
                    for number in [width, x, y, columns, rows, 0x1c3] {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    let mut plane = patterned_plane();
                    buffer_draw_box(&mut plane, map_of_width(width), x, y, columns, rows, 0xc3);
                    ported_results.extend(plane);
                }
            }
        }
    }
    assert_matches_original("buffer_draw_box", &oracle_input, &ported_results);
}

#[test]
#[should_panic(
    expected = "buffer_draw_box writes bytes 4176 to 4234 of a map plane that holds 4176"
)]
fn a_box_past_the_plane_is_refused() {
    let mut plane = patterned_plane();
    buffer_draw_box(&mut plane, map_of_width(58), 0, 70, 58, 2, 1);
}

#[test]
#[should_panic(expected = "buffer_put writes byte 4176 of a map plane that holds 4176")]
fn a_write_past_the_plane_is_refused() {
    let mut plane = patterned_plane();
    buffer_put(&mut plane, map_of_width(58), 58, 71, 1);
}

#[test]
#[should_panic(expected = "buffer_get reads byte 65535 of a map plane that holds 4176")]
fn a_read_before_the_plane_is_refused() {
    let plane = patterned_plane();
    buffer_get(&plane, map_of_width(58), -1, 0);
}

#[test]
#[should_panic(
    expected = "buffer_rect_fill writes bytes 4170 to 4177 of a map plane that holds 4176"
)]
fn a_fill_that_runs_past_the_plane_is_refused() {
    let mut plane = patterned_plane();
    buffer_rect_fill(&mut plane, map_of_width(58), 52, 71, 7, 1, 0);
}

#[test]
fn only_the_bytes_sixteen_bits_count_are_filled() {
    let mut block = vec![1u8; 0x1_0003];
    buffer_fill(&mut block, 9);
    assert_eq!(block[..3], [9, 9, 9]);
    assert!(block[3..].iter().all(|&byte| byte == 1));
}
