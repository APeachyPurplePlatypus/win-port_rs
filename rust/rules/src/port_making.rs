//! Making a drawing port, before it is given a surface.

use crate::drawing::Port;
use crate::far_pointer::FarPointer;
use crate::screen_area::Rect;
use crate::window_ref::WindowRef;

/// The original's `GRPort_InitStruct`: a port with no surface, as large as `area` or, with
/// none, of no size, drawing anywhere on itself.
pub fn grport_init_struct(port: &mut Port, area: Option<&Rect>) {
    port.pixels = FarPointer::NONE;
    port.window = WindowRef::NONE;
    port.color_seed = 0;
    port.row_bytes = 0;
    let (width, height) = area.map_or((0, 0), |area| {
        (
            area.right.wrapping_sub(area.left),
            area.bottom.wrapping_sub(area.top),
        )
    });
    port.height = height;
    port.width = width;
    let whole_port = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    port.bounds = whole_port;
    port.clip = whole_port;
}

/// The original's `GRPort_ctor`: a port with no surface and of no size.
pub fn grport_ctor(port: &mut Port) {
    grport_init_struct(port, None);
}
