//! Brings the map window up to date with the selected unit and the cursor.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_unit_picture::{generate_active_unit, generate_units_region, selected_unit};
use crate::map_view::{on_screen, set_cursor_pos};
use crate::map_window::map_win_draw_cursor;
use crate::popup_text::PopupFonts;
use crate::window_classes::ReportWindowParts;

const GIVING_ORDERS: i16 = 0;
const ONE_SQUARE: i16 = 1;

/// The original's `GameBrains_CursorUpdate`. While units are given orders the cursor is moved
/// onto the selected unit, and the unit is redrawn there, shown in the first half of the
/// blink, when it is on the screen. Otherwise the units on the cursor's square are redrawn,
/// and outside orders the cursor is drawn in the second half of the blink.
pub fn game_brains_cursor_update(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let is_giving_orders = game.header.view_mode() == GIVING_ORDERS;
    let is_selected_unit_shown = is_giving_orders && {
        let unit = selected_unit(game, "GameBrains_CursorUpdate");
        let (column, row) = (i16::from(unit.x()), i16::from(unit.y()));
        set_cursor_pos(game, column, row);
        on_screen(&game.view, column, row)
    };
    if is_selected_unit_shown {
        let blink = i16::from(!game.is_second_blink_half);
        generate_active_unit(game, host, controls, report, blink, fonts);
    } else {
        let cursor = game.cursor;
        let (column, row) = (cursor.column, cursor.row);
        generate_units_region(
            game, host, controls, report, column, row, ONE_SQUARE, ONE_SQUARE, fonts,
        );
    }
    if !is_giving_orders && game.is_second_blink_half {
        let map_window = game.map_window;
        let cursor = game.cursor;
        map_win_draw_cursor(
            game,
            host,
            &map_window.port,
            &map_window.child,
            &map_window.map,
            cursor.column,
            cursor.row,
        );
    }
}
