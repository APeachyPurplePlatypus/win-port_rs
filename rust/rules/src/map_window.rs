//! What the map window does when the map is centred elsewhere, zoomed, or shown in a
//! window of another size.

use crate::child_window::{map_win_tile_size, MapWindow};
use crate::drawing::Port;
use crate::game::Game;
use crate::game_window::game_win_redraw;
use crate::host::{Drawing, Handlers, WindowSystem};
use crate::screen_area::{rect_height_1038_dfdc, rect_width_1038_dfbd, Rect};
use crate::window_object::{ChildWindow, GameWindow};
use crate::window_ref::{Screen, WindowRef};

const MOST_ZOOMED_IN: i16 = 4;
const MOST_ZOOMED_OUT: i16 = -4;
/// The map's outermost squares are never shown.
const FIRST_SQUARE_SHOWN_AT_MOST: i16 = 1;

/// The parts of the map window that drawing it afresh needs. `window_object` is where the
/// original keeps the window object.
pub struct MapWindowParts<'a> {
    pub window_object: WindowRef,
    pub window: &'a GameWindow,
    pub port: &'a Port,
    pub screen: &'a Screen,
}

fn redraw(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    parts: &MapWindowParts,
) {
    game_win_redraw(
        game,
        host,
        parts.window_object,
        parts.window,
        parts.port,
        parts.screen,
    );
}

/// The original's `MapWin_Recenter`: centres the map on a square and draws the map window
/// afresh.
pub fn map_win_recenter(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    parts: &MapWindowParts,
    x: i16,
    y: i16,
) {
    game.view.center_column = x;
    game.view.center_row = y;
    redraw(game, host, parts);
}

/// The original's `MapWin_ZoomIn`: zooms the map in one step and draws the map window
/// afresh, unless the map is zoomed in all the way. Gives how far the map is zoomed.
pub fn map_win_zoom_in(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    parts: &MapWindowParts,
    map_window: &mut MapWindow,
) -> i16 {
    if map_window.zoom < MOST_ZOOMED_IN {
        map_window.zoom += 1;
        redraw(game, host, parts);
    }
    map_window.zoom
}

/// The original's `MapWin_ZoomOut`: zooms the map out one step and draws the map window
/// afresh, unless the map is zoomed out all the way. Gives how far the map is zoomed.
pub fn map_win_zoom_out(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    parts: &MapWindowParts,
    map_window: &mut MapWindow,
) -> i16 {
    if map_window.zoom > MOST_ZOOMED_OUT {
        map_window.zoom -= 1;
        redraw(game, host, parts);
    }
    map_window.zoom
}

/// The original's `MapWin_ConformToViewWindow`: brings the right and bottom edges of an
/// area in to the width and height of the map window's frame.
///
/// The original compares the area's left edge plus its width, which is its right edge,
/// and likewise for the bottom.
pub fn map_win_conform_to_view_window(window: &ChildWindow, area: &mut Rect) {
    area.right = area.right.min(rect_width_1038_dfbd(&window.rect));
    area.bottom = area.bottom.min(rect_height_1038_dfdc(&window.rect));
}

/// How many squares of a size it takes to cover a run of pixels; a square partly covered
/// counts.
fn squares_covering(pixels: i16, square_size: i16) -> i16 {
    pixels
        .wrapping_div(square_size)
        .wrapping_add(i16::from(pixels.wrapping_rem(square_size) != 0))
}

/// The first square shown when `shown` squares are centred on `center`, kept off the
/// map's first square and brought back where the squares shown would reach the map's last.
fn first_square_shown(center: i16, shown: i16, map_squares: i16) -> i16 {
    let centred = center.wrapping_sub(shown >> 1);
    let first = centred.max(FIRST_SQUARE_SHOWN_AT_MOST);
    if first.wrapping_add(shown) > map_squares.wrapping_sub(1) {
        map_squares.wrapping_sub(shown)
    } else {
        first
    }
}

/// The original's `MapWin_ComputeViewParameters`: works out, for the map window's frame
/// and zoom, how large a square is drawn, how many squares are shown, and which they are
/// around the square the map is centred on.
///
/// Panics at the zoom whose square size is nought, where the original divides by nought.
pub fn map_win_compute_view_parameters(
    game: &mut Game,
    map_window: &MapWindow,
    window: &ChildWindow,
) {
    let square_size = map_win_tile_size(map_window);
    assert!(
        square_size != 0,
        "MapWin_ComputeViewParameters divides by a square size of 0 at zoom {}",
        map_window.zoom
    );
    let map_size = game.map_size;
    let view = &mut game.view;
    view.columns = squares_covering(rect_width_1038_dfbd(&window.rect), square_size);
    view.rows = squares_covering(rect_height_1038_dfdc(&window.rect), square_size);
    view.square_width = square_size;
    view.square_height = square_size;
    view.first_column = first_square_shown(view.center_column, view.columns, map_size.width);
    view.first_row = first_square_shown(view.center_row, view.rows, map_size.height);
    view.last_column = view.first_column.wrapping_add(view.columns);
    view.last_row = view.first_row.wrapping_add(view.rows);
}
