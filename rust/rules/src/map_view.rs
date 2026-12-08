//! The part of the map the main window shows, and the cursor on it.

use crate::arithmetic::{max_int_1040_445d, min_int_1040_4483};
use crate::game::Game;
use crate::map::on_map;

/// The first and last columns and rows of the map that are on the screen, how many that
/// is, how large a square is drawn, and the square the view is centred on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapView {
    pub first_column: i16,
    pub last_column: i16,
    pub first_row: i16,
    pub last_row: i16,
    pub columns: i16,
    pub rows: i16,
    pub square_width: i16,
    pub square_height: i16,
    pub center_column: i16,
    pub center_row: i16,
}

impl MapView {
    pub const BLANK: MapView = MapView {
        first_column: 0,
        last_column: 0,
        first_row: 0,
        last_row: 0,
        columns: 0,
        rows: 0,
        square_width: 0,
        square_height: 0,
        center_column: 0,
        center_row: 0,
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

/// Brings a run of squares, given by its first square and its length, inside the squares
/// shown. A run wholly outside comes back with a length of nought.
fn conform_run(first: &mut i16, length: &mut i16, first_shown: i16, last_shown: i16) {
    let last = first.wrapping_add(*length).wrapping_sub(1);
    *first = max_int_1040_445d(*first, first_shown);
    let last = min_int_1040_4483(last, last_shown);
    *length = max_int_1040_445d(0, last.wrapping_sub(*first).wrapping_add(1));
}

/// The original's `ConformToViewSize`: brings a part of the map, given by its first square
/// and its size, inside the part the main window shows. A part wholly outside comes back
/// with a size of nought that way.
pub fn conform_to_view_size(
    view: &MapView,
    first_column: &mut i16,
    first_row: &mut i16,
    columns: &mut i16,
    rows: &mut i16,
) {
    conform_run(first_column, columns, view.first_column, view.last_column);
    conform_run(first_row, rows, view.first_row, view.last_row);
}
