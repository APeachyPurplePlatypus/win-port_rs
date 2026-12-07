//! The part of the map the main window shows.

/// The first and last columns and rows of the map that are on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapView {
    pub first_column: i16,
    pub last_column: i16,
    pub first_row: i16,
    pub last_row: i16,
}

impl MapView {
    pub const BLANK: MapView = MapView {
        first_column: 0,
        last_column: 0,
        first_row: 0,
        last_row: 0,
    };
}

/// The original's `on_screen`: whether a square of the map is in the part the main window
/// shows.
pub fn on_screen(view: &MapView, x: i16, y: i16) -> bool {
    (view.first_column..=view.last_column).contains(&x)
        && (view.first_row..=view.last_row).contains(&y)
}
