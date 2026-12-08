//! The window that shows the whole map small, and what a click on it does.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Handlers, WindowSystem};
use crate::map_window::recenter_the_games_map_window;
use crate::screen_area::{in_rect, Rect};
use crate::window_object::DialogWindow;
use crate::window_ref::Screen;
use crate::window_system::win_take_focus;

/// Where the small map is drawn in the mini window and how large each of its squares is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MiniMapLayout {
    /// How far the small map starts from the corner of the area it is drawn in.
    pub origin_x: i16,
    pub origin_y: i16,
    pub square_width: i16,
    pub square_height: i16,
}

/// The parts of the mini window a click on it needs.
pub struct MiniWindowParts<'a> {
    /// The area of the window the small map is drawn in.
    pub map_area: &'a Rect,
    pub controls: &'a Controls,
    pub screen: &'a Screen,
    pub dialog: &'a DialogWindow,
}

/// How many squares of a size lie before a distance.
///
/// Panics for a square size of nought, where the original divides by nought.
fn squares_before(distance: i16, square_size: i16) -> i16 {
    assert!(
        square_size != 0,
        "MiniWin_LeftMouseClick divides by a square size of 0"
    );
    distance.wrapping_div(square_size)
}

/// The original's `MiniWin_LeftMouseClick`: a click on the small map centres the map on
/// the square clicked and draws the map window afresh; a click beside the small map gives
/// the mini window the keyboard.
pub fn mini_win_left_mouse_click(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    mini_window: &MiniWindowParts,
    x: i16,
    y: i16,
) {
    let map_area = mini_window.map_area;
    if !in_rect(map_area, x, y) {
        win_take_focus(
            host,
            mini_window.controls,
            mini_window.screen,
            mini_window.dialog,
        );
        return;
    }
    let layout = game.mini_map;
    let across = x.wrapping_sub(map_area.left.wrapping_add(layout.origin_x));
    let down = y.wrapping_sub(map_area.top.wrapping_add(layout.origin_y));
    let column = squares_before(across, layout.square_width);
    let row = squares_before(down, layout.square_height);
    recenter_the_games_map_window(game, host, column, row);
}

/// The original's `MiniWin_RightMouseClick`: does nothing. It works out where in the
/// small map's area the click was, and keeps the answer nowhere.
pub fn mini_win_right_mouse_click(_map_area: &Rect, _x: i16, _y: i16) {}
