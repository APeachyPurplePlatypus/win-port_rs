//! Drawing the map window afresh, whole or a region of it: its terrain, settlements, colonies
//! and units.

use crate::arithmetic::{
    max_int_1008_ce9c, max_int_1038_e46c, min_int_1008_ce76, min_int_1038_e446,
};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Handlers, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_colonies::draw_colonies_view;
use crate::map_cursor_update::game_brains_cursor_update;
use crate::map_region::{generate_terrain_map, generate_terrain_map_region};
use crate::map_unit_picture::{generate_active_unit, generate_units, generate_units_region};
use crate::map_view::{conform_to_view_size, set_cursor_pos};
use crate::map_villages::draw_settlements_view;
use crate::map_window::{
    map_win_update_terrain, recenter_the_games_map_window, show_map, show_map_region,
    squares_in_map_window, update_terrain,
};
use crate::menu_items::freeze_menus;
use crate::mini_map_highlight::MiniMapPicture;
use crate::mini_map_picture::mini_win_update_terrain;
use crate::popup_text::PopupFonts;
use crate::window_classes::ReportWindowParts;
use crate::window_object::Menu;

/// The nation whose view of the terrain shows every square, when the whole map is shown.
const EVERY_SQUARE_SEEN: i16 = -1;

/// How near, in squares, a rectangle may come to an edge of the view before the map is
/// centred afresh.
const SCROLL_MARGIN: i16 = 4;

/// The first square of the view past the map's border, on either axis.
const FIRST_INNER_SQUARE: i16 = 1;

/// The view mode in which the player moves the cursor over the map.
const VIEWING_THE_MAP: i16 = 1;

/// The width and height of a region of one square.
const ONE_SQUARE: i16 = 1;

/// The original's `DrawMap`: draws the terrain the viewing nation has seen, or all of it when
/// the whole map is shown, then the settlements, the colonies and the units over it, into the
/// map window's port; copies it to the screen only when `is_shown` is set.
pub fn draw_map(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    is_shown: bool,
    fonts: PopupFonts,
) {
    let viewer = viewing_nation(game);
    generate_terrain_map(game, host, viewer);
    draw_settlements_view(game, host, controls, report, fonts);
    draw_colonies_view(game, host);
    update_terrain(game, host);
    generate_units(game, host, controls, report, fonts);
    if is_shown {
        show_map(game, host);
    }
}

/// The nation the map is drawn as seen by, or -1 for every square seen while the whole map
/// is shown.
pub(crate) fn viewing_nation(game: &Game) -> i16 {
    if game.header.is_whole_map_shown() {
        EVERY_SQUARE_SEEN
    } else {
        game.header.view_nation()
    }
}

/// The original's `DrawMapRegion`: as `DrawMap` does, for `columns` by `rows` squares from
/// `column` and `row`, cut down to the view: draws their terrain, the settlements and
/// colonies of the view over it, copies the squares to the map window and the small map,
/// and draws their units; copies them to the screen only when `is_shown` is set.
#[allow(clippy::too_many_arguments)]
pub fn draw_map_region(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    mut column: i16,
    mut row: i16,
    mut columns: i16,
    mut rows: i16,
    is_shown: bool,
    fonts: PopupFonts,
) {
    conform_to_view_size(&game.view, &mut column, &mut row, &mut columns, &mut rows);
    let viewer = viewing_nation(game);
    generate_terrain_map_region(game, host, column, row, columns, rows, viewer);
    draw_settlements_view(game, host, controls, report, fonts);
    draw_colonies_view(game, host);
    update_terrain_region(
        game, host, controls, report, mini_map, column, row, columns, rows, fonts,
    );
    generate_units_region(
        game, host, controls, report, column, row, columns, rows, fonts,
    );
    if is_shown {
        show_map_region(game, host, column, row, columns, rows);
    }
}

/// The original's `GameBrains_SetViewMode`: puts the player to viewing the map, redraws and
/// shows the square of the selected unit, if one is, and greys the commands that need a
/// unit.
#[allow(clippy::too_many_arguments)]
pub fn game_brains_set_view_mode(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    menu_owner: &Menu,
    fonts: PopupFonts,
) {
    game.header.set_view_mode(VIEWING_THE_MAP);
    let selected_unit = game.header.selected_unit();
    if selected_unit >= 0 {
        let (column, row) = selected_unit_square(game, "GameBrains_SetViewMode");
        draw_map_region(
            game, host, controls, report, mini_map, column, row, ONE_SQUARE, ONE_SQUARE, true,
            fonts,
        );
    }
    freeze_menus(host, menu_owner);
}

/// The original's `redraw_active_unit_tile`: copies the square of the selected unit, cut
/// down to the view, from the map onto the map window's port, draws the selected unit over
/// it as `GenerateActiveUnit` does with `blink`, and copies the square to the screen.
#[allow(clippy::too_many_arguments)]
pub fn redraw_active_unit_tile(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    blink: i16,
    fonts: PopupFonts,
) {
    let (mut column, mut row) = selected_unit_square(game, "redraw_active_unit_tile");
    let (mut columns, mut rows) = (ONE_SQUARE, ONE_SQUARE);
    conform_to_view_size(&game.view, &mut column, &mut row, &mut columns, &mut rows);
    update_terrain_region(
        game, host, controls, report, mini_map, column, row, columns, rows, fonts,
    );
    generate_active_unit(game, host, controls, report, blink, fonts);
    show_map_region(game, host, column, row, columns, rows);
}

/// The column and row of the selected unit; `routine` names the original routine that reads
/// it, should the selected unit be past the unit table.
fn selected_unit_square(game: &Game, routine: &str) -> (i16, i16) {
    let selected_unit = game.header.selected_unit();
    let unit = usize::try_from(selected_unit)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{routine} reads unit {selected_unit}, outside the unit table"));
    (i16::from(unit.x()), i16::from(unit.y()))
}

/// The original's `UpdateTerrainRegion`: copies `columns` by `rows` squares of the map from
/// `column` and `row` onto the map window's port, and draws the small map again, copying
/// those squares of it to the screen; nothing when the squares take up no room in the map
/// window.
#[allow(clippy::too_many_arguments)]
pub fn update_terrain_region(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    column: i16,
    row: i16,
    columns: i16,
    rows: i16,
    fonts: PopupFonts,
) {
    let in_map_window = squares_in_map_window(&game.view, column, row, columns, rows);
    if in_map_window.width <= 0 || in_map_window.height <= 0 {
        return;
    }
    let map_window = &game.map_window;
    map_win_update_terrain(
        game,
        host,
        &map_window.port,
        &map_window.child,
        in_map_window.x,
        in_map_window.y,
        in_map_window.width,
        in_map_window.height,
    );
    mini_win_update_terrain(
        game, host, controls, report, mini_map, column, row, columns, rows, fonts,
    );
}

/// The original's `set_center`: centres the map on a square of the map and draws it afresh.
/// While the player views the map the cursor is moved there too; when `is_cursor_moved` is set
/// the cursor's old square is redrawn first if the cursor was shown, and the new square is
/// redrawn after, with the cursor hidden.
#[allow(clippy::too_many_arguments)]
pub fn set_center(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    is_cursor_moved: bool,
    fonts: PopupFonts,
) {
    if !on_map(game.map_size, x, y) {
        return;
    }
    if game.header.view_mode() == VIEWING_THE_MAP {
        if is_cursor_moved && game.is_second_blink_half {
            game_brains_cursor_update(game, host, controls, report, fonts);
        }
        set_cursor_pos(game, x, y);
        if is_cursor_moved {
            game.is_second_blink_half = false;
            game_brains_cursor_update(game, host, controls, report, fonts);
        }
    }
    game.view.center_column = x;
    game.view.center_row = y;
    draw_map(game, host, controls, report, true, fonts);
}

/// The original's `force_map`: brings the square (`x`, `y`) into the view, as
/// [`possibly_center`] does for a rectangle of that one square, without moving the cursor.
pub fn force_map(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) {
    possibly_center(game, host, controls, report, (x, y), (x, y), false, fonts);
}

/// The nearest and the farthest the map window is drawn.
const NEAREST_ZOOM: i16 = 0;
const FARTHEST_ZOOM: i16 = 3;

/// The original's `set_map_view_mode`: draws the map window as near as `zoom` says, kept
/// within the zooms there are, and brings the cursor's square into the view as
/// [`force_map`] does; draws the map afresh where that did not already.
pub fn set_map_view_mode(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    zoom: i16,
    fonts: PopupFonts,
) {
    game.map_zoom = min_int_1008_ce76(FARTHEST_ZOOM, max_int_1008_ce9c(NEAREST_ZOOM, zoom));
    let cursor = (game.cursor.column, game.cursor.row);
    let is_centred = possibly_center(game, host, controls, report, cursor, cursor, false, fonts);
    if !is_centred {
        draw_map(game, host, controls, report, true, fonts);
    }
}

/// The original's `possibly_center`: when the rectangle from (`x1`, `y1`) to (`x2`, `y2`)
/// comes within four squares of an edge of the view that the map could still scroll past,
/// centres the map on (`x1`, `y1`), as [`set_center`] does, and draws the map window afresh.
/// Gives whether it did.
#[allow(clippy::too_many_arguments)]
pub fn possibly_center(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    (x1, y1): (i16, i16),
    (x2, y2): (i16, i16),
    is_cursor_moved: bool,
    fonts: PopupFonts,
) -> bool {
    let first_column = min_int_1038_e446(x1, x2);
    let last_column = max_int_1038_e46c(x1, x2);
    let first_row = min_int_1038_e446(y1, y2);
    let last_row = max_int_1038_e46c(y1, y2);
    let is_near_an_edge = is_near_first_edge(game.view.first_column, first_column)
        || is_near_first_edge(game.view.first_row, first_row)
        || is_near_last_edge(game.view.last_column, last_column, game.map_size.width)
        || is_near_last_edge(game.view.last_row, last_row, game.map_size.height);
    if is_near_an_edge {
        set_center(game, host, controls, report, x1, y1, is_cursor_moved, fonts);
        recenter_the_games_map_window(game, host, x1, y1);
    }
    is_near_an_edge
}

/// Whether a rectangle starting at `first` comes within the margin of the view's first edge,
/// which the map can still scroll past.
fn is_near_first_edge(first_shown: i16, first: i16) -> bool {
    first_shown.wrapping_add(SCROLL_MARGIN) > first && first_shown > FIRST_INNER_SQUARE
}

/// Whether a rectangle ending at `last` comes within the margin of the view's last edge,
/// which the map can still scroll past.
fn is_near_last_edge(last_shown: i16, last: i16, map_side: i16) -> bool {
    last_shown.wrapping_sub(SCROLL_MARGIN) < last
        && last_shown < map_side.wrapping_sub(SCROLL_MARGIN)
}
