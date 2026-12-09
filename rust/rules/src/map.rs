//! The size of the map, which squares are inside it, and how far apart two squares are.

use crate::arithmetic::xy_dist;

pub const COARSE_GRID_COLUMNS: usize = 15;
pub const COARSE_GRID_ROWS: usize = 18;

/// One byte for each block of squares of the map, column by column: fifteen columns of
/// eighteen blocks.
pub type CoarseGrid = [[u8; COARSE_GRID_ROWS]; COARSE_GRID_COLUMNS];

/// The map's size in squares, border squares included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapSize {
    pub width: i16,
    pub height: i16,
}

/// The original's `on_map`: whether a square is inside the map's border squares.
pub fn on_map(map_size: MapSize, x: i16, y: i16) -> bool {
    let last_inner_column = map_size.width.wrapping_sub(1);
    let last_inner_row = map_size.height.wrapping_sub(1);
    x >= 1 && y >= 1 && x <= last_inner_column && y <= last_inner_row
}

/// The original's `map_index_in_range`: whether a square is anywhere on the map, border
/// squares included.
pub fn map_index_in_range(map_size: MapSize, x: i16, y: i16) -> bool {
    let last_column = map_size.width.wrapping_sub(1);
    let last_row = map_size.height.wrapping_sub(1);
    x >= 0 && y >= 0 && x <= last_column && y <= last_row
}

/// The original's `map_dist`: how far apart two squares are, a diagonal step counting as one
/// and a half.
///
/// The original makes each offset positive before it hands them to `xy_dist`, which does the
/// same again and is unchanged by it, so the offsets are handed over as they are.
pub fn map_dist(first_x: i16, first_y: i16, second_x: i16, second_y: i16) -> i16 {
    let column_offset = first_x.wrapping_sub(second_x);
    let row_offset = first_y.wrapping_sub(second_y);
    xy_dist(column_offset, row_offset)
}

/// The original's `map_check`: always zero. The 1995 program's body does nothing else.
pub fn map_check() -> i16 {
    0
}
