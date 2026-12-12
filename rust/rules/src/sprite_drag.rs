//! Carrying a picture across a window under the mouse until its button is let go.

use crate::drawing::{port_height_1050_8ba9, port_width_1050_8b8a, Port, Sprite};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::port_making::grport_ctor;
use crate::screen_area::Rect;
use crate::window_making::GameWindowParts;
use crate::window_ref::WindowRef;
use crate::window_system::{
    copy_rect_to_screen_1050_8bfa, get_mouse_pos_for_1050_8f2b, screen_lbutton_pressed,
};

/// How far left of and above the mouse the picture is drawn, which puts an icon's corner
/// under a pointer whose hot spot is its own corner.
const PICTURE_LEFT_OF_MOUSE: i16 = 4;
const PICTURE_ABOVE_MOUSE: i16 = 16;
/// What the picture is taken to cover before it is first drawn.
const BEFORE_THE_FIRST_DRAWING: Rect = Rect {
    left: 0,
    top: 0,
    right: 1,
    bottom: 1,
};
/// The icon a click drags.
const DRAGGED_ICON: usize = 0x65;
const NOT_OWN_WINDOW: i8 = 0;
const REMOVE_THE_CLICK: i8 = 1;
const DO_NOT_WAIT: i8 = 0;

/// The original's `drag_sprite`: draws `sprite` under the mouse over the window, starting
/// from `x` and `y`, until the left button is let go, then puts the window back as it was.
/// Gives where the mouse was at the last look, which may be outside the window.
pub fn drag_sprite(
    host: &mut (impl Drawing + WindowSystem),
    window: &GameWindowParts,
    sprite: &Sprite,
    x: i16,
    y: i16,
) -> (i16, i16) {
    let width = port_width_1050_8b8a(&window.port);
    let height = port_height_1050_8ba9(&window.port);
    let whole_window = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    let mut kept_window = Port::default();
    grport_ctor(&mut kept_window);
    host.init_port_sized(&mut kept_window, width, height);
    host.copy_to_port(&window.port, &kept_window, &whole_window, &whole_window);
    let mut mouse = (x, y);
    let mut drawn = BEFORE_THE_FIRST_DRAWING;
    while screen_lbutton_pressed(
        host,
        &window.screen,
        NOT_OWN_WINDOW,
        REMOVE_THE_CLICK,
        DO_NOT_WAIT,
    ) == 0
    {
        mouse = get_mouse_pos_for_1050_8f2b(host, &window.screen);
        let (mouse_x, mouse_y) = mouse;
        let is_inside_window = (0..=width).contains(&mouse_x) && (0..=height).contains(&mouse_y);
        if is_inside_window {
            let restored = drawn.united_with(&whole_window);
            host.copy_to_port(&kept_window, &window.port, &restored, &restored);
            drawn = host.draw_sprite(
                sprite,
                &window.port,
                mouse_x.wrapping_sub(PICTURE_LEFT_OF_MOUSE),
                mouse_y.wrapping_sub(PICTURE_ABOVE_MOUSE),
            );
            copy_rect_to_screen_1050_8bfa(host, &window.port, &window.screen, Some(&restored));
            copy_rect_to_screen_1050_8bfa(host, &window.port, &window.screen, Some(&drawn));
        }
    }
    host.copy_to_port(&kept_window, &window.port, &whole_window, &whole_window);
    host.dispose_port(&mut kept_window);
    mouse
}

/// The original's `dispatch_click`: a click at `x`, `y` on the window whose event is being
/// handled drags the dragged icon over it from there.
///
/// Panics while no window's event is being handled, where the original drags over a window
/// object at nothing.
pub fn dispatch_click(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &GameWindowParts,
    x: i16,
    y: i16,
) {
    assert!(
        game.event_window != WindowRef::NONE,
        "dispatch_click drags a picture over no window"
    );
    drag_sprite(host, window, &game.icon_sprites[DRAGGED_ICON], x, y);
}
