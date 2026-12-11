//! Dragging a picture over a child window: what is under the picture is kept aside, and put
//! back each time the picture moves on.

use crate::drawing::{Port, Sprite};
use crate::event_table::{
    set_on_lbutton_up_1048_d9fc, set_on_lclick_1048_da6c, set_on_mousemove_1048_da35, Handler,
};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::placement_handlers::assert_an_event_is_handled;
use crate::port_making::grport_ctor;
use crate::screen_area::{
    in_rect, rect_height_1048_d6ba, rect_height_1048_dae9, rect_width_1048_d69b,
    rect_width_1048_daca, Rect,
};
use crate::window_classes::ChildWindowParts;
use crate::window_object::{port_release_capture, port_set_capture, ChildWindow};
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen;

const WINDOW_DROPPED_ON: i16 = 1;
const NOT_DROPPED: i16 = 0;
/// The original's `ColChild_DragIconMove`, as a window's routine for the mouse moving.
pub const DRAG_ON_MOUSE_MOVE: Handler = Handler(0x1048_179d);
/// The original's `ColChild_DragIconMUp`, as a window's routine for the left button going
/// up.
pub const DRAG_ON_MOUSE_UP: Handler = Handler(0x1048_1921);
/// Pictures are dragged at their own size.
const FULL_SIZE: (i16, i16) = (1, 1);
/// Where a dragged picture is before the mouse first moves: one pixel at the corner.
const FIRST_PICTURE_AREA: Rect = Rect {
    left: 0,
    top: 0,
    right: 1,
    bottom: 1,
};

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

/// The routines a window had for the mouse before a drag took them over.
struct MouseHandlers {
    on_mouse_move: Handler,
    on_mouse_up: Handler,
    on_left_click: Handler,
}

/// The original's `ColChild_DragIcon`: drags a picture over a child window at its own size
/// until it is let go of, and gives where the mouse was then, from the corner of the
/// window's frame, across then down. While it is dragged, the picture's hot spot is at its
/// corner and the window's routines for the mouse are the drag's.
pub fn col_child_drag_icon(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &mut ChildWindowParts,
    sprite: &mut Sprite,
) -> (i16, i16) {
    host.set_clip(&window.window.port, &window.frame.rect);
    let scale = host.sprite_scale();
    host.set_sprite_scale(FULL_SIZE.0, FULL_SIZE.1);
    let handlers_before = take_over_the_mouse(window);
    let (hot_x, hot_y) = host.hot_spot(sprite);
    host.set_hot_spot(sprite, 0, 0);
    game.icon_drag.picture = *sprite;
    port_set_capture(host, &window.window.screen);
    window.frame.dropped = NOT_DROPPED;
    make_the_keeper(host, &mut game.icon_drag, sprite);
    while window.frame.dropped == NOT_DROPPED {
        host.do_drag_task(game, window);
    }
    port_release_capture(host, &window.window.screen);
    give_back_the_mouse(window, handlers_before);
    host.reset_clip(&window.window.port);
    host.set_hot_spot(sprite, hot_x, hot_y);
    let drag = &mut game.icon_drag;
    let dropped_at = (
        drag.dropped_x.wrapping_sub(window.frame.rect.left),
        drag.dropped_y.wrapping_sub(window.frame.rect.top),
    );
    host.set_sprite_scale(scale.0, scale.1);
    host.dispose_port(&mut drag.keeper);
    dropped_at
}

fn take_over_the_mouse(window: &mut ChildWindowParts) -> MouseHandlers {
    let table = &mut window.window.table;
    let on_mouse_up = set_on_lbutton_up_1048_d9fc(table, DRAG_ON_MOUSE_UP);
    let on_mouse_move = set_on_mousemove_1048_da35(table, DRAG_ON_MOUSE_MOVE);
    let on_left_click = set_on_lclick_1048_da6c(table, Handler::NONE);
    MouseHandlers {
        on_mouse_move,
        on_mouse_up,
        on_left_click,
    }
}

fn give_back_the_mouse(window: &mut ChildWindowParts, handlers: MouseHandlers) {
    let table = &mut window.window.table;
    set_on_lbutton_up_1048_d9fc(table, handlers.on_mouse_up);
    set_on_lclick_1048_da6c(table, handlers.on_left_click);
    set_on_mousemove_1048_da35(table, handlers.on_mouse_move);
}

/// Makes the port that keeps aside what is under the picture, the picture's size, with the
/// picture at the window's corner.
fn make_the_keeper(host: &mut impl Drawing, drag: &mut IconDrag, sprite: &Sprite) {
    grport_ctor(&mut drag.keeper);
    let width = rect_width_1048_daca(&sprite.bounds);
    let height = rect_height_1048_dae9(&sprite.bounds);
    host.init_port_sized(&mut drag.keeper, width, height);
    drag.keeper_area = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    drag.picture_area = FIRST_PICTURE_AREA;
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
