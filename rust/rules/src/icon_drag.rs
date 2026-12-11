//! Dragging a picture over a child window: what is under the picture is kept aside, and put
//! back each time the picture moves on.

use crate::drawing::{Port, Sprite};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::placement_handlers::assert_an_event_is_handled;
use crate::screen_area::{in_rect, rect_height_1048_d6ba, rect_width_1048_d69b, Rect};
use crate::window_object::ChildWindow;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen;

const WINDOW_DROPPED_ON: i16 = 1;

/// The picture being dragged over a child window, and what is under it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IconDrag {
    /// Where what is under the picture is kept aside: a port the picture's size.
    pub keeper: Port,
    /// All of the keeper, as an area.
    pub keeper_area: Rect,
    /// Where the picture is in the window.
    pub picture_area: Rect,
    pub picture: Sprite,
    /// Where the mouse was when the picture was let go of.
    pub dropped_x: i16,
    pub dropped_y: i16,
}

/// The original's `ColChild_DragIconMUp`: lets the dragged picture go over the window whose
/// event is handled, whose drawing port is `port`: puts back what was under the picture,
/// shows that on the window, and notes where the mouse was and that the window was dropped
/// on.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn col_child_drag_icon_mup(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    child: &mut ChildWindow,
    x: i16,
    y: i16,
) {
    assert_an_event_is_handled(game, "ColChild_DragIconMUp");
    let drag = &mut game.icon_drag;
    put_back_what_is_under(host, drag, port);
    copy_rect_to_screen(host, port, screen, Some(&drag.picture_area));
    drag.dropped_x = x;
    drag.dropped_y = y;
    child.dropped = WINDOW_DROPPED_ON;
}

/// The original's `ColChild_DragIconMove`: moves the dragged picture so that it is centred
/// on the mouse, while the mouse is in the window whose event is handled: puts back what
/// was under it, keeps aside what is under its new place, draws it there, and shows both
/// places on the window.
///
/// Panics while no event is being handled, where the original reads through no window.
pub fn col_child_drag_icon_move(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    child: &ChildWindow,
    x: i16,
    y: i16,
) {
    assert_an_event_is_handled(game, "ColChild_DragIconMove");
    if !in_rect(&child.rect, x, y) {
        return;
    }
    let drag = &mut game.icon_drag;
    put_back_what_is_under(host, drag, port);
    let left_behind = drag.picture_area;
    drag.picture_area = area_centred_on(&drag.keeper_area, x, y);
    host.copy_to_port(port, &drag.keeper, &drag.picture_area, &drag.keeper_area);
    let at = drag.picture_area;
    let drawn = host.draw_sprite(&drag.picture, port, at.left, at.top);
    copy_rect_to_screen(host, port, screen, Some(&drawn));
    copy_rect_to_screen(host, port, screen, Some(&left_behind));
}

fn put_back_what_is_under(host: &mut impl Drawing, drag: &IconDrag, port: &Port) {
    host.copy_to_port(&drag.keeper, port, &drag.keeper_area, &drag.picture_area);
}

/// An area the size of `size`, centred on a place; the half sizes are rounded down.
fn area_centred_on(size: &Rect, x: i16, y: i16) -> Rect {
    let width = rect_width_1048_d69b(size);
    let height = rect_height_1048_d6ba(size);
    let left = x.wrapping_sub(width >> 1);
    let top = y.wrapping_sub(height >> 1);
    Rect {
        left,
        top,
        right: left.wrapping_add(width),
        bottom: top.wrapping_add(height),
    }
}
