//! What a click of the mouse on the map window does.

use crate::child_window::{map_win_win_pos2_map_pos, MapWindow};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::WindowSystem;
use crate::record::{field_position, table_byte};
use crate::screen_area::{in_rect, Rect};
use crate::unit::{self, Unit};
use crate::window_object::{track_popup_submenu_1038_e2b5, DialogWindow, Menu};
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::{msdo_all_tasks_1038_e2a2, win_show_and_focus_1038_e279};

/// The map window as its mouse routines see it.
pub struct MapClickParts<'a> {
    /// The area of the window the map is drawn in.
    pub map_area: &'a Rect,
    pub map_window: &'a MapWindow,
    pub controls: &'a Controls,
    pub screen: &'a Screen,
    pub dialog: &'a DialogWindow,
    /// The menus of the game's main window.
    pub menu_owner: &'a Menu,
}

const VIEW_MODE_WITH_UNITS: i16 = 0;
const UNIT_SUBMENU: i16 = 2;
const ROUTINE: &str = "MapWin_RightMouseClick";

/// The original's `MapWin_RightMouseClick`: a right click on the selected unit's square of
/// the map opens the unit's menu there while the map shows units; a click beside the map
/// gives the window the keyboard. Either way the system then handles what is waiting. A
/// right click that comes while one is handled is let go. The original finds the window
/// as the one whose event is being handled.
///
/// Panics while no event is being handled, where the original reads through no window, and
/// for a click on the map showing units while no unit is selected, where the original reads
/// the bytes before the unit table.
pub fn map_win_right_mouse_click(
    game: &mut Game,
    system: &mut impl WindowSystem,
    map: &MapClickParts,
    x: i16,
    y: i16,
) {
    if game.is_map_right_click_handled {
        return;
    }
    game.is_map_right_click_handled = true;
    assert!(
        game.event_window != WindowRef::NONE,
        "{ROUTINE} reads the window whose event is handled, and there is none"
    );
    if in_rect(map.map_area, x, y) {
        let across = x.wrapping_sub(map.map_area.left);
        let down = y.wrapping_sub(map.map_area.top);
        if is_selected_unit_under(game, map.map_window, across, down) {
            track_popup_submenu_1038_e2b5(
                system,
                map.screen,
                map.menu_owner,
                UNIT_SUBMENU,
                across,
                down,
            );
        }
    } else {
        win_show_and_focus_1038_e279(system, map.controls, map.screen, map.dialog);
    }
    msdo_all_tasks_1038_e2a2(system);
    game.is_map_right_click_handled = false;
}

/// Whether the map shows units and the selected unit stands on the square under a point of
/// the map's area.
fn is_selected_unit_under(game: &Game, map_window: &MapWindow, across: i16, down: i16) -> bool {
    let square = map_win_win_pos2_map_pos(map_window, &game.view, across, down);
    if game.header.view_mode() != VIEW_MODE_WITH_UNITS {
        return false;
    }
    let selected_unit_byte = |field_offset| {
        let position = field_position::<Unit>(game.header.selected_unit(), field_offset);
        i16::from(table_byte(&game.units.records, position, ROUTINE))
    };
    selected_unit_byte(unit::X_OFFSET) == square.column
        && selected_unit_byte(unit::Y_OFFSET) == square.row
}
