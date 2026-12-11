//! Drawing a region of the map's squares onto the map's drawing port.

use crate::arithmetic::{max_int_1040_445d, min_int_1040_4483};
use crate::child_window::map_win_get_zoom;
use crate::directions::SIDE_COUNT;
use crate::game::Game;
use crate::host::Drawing;
use crate::map_planes::position_of_square;
use crate::map_square::map_draw_square;
use crate::map_window::compute_view_parameters;

/// The map's pictures are scaled by the zoom and this many eighths.
const EIGHTHS: i16 = 8;
const WHOLE_SIZE: (i16, i16) = (1, 1);
const NO_NATION: i16 = 0;
/// The bits of the seen mask start above the low four bits of a site.
const SEEN_SHIFT: u32 = 4;
/// The processor shifts by only the low five bits of a count.
const SHIFT_COUNT_MASK: i16 = 0x1f;

/// The original's `GenerateTerrainMapRegion`: draws the squares of a region of the map
/// that the map window shows, row by row, as the nation given has seen them, or as they are
/// for a nation below nought; a square on the map's border as fog. The squares of the
/// border repeat the plane bytes of the square inside them.
pub fn generate_terrain_map_region(
    game: &mut Game,
    host: &mut impl Drawing,
    x: i16,
    y: i16,
    width: i16,
    height: i16,
    nation: i16,
) {
    let zoom = map_win_get_zoom(&game.map_window.map);
    host.set_sprite_scale(zoom.wrapping_add(EIGHTHS), EIGHTHS);
    game.drawn_squares.region_seen_mask = seen_mask_of(nation);
    compute_view_parameters(game);
    let view = game.view;
    if view.last_column >= x && view.last_row >= y {
        let first = (
            max_int_1040_445d(x, view.first_column),
            max_int_1040_445d(y, view.first_row),
        );
        let last = (
            min_int_1040_4483(x.wrapping_add(width).wrapping_sub(1), view.last_column),
            min_int_1040_4483(y.wrapping_add(height).wrapping_sub(1), view.last_row),
        );
        draw_rows(game, host, first, last);
    }
    host.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
}

fn seen_mask_of(nation: i16) -> u8 {
    if nation < NO_NATION {
        return 0;
    }
    let count = (nation & SHIFT_COUNT_MASK) as u32;
    let nation_bit = 1i16.checked_shl(count).unwrap_or(0) as u8;
    (i16::from(nation_bit) << SEEN_SHIFT) as u8
}

/// Draws the squares from the first column and row to the last. The plane bytes start at
/// the first square inside the border of each row and move on only past squares inside
/// it. The place drawn at moves on past every square, and is left one square past the last.
fn draw_rows(game: &mut Game, host: &mut impl Drawing, first: (i16, i16), last: (i16, i16)) {
    let (first_column, first_row) = first;
    let (last_column, last_row) = last;
    let view = game.view;
    let map_size = game.map_size;
    let inner_column = max_int_1040_445d(1, first_column);
    let inner_row = max_int_1040_445d(1, first_row);
    let row_across = inner_column
        .wrapping_sub(view.first_column)
        .wrapping_mul(view.square_width);
    game.map_drawing.square_down = inner_row
        .wrapping_sub(view.first_row)
        .wrapping_mul(view.square_height);
    let mut row_plane_position = usize::from(position_of_square(map_size, inner_column, inner_row));
    let mut row_seams_position = seams_position(map_size.width, inner_column, inner_row);
    for row in first_row..=last_row {
        let is_inner_row = row > 0 && map_size.height.wrapping_sub(1) > row;
        game.map_drawing.square_row = row;
        read_squares_from(game, row_plane_position, row_seams_position);
        game.map_drawing.square_across = row_across;
        for column in first_column..=last_column {
            let is_inner_column = column > 0 && map_size.width.wrapping_sub(1) > column;
            let is_inner = is_inner_column && is_inner_row;
            game.map_drawing.square_column = column;
            map_draw_square(game, host, !is_inner);
            let drawing = &mut game.map_drawing;
            drawing.square_across = drawing.square_across.wrapping_add(view.square_width);
            if is_inner {
                read_squares_from(
                    game,
                    game.drawn_squares.region_terrain_position + 1,
                    game.map_drawing.overlay_position + SIDE_COUNT,
                );
            }
        }
        let drawing = &mut game.map_drawing;
        drawing.square_down = drawing.square_down.wrapping_add(view.square_height);
        if is_inner_row {
            row_plane_position += map_size.width as usize;
            row_seams_position += map_size.width as usize * SIDE_COUNT;
        }
    }
}

fn read_squares_from(game: &mut Game, plane_position: usize, seams_position: usize) {
    game.map_drawing.overlay_position = seams_position;
    let squares = &mut game.drawn_squares;
    squares.region_terrain_position = plane_position;
    squares.region_feature_position = plane_position;
    squares.region_site_position = plane_position;
}

/// Where a square's sides start in the seam block, as the original adds the column's and
/// the row's start at 16 bits.
fn seams_position(map_width: i16, column: i16, row: i16) -> usize {
    let column_start = column << 2;
    let row_start = map_width.wrapping_mul(row) << 2;
    usize::from((column_start as u16).wrapping_add(row_start as u16))
}

/// The original's `GenerateTerrainMap`: draws every square the map window shows, as the
/// nation given has seen them.
pub fn generate_terrain_map(game: &mut Game, host: &mut impl Drawing, nation: i16) {
    compute_view_parameters(game);
    let view = game.view;
    generate_terrain_map_region(
        game,
        host,
        view.first_column,
        view.first_row,
        view.columns,
        view.rows,
        nation,
    );
}

/// The original's `redraw_map_in_mode`: draws every square the map window shows, as the
/// nation given has seen them, with the map's mode of drawing again set to `mode` while it
/// does, and nought after.
pub fn redraw_map_in_mode(game: &mut Game, host: &mut impl Drawing, nation: i16, mode: i16) {
    const NO_REDRAW_MODE: i16 = 0;
    game.redraw_mode = mode;
    generate_terrain_map(game, host, nation);
    game.redraw_mode = NO_REDRAW_MODE;
}
