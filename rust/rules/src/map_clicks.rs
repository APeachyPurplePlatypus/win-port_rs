//! What the mouse does on the map window: pointing, pressing and right clicks.

use crate::child_window::{map_win_win_pos2_map_pos, MapWindow, PointedSquare};
use crate::colony::{Colony, COLONY_RECORD_BYTES, COLONY_TABLE_CAPACITY};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::WindowSystem;
use crate::record::{field_position, table_byte};
use crate::screen_area::{in_rect, Rect};
use crate::unit::{self, Unit};
use crate::window_object::{
    track_popup_submenu_1038_e2b5, win_set_cursor_1038_e30a, DialogWindow, Menu,
};
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::{
    msdo_all_tasks_1038_e2a2, mswait_ticks_1038_e2f1, screen_lbutton_down_now, win_load_cursor,
    win_show_and_focus_1038_e279,
};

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

/// What the map window keeps of the left button between its mouse routines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapPointer {
    /// What letting the button go will do: [`PLAIN_CLICK`], [`SEND_TO_SQUARE`], or a part of
    /// the selected unit's square to move the unit toward.
    pub drag: i16,
    pub is_left_button_held: bool,
}

/// A drag that is a plain click on the square let go over.
pub const PLAIN_CLICK: i16 = -1;
/// A drag that sends the selected unit to the square let go over.
pub const SEND_TO_SQUARE: i16 = -2;

/// The map shows units and the selected unit takes orders.
const MOVING_UNITS: i16 = 0;
/// The map is looked over without units.
const VIEWING_THE_MAP: i16 = 1;

/// The pointer for sending a unit to a square: the first of the game's pointers.
const SEND_TO_SQUARE_CURSOR: usize = 0;
/// The system's own arrow, as `win_load_cursor` names it.
const ARROW_CURSOR_ID: i16 = -1;

/// The map window shows the pointer for sending a unit to a square.
const SENDING_TO_SQUARE: i16 = 0x80;
/// The map window shows the arrow.
const SHOWING_THE_ARROW: i16 = 0x1f4;
/// Added to a part of the selected unit's square: the map window shows the pointer for it.
const POINTING_AT_UNIT_PART: i16 = 0x1fe;

const UNIT_SUBMENU: i16 = 2;
/// How long a press of the left button is watched before it counts as held, in ticks:
/// first in any mode, then while units are moved.
const FIRST_PRESS_TICKS: i16 = 5;
const HELD_PRESS_TICKS: i16 = 0x14;

/// The original's `MapWin_RightMouseClick`: a right click on the selected unit's square of
/// the map opens the unit's menu there while the map shows units; a click beside the map
/// gives the window the keyboard. Either way the system then handles what is waiting. A
/// right click that comes while one is handled is let go. The original finds the window
/// as the one whose event is being handled.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn map_win_right_mouse_click(
    game: &mut Game,
    system: &mut impl WindowSystem,
    map: &MapClickParts,
    x: i16,
    y: i16,
) {
    const ROUTINE: &str = "MapWin_RightMouseClick";

    if game.is_map_right_click_handled {
        return;
    }
    game.is_map_right_click_handled = true;
    assert_event_is_handled(game, ROUTINE);
    if in_rect(map.map_area, x, y) {
        let (across, down) = point_in_map_area(map, x, y);
        let square = map_win_win_pos2_map_pos(map.map_window, &game.view, across, down);
        if game.header.view_mode() == MOVING_UNITS && is_selected_unit_on(game, &square, ROUTINE) {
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

/// The original's `MapWin_LeftMouseDown`: a press of the left button on the map notes
/// whether it is on the selected unit's square. Held a little while longer, while units are
/// moved, it turns the pointer into the one for sending the unit to a square and gives the
/// window the keyboard. A press beside the map gives the window the keyboard at once. The
/// system then handles what is waiting. A press that comes while one is handled is let go.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn map_win_left_mouse_down(
    game: &mut Game,
    system: &mut impl WindowSystem,
    map: &MapClickParts,
    pointer: &mut MapPointer,
    x: i16,
    y: i16,
) {
    const ROUTINE: &str = "MapWin_LeftMouseDown";

    if game.is_map_left_press_handled {
        return;
    }
    game.is_map_left_press_handled = true;
    assert_event_is_handled(game, ROUTINE);
    if in_rect(map.map_area, x, y) {
        press_on_map(game, system, map, pointer, x, y);
    } else {
        win_show_and_focus_1038_e279(system, map.controls, map.screen, map.dialog);
    }
    msdo_all_tasks_1038_e2a2(system);
    game.is_map_left_press_handled = false;
}

fn press_on_map(
    game: &mut Game,
    system: &mut impl WindowSystem,
    map: &MapClickParts,
    pointer: &mut MapPointer,
    x: i16,
    y: i16,
) {
    let (across, down) = point_in_map_area(map, x, y);
    let square = map_win_win_pos2_map_pos(map.map_window, &game.view, across, down);
    pointer.is_left_button_held = true;
    game.is_press_on_selected_unit = is_selected_unit_on(game, &square, "MapWin_LeftMouseDown");
    mswait_ticks_1038_e2f1(system, FIRST_PRESS_TICKS);
    if screen_lbutton_down_now(system) == 0 || game.header.view_mode() == VIEWING_THE_MAP {
        return;
    }
    mswait_ticks_1038_e2f1(system, HELD_PRESS_TICKS);
    if screen_lbutton_down_now(system) == 0 || game.map_pointer_state == SENDING_TO_SQUARE {
        return;
    }
    show_send_to_square_pointer(game, system, map.screen, pointer);
    win_show_and_focus_1038_e279(system, map.controls, map.screen, map.dialog);
}

/// The original's `MapWin_TrackMouse`: the pointer moving over the map. While the map is
/// looked over without units the arrow is shown. Otherwise the pointer over the selected
/// unit's square shows which part of it the unit would be moved toward; held off that
/// square after a press on it, it becomes the one for sending the unit to a square; and
/// with the button up off the square, it is the arrow. Nothing changes while the pointer
/// for sending a unit is shown, or while no event is being handled.
///
/// Panics while the map is looked over and no event is being handled, where the original
/// reads through no window.
pub fn map_win_track_mouse(
    game: &mut Game,
    system: &mut impl WindowSystem,
    map: &MapClickParts,
    pointer: &mut MapPointer,
    x: i16,
    y: i16,
) {
    const ROUTINE: &str = "MapWin_TrackMouse";

    if game.header.view_mode() == VIEWING_THE_MAP {
        assert_event_is_handled(game, ROUTINE);
        win_load_cursor(system, map.screen, ARROW_CURSOR_ID);
        pointer.drag = PLAIN_CLICK;
        return;
    }
    if game.event_window == WindowRef::NONE || game.map_pointer_state == SENDING_TO_SQUARE {
        return;
    }
    let (across, down) = point_in_map_area(map, x, y);
    let square = map_win_win_pos2_map_pos(map.map_window, &game.view, across, down);
    if is_selected_unit_on(game, &square, ROUTINE) {
        point_at_unit_part(game, system, map.screen, pointer, square.part);
    } else if pointer.is_left_button_held {
        if game.is_press_on_selected_unit {
            show_send_to_square_pointer(game, system, map.screen, pointer);
        }
    } else if game.map_pointer_state != SHOWING_THE_ARROW {
        win_load_cursor(system, map.screen, ARROW_CURSOR_ID);
        game.map_pointer_state = SHOWING_THE_ARROW;
        pointer.drag = PLAIN_CLICK;
    }
}

fn assert_event_is_handled(game: &Game, routine: &str) {
    assert!(
        game.event_window != WindowRef::NONE,
        "{routine} reads the window whose event is handled, and there is none"
    );
}

/// A point of the window, counted from the top left corner of the map's area.
fn point_in_map_area(map: &MapClickParts, x: i16, y: i16) -> (i16, i16) {
    (
        x.wrapping_sub(map.map_area.left),
        y.wrapping_sub(map.map_area.top),
    )
}

/// Shows the pointer for a part of the selected unit's square, the arrow for its middle,
/// unless it is shown already; letting the button go would then move the unit that way.
fn point_at_unit_part(
    game: &mut Game,
    system: &mut impl WindowSystem,
    screen: &Screen,
    pointer: &mut MapPointer,
    part: i16,
) {
    let pointer_state = POINTING_AT_UNIT_PART.wrapping_add(part);
    if pointer_state == game.map_pointer_state {
        return;
    }
    if part == 0 {
        win_load_cursor(system, screen, ARROW_CURSOR_ID);
    } else {
        win_set_cursor_1038_e30a(system, screen, &game.cursors[part as usize]);
    }
    game.map_pointer_state = pointer_state;
    pointer.drag = part;
}

fn show_send_to_square_pointer(
    game: &mut Game,
    system: &mut impl WindowSystem,
    screen: &Screen,
    pointer: &mut MapPointer,
) {
    win_set_cursor_1038_e30a(system, screen, &game.cursors[SEND_TO_SQUARE_CURSOR]);
    game.map_pointer_state = SENDING_TO_SQUARE;
    pointer.drag = SEND_TO_SQUARE;
}

/// Whether the selected unit stands on a square; the row is read only where the column is
/// the square's.
fn is_selected_unit_on(game: &Game, square: &PointedSquare, routine: &str) -> bool {
    i16::from(selected_unit_byte(game, unit::X_OFFSET, routine)) == square.column
        && i16::from(selected_unit_byte(game, unit::Y_OFFSET, routine)) == square.row
}

/// A byte of the selected unit's record.
///
/// Panics, naming the routine, where the byte lies before the colonies' table or past the
/// units'.
fn selected_unit_byte(game: &Game, field_offset: usize, routine: &str) -> u8 {
    const COLONY_TABLE_BYTES: i32 = (COLONY_RECORD_BYTES * COLONY_TABLE_CAPACITY) as i32;

    let position = field_position::<Unit>(game.header.selected_unit(), field_offset);
    if position >= 0 {
        return table_byte(&game.units.records, position, routine);
    }
    // BUG(1995) B81: with no unit selected the record before the unit table is read, and
    // the colonies' table ends where the units' begins.
    table_byte::<Colony>(&game.colonies, COLONY_TABLE_BYTES + position, routine)
}
