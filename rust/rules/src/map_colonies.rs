//! The colonies drawn over a picture of the map, each at its square.

use crate::arithmetic::shift_left_in_sixteen_bits;
use crate::child_window::{map_win_get_zoom, EIGHTHS_AT_NO_ZOOM};
use crate::colony::{Colony, X_OFFSET, Y_OFFSET};
use crate::colony_facts::can_see;
use crate::colony_icon::fort_draw;
use crate::drawing::Port;
use crate::game::Game;
use crate::host::Drawing;
use crate::map_planes::site_get;
use crate::map_view::{conform_to_view, on_screen, MapView};
use crate::record::{field_position, table_byte};

/// The colonies' size on the colony window's map, in eighths: twice as large as it is.
const COLONY_MAP_EIGHTHS: i16 = 0x10;
/// A site byte's bit for the first nation that has seen the square; the next nations' follow.
const SEEN_BY_FIRST_NATION: u16 = 0x10;

/// The original's `DrawColonies`: draws every colony on the squares the main window shows
/// onto a port, at twice its size and with no population or name.
pub fn draw_colonies(game: &mut Game, drawing: &mut impl Drawing, port: &Port) {
    let mut colony: u8 = 0;
    while i16::from(colony) < game.header.colony_count() {
        let (column, row) = colony_square(game, i16::from(colony), "DrawColonies");
        if on_screen(&game.view, column, row) {
            let (across, down) = place_on_port(&game.view, column, row);
            let index = i16::from(colony);
            fort_draw(
                game,
                drawing,
                port,
                index,
                across,
                down,
                COLONY_MAP_EIGHTHS,
                false,
                false,
            );
        }
        colony = colony.wrapping_add(1);
    }
}

/// The original's `DrawColoniesRegion`: draws, on the map's port, every colony in a part of
/// the map the main window shows that the viewing nation can see and has seen, with its
/// population and name, at the map window's zoom. With the whole map shown, a colony on a
/// square not yet seen is drawn as well.
pub fn draw_colonies_region(
    game: &mut Game,
    drawing: &mut impl Drawing,
    first_column: i16,
    first_row: i16,
    columns: i16,
    rows: i16,
) {
    let viewer = game.header.view_nation();
    let seen_by_viewer = shift_left_in_sixteen_bits(SEEN_BY_FIRST_NATION, viewer) as u8;
    let mut region = MapView {
        first_column,
        first_row,
        last_column: first_column.wrapping_add(columns).wrapping_sub(1),
        last_row: first_row.wrapping_add(rows).wrapping_sub(1),
        ..MapView::BLANK
    };
    conform_to_view(
        &game.view,
        &mut region.first_column,
        &mut region.first_row,
        &mut region.last_column,
        &mut region.last_row,
    );
    let mut colony: i16 = 0;
    while game.header.colony_count() > colony {
        let (column, row) = colony_square(game, colony, "DrawColoniesRegion");
        let is_drawn = on_screen(&region, column, row)
            && can_see(game, colony, viewer)
            && (site_get(game, column, row) & seen_by_viewer != 0
                || game.header.is_whole_map_shown());
        if is_drawn {
            let (across, down) = place_on_port(&game.view, column, row);
            let map_port = game.map_drawing.port;
            let eighths = map_win_get_zoom(&game.map_window.map).wrapping_add(EIGHTHS_AT_NO_ZOOM);
            fort_draw(
                game, drawing, &map_port, colony, across, down, eighths, true, true,
            );
        }
        colony = colony.wrapping_add(1);
    }
}

pub(crate) fn colony_square(game: &Game, colony: i16, routine: &str) -> (i16, i16) {
    let byte = |offset| {
        let position = field_position::<Colony>(colony, offset);
        i16::from(table_byte(&game.colonies, position, routine))
    };
    (byte(X_OFFSET), byte(Y_OFFSET))
}

/// Where a square's top left corner is on a port that shows the main window's squares.
pub(crate) fn place_on_port(view: &MapView, column: i16, row: i16) -> (i16, i16) {
    let across = column
        .wrapping_sub(view.first_column)
        .wrapping_mul(view.square_width);
    let down = row
        .wrapping_sub(view.first_row)
        .wrapping_mul(view.square_height);
    (across, down)
}

/// The original's `draw_colonies_view`: draws the colonies in all of the part of the map
/// the main window shows, as `draw_colonies_region` does.
pub fn draw_colonies_view(game: &mut Game, drawing: &mut impl Drawing) {
    let view = game.view;
    draw_colonies_region(
        game,
        drawing,
        view.first_column,
        view.first_row,
        view.columns,
        view.rows,
    );
}
