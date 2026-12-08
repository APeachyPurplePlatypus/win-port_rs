//! What the map window does when the map is centred elsewhere, zoomed, or shown in a
//! window of another size.

use crate::child_window::{map_win_tile_size, map_win_win_pos2_map_pos, MapWindow};
use crate::drawing::Port;
use crate::game::Game;
use crate::game_window::game_win_redraw;
use crate::host::{Drawing, Handlers, WindowSystem};
use crate::map::MapSize;
use crate::screen_area::{
    rect_height_1038_dfdc, rect_is_empty, rect_width_1038_dfbd, Rect, ScreenBox,
};
use crate::window_object::{ChildWindow, GameWindow};
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::{copy_all_to_screen_1038_e428, copy_rect_to_screen_1038_e38f};

const MOST_ZOOMED_IN: i16 = 4;
const MOST_ZOOMED_OUT: i16 = -4;
/// The map's outermost squares are never shown.
const FIRST_SQUARE_SHOWN_AT_MOST: i16 = 1;

/// Where the original keeps the map window's window object, as `import/addresses.json`
/// records it: the number of its segment above its place in that segment.
pub const MAP_WINDOW_OBJECT: WindowRef = WindowRef((20 << 16) | 1662);

/// The map window, of which the game has one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapWindowObject {
    pub game_window: GameWindow,
    pub child: ChildWindow,
    pub map: MapWindow,
    pub port: Port,
    pub screen: Screen,
}

impl MapWindowObject {
    fn parts(&self) -> MapWindowParts<'_> {
        MapWindowParts {
            window_object: MAP_WINDOW_OBJECT,
            window: &self.game_window,
            port: &self.port,
            screen: &self.screen,
        }
    }
}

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

/// The original's `MapWin_SetZoom`: zooms the map as far as asked and draws the map window
/// afresh, unless the map cannot be zoomed that far.
pub fn map_win_set_zoom(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    parts: &MapWindowParts,
    map_window: &mut MapWindow,
    zoom: i16,
) {
    if !(MOST_ZOOMED_OUT..=MOST_ZOOMED_IN).contains(&zoom) {
        return;
    }
    map_window.zoom = zoom;
    redraw(game, host, parts);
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

/// The original's `ComputeViewParameters`: works out what the game's map window shows.
pub fn compute_view_parameters(game: &mut Game) {
    let map_window = game.map_window;
    map_win_compute_view_parameters(game, &map_window.map, &map_window.child);
}

/// The original's `recenter_map_on_cursor`: centres the map on the square the cursor is
/// on and draws the game's map window afresh.
pub fn recenter_map_on_cursor(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
) {
    let cursor = game.cursor;
    recenter_the_games_map_window(game, host, cursor.column, cursor.row);
}

/// Centres the map on a square and draws the game's map window afresh.
pub(crate) fn recenter_the_games_map_window(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    column: i16,
    row: i16,
) {
    let map_window = game.map_window;
    map_win_recenter(game, host, &map_window.parts(), column, row);
}

/// The original's `MapWin_Reposition`: centres the map on the square under a point of the
/// map window and draws the map window afresh.
pub fn map_win_reposition(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    parts: &MapWindowParts,
    map_window: &MapWindow,
    x: i16,
    y: i16,
) {
    let pointed = map_win_win_pos2_map_pos(map_window, &game.view, x, y);
    map_win_recenter(game, host, parts, pointed.column, pointed.row);
}

/// The original's `MapWin_ShowMap_all`: copies all of the map window's drawing port onto
/// its window.
pub fn map_win_show_map_all(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_all_to_screen_1038_e428(host, port, screen);
}

/// The original's `ShowMap`: copies all of the drawing port of the game's map window onto
/// its window.
pub fn show_map(game: &Game, host: &mut (impl Drawing + WindowSystem)) {
    map_win_show_map_all(host, &game.map_window.port, &game.map_window.screen);
}

fn moved_by(area: &Rect, across: i16, down: i16) -> Rect {
    Rect {
        left: area.left.wrapping_add(across),
        top: area.top.wrapping_add(down),
        right: area.right.wrapping_add(across),
        bottom: area.bottom.wrapping_add(down),
    }
}

/// The original's `MapWin_ShowMap`: copies a part of the map window's drawing port onto
/// its window. The part is counted from the corner of the window's frame and ends where
/// the frame's width and height do; nothing is copied when nothing of it is left.
pub fn map_win_show_map(
    host: &mut (impl Drawing + WindowSystem),
    window: &ChildWindow,
    port: &Port,
    screen: &Screen,
    shown: ScreenBox,
) {
    let mut within_frame = Rect {
        left: shown.x,
        top: shown.y,
        right: shown.x.wrapping_add(shown.width),
        bottom: shown.y.wrapping_add(shown.height),
    };
    map_win_conform_to_view_window(window, &mut within_frame);
    let on_window = moved_by(&within_frame, window.rect.left, window.rect.top);
    if !rect_is_empty(&on_window) {
        copy_rect_to_screen_1038_e38f(host, port, screen, Some(&on_window));
    }
}

/// The original's `ShowMapRegion`: copies onto the game's map window the part of its
/// drawing port that shows a box of map squares, unless the box has no width or no
/// height on the screen.
pub fn show_map_region(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    column: i16,
    row: i16,
    columns: i16,
    rows: i16,
) {
    let view = &game.view;
    let shown = ScreenBox {
        x: column
            .wrapping_sub(view.first_column)
            .wrapping_mul(view.square_width),
        y: row
            .wrapping_sub(view.first_row)
            .wrapping_mul(view.square_height),
        width: view.square_width.wrapping_mul(columns),
        height: view.square_height.wrapping_mul(rows),
    };
    if shown.width > 0 && shown.height > 0 {
        let map_window = &game.map_window;
        map_win_show_map(
            host,
            &map_window.child,
            &map_window.port,
            &map_window.screen,
            shown,
        );
    }
}

/// A point of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowPoint {
    pub x: i16,
    pub y: i16,
}

/// The map wraps from east to west, so a column is also one map's width to either side
/// of itself. Gives whichever of those is nearer the centre column.
fn column_nearest(center_column: i16, column: i16, map_width: i16) -> i16 {
    let distance_from_center = |column: i16| column.wrapping_sub(center_column).wrapping_abs();
    let one_map_west = column.wrapping_sub(map_width);
    let one_map_east = column.wrapping_add(map_width);
    if distance_from_center(column) > distance_from_center(one_map_west) {
        one_map_west
    } else if distance_from_center(column) > distance_from_center(one_map_east) {
        one_map_east
    } else {
        column
    }
}

/// Where a square starts along the frame when the centre square is drawn in the middle
/// of a frame of the given length.
fn start_along_frame(squares_from_center: i16, square_size: i16, frame_length: i16) -> i16 {
    let center_square_start = frame_length.wrapping_sub(square_size) / 2;
    squares_from_center
        .wrapping_mul(square_size)
        .wrapping_add(center_square_start)
}

/// The original's `mappos_to_winpos`: where in the map window a map square is drawn, by
/// the square the window draws in the middle of its frame.
pub fn mappos_to_winpos(
    map_window: &MapWindow,
    window: &ChildWindow,
    map_size: MapSize,
    column: i16,
    row: i16,
) -> WindowPoint {
    let square_size = map_win_tile_size(map_window);
    let frame = &window.rect;
    let drawn_column = column_nearest(map_window.center_column, column, map_size.width);
    let columns_from_center = drawn_column.wrapping_sub(map_window.center_column);
    let rows_from_center = row.wrapping_sub(map_window.center_row);
    WindowPoint {
        x: start_along_frame(
            columns_from_center,
            square_size,
            rect_width_1038_dfbd(frame),
        )
        .wrapping_add(frame.left),
        y: start_along_frame(rows_from_center, square_size, rect_height_1038_dfdc(frame))
            .wrapping_add(frame.top),
    }
}
