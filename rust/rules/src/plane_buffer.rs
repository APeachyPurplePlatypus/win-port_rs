//! Reading, writing and filling one plane of the map while the map is being made.
//!
//! The original is handed the plane's block of memory by its handle and locks it for each
//! call; here the caller hands over the plane itself.

use crate::map::MapSize;
use crate::map_planes::position_of_square;

/// The original stops at this row whatever the map's height is.
const ROWS_A_BUFFER_HOLDS: i16 = 0x48;

/// The original's `buffer_put`: writes a square's byte in a plane, unless the square is in
/// the first row or outside the rows a plane holds. The column is not checked.
///
/// Panics for a square whose byte is not in the plane.
pub fn buffer_put(plane: &mut [u8], map_size: MapSize, x: i16, y: i16, value: u8) {
    if y <= 0 || y >= ROWS_A_BUFFER_HOLDS {
        return;
    }
    let position = usize::from(position_of_square(map_size, x, y));
    assert!(
        position < plane.len(),
        "buffer_put writes byte {position} of a map plane that holds {}",
        plane.len()
    );
    plane[position] = value;
}

/// The original's `buffer_get`: a square's byte in a plane, or zero for a square outside
/// the rows a plane holds. The column is not checked.
///
/// Panics for a square whose byte is not in the plane.
pub fn buffer_get(plane: &[u8], map_size: MapSize, x: i16, y: i16) -> u8 {
    if !(0..ROWS_A_BUFFER_HOLDS).contains(&y) {
        return 0;
    }
    let position = usize::from(position_of_square(map_size, x, y));
    assert!(
        position < plane.len(),
        "buffer_get reads byte {position} of a map plane that holds {}",
        plane.len()
    );
    plane[position]
}

/// The original's `buffer_fill`: sets every byte of a plane to one value. The original
/// counts the bytes in 16 bits, so of a plane longer than that only as many bytes are set
/// as the low 16 bits of its length say.
pub fn buffer_fill(plane: &mut [u8], value: u8) {
    let byte_count = usize::from(plane.len() as u16);
    plane[..byte_count].fill(value);
}

/// The original's `buffer_rect_fill`: sets `columns` bytes of each of `rows` rows of a
/// plane to one value, starting at a square. Nothing is checked against the map's size.
///
/// Panics for a row whose bytes are not all in the plane.
pub fn buffer_rect_fill(
    plane: &mut [u8],
    map_size: MapSize,
    x: i16,
    y: i16,
    columns: u16,
    rows: i16,
    value: u8,
) {
    for row in 0..rows {
        let start = usize::from(position_of_square(map_size, x, y.wrapping_add(row)));
        let end = start + usize::from(columns);
        assert!(
            end <= plane.len(),
            "buffer_rect_fill writes bytes {start} to {end} of a map plane that holds {}",
            plane.len()
        );
        plane[start..end].fill(value);
    }
}
