//! Drawing the whole map window afresh: its terrain, settlements, colonies and units.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_colonies::draw_colonies_view;
use crate::map_cursor_update::game_brains_cursor_update;
use crate::map_region::generate_terrain_map;
use crate::map_unit_picture::generate_units;
use crate::map_view::set_cursor_pos;
use crate::map_villages::draw_settlements_view;
use crate::map_window::{show_map, update_terrain};
use crate::popup_text::PopupFonts;
use crate::window_classes::ReportWindowParts;

/// The nation whose view of the terrain shows every square, when the whole map is shown.
const EVERY_SQUARE_SEEN: i16 = -1;

/// The view mode in which the player moves the cursor over the map.
const VIEWING_THE_MAP: i16 = 1;

/// The original's `DrawMap`: draws the terrain the viewing nation has seen, or all of it when
/// the whole map is shown, then the settlements, the colonies and the units over it, into the
/// map window's port; copies it to the screen only when `is_shown` is set.
pub fn draw_map(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    is_shown: bool,
    fonts: PopupFonts,
) {
    let viewer = if game.header.is_whole_map_shown() {
        EVERY_SQUARE_SEEN
    } else {
        game.header.view_nation()
    };
    generate_terrain_map(game, host, viewer);
    draw_settlements_view(game, host, controls, report, fonts);
    draw_colonies_view(game, host);
    update_terrain(game, host);
    generate_units(game, host, controls, report, fonts);
    if is_shown {
        show_map(game, host);
    }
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
    report: &ReportWindowParts,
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
