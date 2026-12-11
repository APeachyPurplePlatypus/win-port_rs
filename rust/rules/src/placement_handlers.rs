//! What moving, resizing and minimising a window notes in the preferences.

use crate::control::{ctl_move, Control};
use crate::control_chain::Controls;
use crate::drawing::{port_height_1048_d86c, port_width_1048_d4f6, port_width_1048_d853, Port};
use crate::game::Game;
use crate::host::{Drawing, Handlers, WindowSystem};
use crate::screen_area::{rect_height_1048_d6ba, rect_width_1048_d69b, Rect};
use crate::title_bar::{col_child_draw_non_client, col_child_draw_title_bar};
use crate::window_object::{
    call_handler_slot_1894, call_repaint_handler, win_minimize_of, ChildWindow, DialogWindow,
};
use crate::window_placement::game_prefs_get_window;
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::{
    msdo_all_tasks_1048_d701, msget_size_parent_of, msget_win_size_of_1048_e1d6,
    msis_window_maximized_of, msis_window_minimized_of_1048_d8ad, win_show_and_focus_1048_d8f7,
};

/// The states the preferences keep a window in.
pub const PLACED_AT_ITS_AREA: i16 = 0;
pub const PLACED_MINIMIZED: i16 = 1;
pub const PLACED_MAXIMIZED: i16 = 2;

/// The number the preferences keep the main window's placement under.
const MAIN_WINDOW: i16 = 1;

pub(crate) fn assert_an_event_is_handled(game: &Game, routine: &str) {
    assert!(
        game.event_window != WindowRef::NONE,
        "{routine} reads the window whose event is handled, and there is none"
    );
}

fn placement_kept_for(game: &Game, child: &ChildWindow) -> Option<usize> {
    let placement = game_prefs_get_window(&game.prefs, child.placement_window)?;
    (child.saves_placement != 0).then_some(placement)
}

/// The original's `ColChild_MinButton`: a click on a child window's title button makes
/// the window an icon, and notes that in the preferences where they keep the window's
/// placement. The original finds the window as the one whose event is being handled.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn col_child_min_button(
    game: &mut Game,
    system: &mut impl WindowSystem,
    screen: &Screen,
    child: &ChildWindow,
) {
    assert_an_event_is_handled(game, "ColChild_MinButton");
    if let Some(placement) = placement_kept_for(game, child) {
        game.prefs.placements[placement].state = PLACED_MINIMIZED;
    }
    win_minimize_of(system, screen);
}

/// The original's `ColChild_OnMove`: a child window that has moved takes the keyboard,
/// and the preferences note its state and, unless it is an icon, where in its parent it
/// is now. The original finds the window as the one whose event is being handled.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn col_child_on_move(
    game: &mut Game,
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    dialog: &DialogWindow,
    child: &ChildWindow,
) {
    assert_an_event_is_handled(game, "ColChild_OnMove");
    win_show_and_focus_1048_d8f7(system, controls, screen, dialog);
    note_child_placement(game, system, screen, child);
}

/// The original's `ColChild_OnSize`: a child window whose size has changed lays its client
/// area out again inside its frame, draws its title bar, tells its routine for a new size
/// how the size changed, lets the system handle what is waiting, and has the preferences
/// note its state and, unless it is an icon, where in its parent it is now. The original
/// finds the window as the one whose event is being handled.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn col_child_on_size(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Handlers),
    port: &Port,
    screen: &Screen,
    child: &mut ChildWindow,
    title: &[u8],
    size_code: i16,
) {
    assert_an_event_is_handled(game, "ColChild_OnSize");
    lay_out_client_area(port, child);
    col_child_draw_title_bar(game, host, port, screen, child, title);
    call_handler_slot_1894(host, child, size_code);
    msdo_all_tasks_1048_d701(host);
    note_child_placement(game, host, screen, child);
}

/// The original's `ColChild_DrawAll`: a child window lays its client area out again
/// inside its frame, moves its title button to the right of its title bar, draws its frame
/// and title bar, has its paint routine draw the client area, and has the preferences note
/// its state and, unless it is an icon, where in its parent it is now. The original finds
/// the window as the one whose event is being handled.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn col_child_draw_all(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Handlers),
    port: &Port,
    screen: &Screen,
    child: &mut ChildWindow,
    title_button: &Control,
    title: &[u8],
) {
    assert_an_event_is_handled(game, "ColChild_DrawAll");
    lay_out_client_area(port, child);
    let button_left = port_width_1048_d4f6(port).wrapping_sub(TITLE_BUTTON_FROM_RIGHT);
    ctl_move(host, title_button, button_left, 0);
    col_child_draw_non_client(game, host, port, child, title);
    // The original names the window whose event is handled once more: the same window.
    call_repaint_handler(host, child);
    note_child_placement(game, host, screen, child);
}

const TITLE_BUTTON_FROM_RIGHT: i16 = 0x20;

fn lay_out_client_area(port: &Port, child: &mut ChildWindow) {
    child.rect = Rect {
        left: CLIENT_LEFT,
        top: CLIENT_TOP,
        right: port_width_1048_d853(port).wrapping_sub(CLIENT_MARGIN),
        bottom: port_height_1048_d86c(port).wrapping_sub(CLIENT_MARGIN),
    };
}

/// Where a child window's client area starts inside its frame, and how far in from the
/// frame's right and bottom it ends.
const CLIENT_LEFT: i16 = 10;
const CLIENT_TOP: i16 = 0x20;
const CLIENT_MARGIN: i16 = 10;

/// Has the preferences, where they keep a child window's placement, note whether it is an
/// icon or maximized and, unless it is an icon, where in its parent it is.
fn note_child_placement(
    game: &mut Game,
    system: &mut impl WindowSystem,
    screen: &Screen,
    child: &ChildWindow,
) {
    let Some(placement) = placement_kept_for(game, child) else {
        return;
    };
    if msis_window_minimized_of_1048_d8ad(system, screen) != 0 {
        game.prefs.placements[placement].state = PLACED_MINIMIZED;
        return;
    }
    let state = if msis_window_maximized_of(system, screen) != 0 {
        PLACED_MAXIMIZED
    } else {
        PLACED_AT_ITS_AREA
    };
    let area = msget_size_parent_of(system, screen);
    game.prefs.placements[placement].state = state;
    game.prefs.placements[placement].area = area;
}

/// The original's `MainWin_OnMove`: the preferences note where the main window has moved
/// to while it is narrower and lower than the desktop, or that it is an icon. The
/// original finds the window as the one whose event is being handled.
///
/// Panics while no event is being handled and the preferences place the main window,
/// where the original reads through no window.
pub fn main_win_on_move(game: &mut Game, system: &mut impl WindowSystem, screen: &Screen) {
    let Some(placement) = game_prefs_get_window(&game.prefs, MAIN_WINDOW) else {
        return;
    };
    assert_an_event_is_handled(game, "MainWin_OnMove");
    let area = msget_win_size_of_1048_e1d6(system, screen);
    let desktop = system.desktop_size();
    if msis_window_minimized_of_1048_d8ad(system, screen) != 0 {
        game.prefs.placements[placement].state = PLACED_MINIMIZED;
    } else if rect_width_1048_d69b(&desktop) > rect_width_1048_d69b(&area)
        && rect_height_1048_d6ba(&desktop) > rect_height_1048_d6ba(&area)
    {
        game.prefs.placements[placement].area = area;
        game.prefs.placements[placement].state = PLACED_AT_ITS_AREA;
    }
}

/// The original's `MainWin_OnSize`: the preferences note that the main window fills the
/// desktop, that it is an icon, or where it is now. The original finds the window as the
/// one whose event is being handled.
///
/// Panics while no event is being handled and the preferences place the main window,
/// where the original reads through no window.
pub fn main_win_on_size(game: &mut Game, system: &mut impl WindowSystem, screen: &Screen) {
    let Some(placement) = game_prefs_get_window(&game.prefs, MAIN_WINDOW) else {
        return;
    };
    assert_an_event_is_handled(game, "MainWin_OnSize");
    let area = msget_win_size_of_1048_e1d6(system, screen);
    let desktop = system.desktop_size();
    if rect_width_1048_d69b(&desktop) <= rect_width_1048_d69b(&area)
        && rect_height_1048_d6ba(&desktop) <= rect_height_1048_d6ba(&area)
    {
        game.prefs.placements[placement].state = PLACED_MAXIMIZED;
    } else if msis_window_minimized_of_1048_d8ad(system, screen) != 0 {
        game.prefs.placements[placement].state = PLACED_MINIMIZED;
    } else {
        game.prefs.placements[placement].area = area;
        game.prefs.placements[placement].state = PLACED_AT_ITS_AREA;
    }
}
