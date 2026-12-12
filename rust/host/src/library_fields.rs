//! The drawing library's one-line routines: each reads or sets one value that the library,
//! a port, a picture, an area or a window object keeps, or picks one of two numbers.

use colonization_rules::drawing::{Port, Sprite};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::host::TickClock;
use colonization_rules::screen_area::{Point, Rect};
use colonization_rules::window_ref::{Screen, WindowRef};

use crate::surfaces::DrawingSystem;

/// The original's `rect_width_1068_96a9`: how far an area's right edge is from its left.
pub fn rect_width_1068_96a9(area: &Rect) -> i16 {
    area.right.wrapping_sub(area.left)
}

/// The original's `rect_height_1068_96c8`: how far an area's bottom edge is from its top.
pub fn rect_height_1068_96c8(area: &Rect) -> i16 {
    area.bottom.wrapping_sub(area.top)
}

/// The original's `rect_width_1068_99a9`: how wide the bounds a picture was cut from are.
pub fn rect_width_1068_99a9(sprite: &Sprite) -> i16 {
    rect_width_1068_96a9(&sprite.bounds)
}

/// The original's `rect_height_1068_99c8`: how tall the bounds a picture was cut from are.
pub fn rect_height_1068_99c8(sprite: &Sprite) -> i16 {
    rect_height_1068_96c8(&sprite.bounds)
}

/// The original's `port_stride_1068_986d`: how many bytes a row of a port takes.
pub fn port_stride_1068_986d(port: &Port) -> i16 {
    port.row_bytes
}

/// The original's `port_height_1068_9886`: how many rows a port has.
pub fn port_height_1068_9886(port: &Port) -> i16 {
    port.height
}

/// The original's `port_surface_1068_989f`: where a locked port's pixels are.
pub fn port_surface_1068_989f(port: &Port) -> FarPointer {
    port.pixels
}

/// The original's `port_bounds`: the whole area of a port.
pub fn port_bounds(port: &Port) -> &Rect {
    &port.bounds
}

/// The original's `GRPort_GetWin_1068_968c`: the surface a port draws on.
pub fn grport_get_win_1068_968c(port: &Port) -> WindowRef {
    port.window
}

/// The original's `GRPort_GetWin_1068_d91d`: the surface a port draws on.
pub fn grport_get_win_1068_d91d(port: &Port) -> WindowRef {
    port.window
}

/// The original's `get_win_1068_d72a`: the system's window a window object draws in.
pub fn get_win_1068_d72a(screen: &Screen) -> WindowRef {
    screen.window
}

/// The original's `get_ctable_1068_d77f`: the colours a window object draws with.
pub fn get_ctable_1068_d77f(screen: &Screen) -> FarPointer {
    screen.color_table
}

/// The original's `Sprite_SetHotSpot`: makes `x` and `y` the point of a picture that lands
/// on the place it is drawn at.
pub fn sprite_set_hot_spot(sprite: &mut Sprite, x: i16, y: i16) {
    sprite.hot_spot = Point { x, y };
}

/// The original's `Sprite_GetHotSpot`: the point of a picture that lands on the place it is
/// drawn at.
pub fn sprite_get_hot_spot(sprite: &Sprite) -> Point {
    sprite.hot_spot
}

/// The original's `TextColor`: makes `colour` the one text and lines are drawn in, and gives
/// the one they were drawn in before.
pub fn text_color(system: &mut DrawingSystem, colour: u8) -> u8 {
    std::mem::replace(&mut system.line_colour, colour)
}

/// The original's `error_code_set`: keeps the number of the drawing library's last error.
pub fn error_code_set(system: &mut DrawingSystem, code: i16) {
    system.error_code = code;
}

/// The original's `min_int_1068_9847`: the smaller of two numbers.
pub fn min_int_1068_9847(first: i16, second: i16) -> i16 {
    first.min(second)
}

/// The original's `max_int_1068_98e4`: the larger of two numbers.
pub fn max_int_1068_98e4(first: i16, second: i16) -> i16 {
    first.max(second)
}

/// The original's `MSGetTicks_1068_990a`: the clock's tick count.
pub fn msget_ticks_1068_990a(clock: &mut impl TickClock) -> i32 {
    clock.ticks()
}

/// The original's `swap_word_identity_1068_9518`: the number it is given, unchanged.
/// The original's `byte_swap_1068_97f1`: a word with its two bytes swapped, as the
/// pictures' sizes are stored with their high byte first.
pub fn byte_swap_1068_97f1(word: u16) -> u16 {
    word.swap_bytes()
}

pub fn swap_word_identity_1068_9518(word: i16) -> i16 {
    word
}

/// The original's `report_error_1068_963d`: an empty routine; the errors the library
/// reports through it go nowhere.
pub fn report_error_1068_963d() {}

/// The original's `report_error_1068_98bc`: an empty routine; the errors the library
/// reports through it, with a place, go nowhere.
pub fn report_error_1068_98bc() {}
