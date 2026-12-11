//! A block of the map's squares brought from the map's drawing port onto the map window a
//! row of dots at a time, in a shuffled order.

use crate::child_window::{map_win_tile_size, MapWindow};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::row_wipe::{wipe_rows, Wipe};
use crate::screen_area::Rect;
use crate::window_making::GameWindowParts;
use crate::window_object::ChildWindow;

const NO_TRANSPARENT_COLOR: i16 = -1;
const ROWS_AT_A_TIME: i16 = 1;
const TICKS_BETWEEN_ROWS: i16 = 3;

/// The original's `map_draw_tile_rect`: brings the block of `columns` by `rows` squares
/// from the square at `column` and `row` onto the map window, where the window shows them
/// within its frame, a row of dots at a time with a short wait between rows.
#[allow(clippy::too_many_arguments)]
pub fn map_draw_tile_rect(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &GameWindowParts,
    frame: &ChildWindow,
    map_window: &MapWindow,
    column: i16,
    row: i16,
    columns: i16,
    rows: i16,
) {
    let square_size = map_win_tile_size(map_window);
    let across = column
        .wrapping_sub(game.view.first_column)
        .wrapping_mul(square_size);
    let down = row
        .wrapping_sub(game.view.first_row)
        .wrapping_mul(square_size);
    let wipe = Wipe {
        area: Rect {
            left: across,
            top: down,
            right: columns.wrapping_mul(square_size).wrapping_add(across),
            bottom: rows.wrapping_mul(square_size).wrapping_add(down),
        },
        x: frame.rect.left.wrapping_add(across),
        y: frame.rect.top.wrapping_add(down),
        transparent_color: NO_TRANSPARENT_COLOR,
        rows_at_a_time: ROWS_AT_A_TIME,
    };
    let map_port = game.map_drawing.port;
    wipe_rows(
        &mut game.random,
        host,
        &map_port,
        window,
        &wipe,
        TICKS_BETWEEN_ROWS,
    );
}
