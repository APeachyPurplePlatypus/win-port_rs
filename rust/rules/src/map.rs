//! The size of the map and which squares are inside it.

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
