//! The part of the map the main window shows, and the cursor on it.

use crate::arithmetic::{max_int_1040_445d, min_int_1040_4483};
use crate::game::Game;
use crate::map::on_map;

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

/// The original's `ConformToView`: brings the edges of a part of the map inside the part
/// the main window shows. An edge already inside stays where it is.
pub fn conform_to_view(
    view: &MapView,
    first_column: &mut i16,
    first_row: &mut i16,
    last_column: &mut i16,
    last_row: &mut i16,
) {
    *first_column = max_int_1040_445d(*first_column, view.first_column);
    *first_row = max_int_1040_445d(*first_row, view.first_row);
    *last_column = min_int_1040_4483(*last_column, view.last_column);
    *last_row = min_int_1040_4483(*last_row, view.last_row);
}

/// The square of the map the cursor is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapCursor {
    pub column: i16,
    pub row: i16,
}

/// The original's `set_cursor_pos`: puts the cursor on a square, if the square is inside
/// the map's border squares.
pub fn set_cursor_pos(game: &mut Game, x: i16, y: i16) {
    if on_map(game.map_size, x, y) {
        game.cursor = MapCursor { column: x, row: y };
    }
}
