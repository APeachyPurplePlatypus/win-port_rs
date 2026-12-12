//! The drawing library's ports: locking a port's surface to reach its pixels, clipping, and
//! filling and copying areas of it.

use colonization_rules::drawing::Port;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::port_making::grport_init_struct;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::WindowRef;

use crate::blitters::{asm_copy_bits, asm_fill_rect, Area, BitmapShape};
use crate::library_fields::{
    error_code_set, min_int_1068_9847, rect_height_1068_96c8, rect_width_1068_96a9,
};
use crate::memory::{moved_by, Memory};
use crate::surfaces::{
    dispose_wing_surface, intersect_rect, msgraf_orient, msinit_graf, return_null,
    wing_dib_pointer, DrawingSystem,
};

/// The bytes of one entry of a port's table of where its rows start.
const ROW_START_BYTES: usize = 4;
/// The drawing library's error for a port the system made no surface for.
const NO_SURFACE_ERROR: i16 = 2;

/// The ports a copy reads and writes, which may be one port.
pub enum CopyPorts<'a> {
    Apart {
        from: &'a mut Port,
        onto: &'a mut Port,
    },
    Same(&'a mut Port),
}

impl CopyPorts<'_> {
    fn from(&mut self) -> &mut Port {
        match self {
            CopyPorts::Apart { from, .. } => from,
            CopyPorts::Same(port) => port,
        }
    }

    fn onto(&mut self) -> &mut Port {
        match self {
            CopyPorts::Apart { onto, .. } => onto,
            CopyPorts::Same(port) => port,
        }
    }
}

/// The original's `GRPort_Init`: lets go of a port's surface and makes the port anew over
/// an area, with a surface of its own, locked. With no area, or one without width or
/// height, the port is left without a surface. Gives 1, or 0 where the system made no
/// surface for the area.
pub fn grport_init(system: &mut DrawingSystem, port: &mut Port, area: Option<&Rect>) -> i16 {
    if port.window != WindowRef::NONE {
        if grport_is_locked(port) != 0 {
            msunlock_graf(system, port);
        }
        port.window = dispose_wing_surface(system, port.window);
    }
    let area =
        area.filter(|area| rect_width_1068_96a9(area) != 0 && rect_height_1068_96c8(area) != 0);
    let Some(area) = area else {
        grport_init_struct(port, None);
        return 1;
    };
    grport_init_struct(port, Some(area));
    port.window = msinit_graf(system, &port.bounds);
    if port.window == WindowRef::NONE {
        error_code_set(system, NO_SURFACE_ERROR);
        return 0;
    }
    port.row_bytes = system.record(port.window, "GRPort_Init").stride;
    mslock_graf(system, port);
    1
}

/// The original's `GRPort_Init_wh`: [`grport_init`] over an area `width` wide and `height`
/// high from the origin.
pub fn grport_init_wh(system: &mut DrawingSystem, port: &mut Port, width: i16, height: i16) -> i16 {
    let area = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    grport_init(system, port, Some(&area))
}

/// The original's `GRPort_IsLocked`: 1 while a port's pixels can be reached, else nought.
pub fn grport_is_locked(port: &Port) -> i8 {
    i8::from(port.pixels != FarPointer::NONE)
}

/// The original's `GRPort_GetClip`: the area drawing on a port is kept inside.
pub fn grport_get_clip(port: &Port) -> Rect {
    port.clip
}

/// The original's `GRPort_SetClip`: keeps drawing on a port inside `area`, as far as it
/// lies on the port.
pub fn grport_set_clip(port: &mut Port, area: &Rect) {
    port.clip = intersect_rect(area, &port.bounds);
    msset_clip(port.window, &port.clip);
}

/// The original's `GRPort_ResetClip`: lets drawing reach the whole of a port again.
pub fn grport_reset_clip(port: &mut Port) {
    port.clip = port.bounds;
    msset_clip(port.window, &port.clip);
}

/// The original's `MSSetClip`: an empty routine. Windows clips through the port's own clip,
/// so the system is told nothing.
pub fn msset_clip(_surface: WindowRef, _clip: &Rect) {}

/// The original's `MSLockGraf`: where a port is not locked, reaches its surface's pixels and
/// makes the table of where each of its rows starts. A port without a surface stays
/// unlocked.
pub fn mslock_graf(system: &mut DrawingSystem, port: &mut Port) {
    if grport_is_locked(port) != 0 {
        return;
    }
    port.pixels = wing_dib_pointer(system, port.window);
    if port.pixels == FarPointer::NONE {
        return;
    }
    let table_bytes = (port.height as u16).wrapping_mul(ROW_START_BYTES as u16);
    port.rows = system.memory.allocate(usize::from(table_bytes));
    let is_top_down = msgraf_orient(system, port.window) != 0;
    let table = system.memory.bytes_mut(port.rows, "MSLockGraf");
    for (row, start) in row_starts(port, is_top_down).enumerate() {
        let entry = row * ROW_START_BYTES;
        table
            .get_mut(entry..entry + ROW_START_BYTES)
            .unwrap_or_else(|| {
                panic!("`MSLockGraf` writes row {row} of a table of {table_bytes} bytes")
            })
            .copy_from_slice(&start.to_le_bytes());
    }
}

/// Where each row of a port starts from the start of its pixels: the first row is written
/// even for a port of no height.
fn row_starts(port: &Port, is_top_down: bool) -> impl Iterator<Item = i32> {
    let stride = i32::from(port.row_bytes);
    let (first, step) = if is_top_down {
        (0, stride)
    } else {
        let last_row = i32::from(port.height.wrapping_sub(1));
        (last_row.wrapping_mul(stride), stride.wrapping_neg())
    };
    let row_count = usize::try_from(port.height).unwrap_or(0).max(1);
    std::iter::successors(Some(first), move |start| Some(start.wrapping_add(step))).take(row_count)
}

/// The original's `MSUnlockGraf`: where a port is locked, lets its pixels go and gives back
/// the table of where its rows start, whose far pointer the port keeps.
pub fn msunlock_graf(system: &mut DrawingSystem, port: &mut Port) {
    if grport_is_locked(port) == 0 {
        return;
    }
    port.pixels = return_null(port.window);
    system.memory.free(port.rows, "MSUnlockGraf");
}

/// The original's `GRPort_PixelMap`: where the pixel at `x` and `y` of a locked port is,
/// found through the port's table of where its rows start and moved to as a huge pointer
/// moves. A row outside the table, or a port without pixels, stops the port.
pub fn grport_pixel_map(memory: &Memory, port: &Port, x: i16, y: i16) -> FarPointer {
    const ROUTINE: &str = "GRPort_PixelMap";
    let entry = moved_by(port.rows, i32::from(y.wrapping_mul(ROW_START_BYTES as i16)));
    let row_start = memory
        .bytes(entry, ROUTINE)
        .get(..ROW_START_BYTES)
        .and_then(|bytes| bytes.try_into().ok())
        .map(i32::from_le_bytes)
        .unwrap_or_else(|| panic!("`{ROUTINE}` reads row {y} past the end of its table"));
    memory.huge_moved_by(port.pixels, row_start.wrapping_add(i32::from(x)), ROUTINE)
}

/// The original's `GRPort_NextScanLine`: a pointer into one row of a port moved to the row
/// below it, as a far pointer moves.
pub fn grport_next_scan_line(system: &DrawingSystem, port: &Port, row: FarPointer) -> FarPointer {
    // BUG(1995) B99: the step moves a far pointer, which wraps inside its 64 kilobytes.
    moved_by(row, i32::from(row_below_step(system, port)))
}

/// The original's `GRPort_PrevScanLine`: a pointer into one row of a port moved to the row
/// above it, as a far pointer moves.
pub fn grport_prev_scan_line(system: &DrawingSystem, port: &Port, row: FarPointer) -> FarPointer {
    // BUG(1995) B99: the step moves a far pointer, which wraps inside its 64 kilobytes.
    moved_by(row, i32::from(row_below_step(system, port).wrapping_neg()))
}

/// How far in memory the row below a row of a port starts: back by a row's bytes where the
/// surface is not top-down.
fn row_below_step(system: &DrawingSystem, port: &Port) -> i16 {
    if msgraf_orient(system, port.window) == 0 {
        port.row_bytes.wrapping_neg()
    } else {
        port.row_bytes
    }
}

/// The original's `GRPort_FillColor`: fills the part of an area inside a port's clip with
/// one colour. A port that is not locked is locked first, and left locked.
pub fn grport_fill_color(system: &mut DrawingSystem, port: &mut Port, area: &Rect, color: i16) {
    if grport_is_locked(port) == 0 {
        mslock_graf(system, port);
    }
    let filled = intersect_rect(area, &port.clip);
    let Some(filled) = area_of(&filled) else {
        return;
    };
    let shape = bitmap_shape(system, port);
    let pixels = system.memory.bytes_mut(port.pixels, "GRPort_FillColor");
    asm_fill_rect(pixels, shape, filled, color as u8);
}

/// The original's `GRPort_FillColor_all`: fills all of a port's clip with one colour.
pub fn grport_fill_color_all(system: &mut DrawingSystem, port: &mut Port, color: i16) {
    let clip = port.clip;
    grport_fill_color(system, port, &clip, color);
}

/// The original's `GRPort_CopyToPort`: copies the part of `source` inside one port's clip
/// onto the part of `destination` inside another's, as much of it as both parts hold. A
/// port that is not locked is locked for the copy only.
pub fn grport_copy_to_port(
    system: &mut DrawingSystem,
    ports: &mut CopyPorts,
    source: &Rect,
    destination: &Rect,
) {
    let from_was_locked = lock_for_a_moment(system, ports.from());
    let onto_was_locked = lock_for_a_moment(system, ports.onto());
    let from_area = intersect_rect(source, &ports.from().clip);
    let onto_area = intersect_rect(destination, &ports.onto().clip);
    let width = min_int_1068_9847(
        rect_width_1068_96a9(&onto_area),
        rect_width_1068_96a9(&from_area),
    );
    let height = min_int_1068_9847(
        rect_height_1068_96c8(&onto_area),
        rect_height_1068_96c8(&from_area),
    );
    if width != 0 && height != 0 {
        let from = *ports.from();
        let onto = *ports.onto();
        let from_shape = bitmap_shape(system, &from);
        let onto_shape = bitmap_shape(system, &onto);
        let mut bitmaps = system
            .memory
            .copy_bitmaps(from.pixels, onto.pixels, "GRPort_CopyToPort");
        let copied = Area {
            x: from_area.left,
            y: from_area.top,
            width,
            height,
        };
        asm_copy_bits(
            &mut bitmaps,
            from_shape,
            onto_shape,
            copied,
            onto_area.left,
            onto_area.top,
        );
    }
    if !from_was_locked {
        msunlock_graf(system, ports.from());
    }
    if !onto_was_locked {
        msunlock_graf(system, ports.onto());
    }
}

/// Locks a port that is not locked, and says whether it was locked already.
fn lock_for_a_moment(system: &mut DrawingSystem, port: &mut Port) -> bool {
    let was_locked = grport_is_locked(port) != 0;
    if !was_locked {
        mslock_graf(system, port);
    }
    was_locked
}

/// How the blitters are told a port's pixels lie: rows `row_bytes` apart, counted from the
/// last in memory where the surface is not top-down.
pub(crate) fn bitmap_shape(system: &DrawingSystem, port: &Port) -> BitmapShape {
    let direction = if msgraf_orient(system, port.window) != 0 {
        1
    } else {
        -1
    };
    BitmapShape {
        stride: port.row_bytes.wrapping_mul(direction),
        height: port.height,
    }
}

fn area_of(area: &Rect) -> Option<Area> {
    let width = rect_width_1068_96a9(area);
    let height = rect_height_1068_96c8(area);
    (width != 0 && height != 0).then_some(Area {
        x: area.left,
        y: area.top,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfaces::GrafRec;

    #[test]
    #[should_panic(expected = "`MSLockGraf` writes row 0 of a table of 0 bytes")]
    fn locking_a_port_of_no_height_writes_past_its_table() {
        let mut system = DrawingSystem::default();
        let bitmap = system.create_bitmap(4);
        let window = system.keep_record(GrafRec {
            bitmap,
            ..GrafRec::default()
        });
        let mut port = Port {
            window,
            ..Port::default()
        };
        mslock_graf(&mut system, &mut port);
    }

    /// A locked port of 640 by 200 pixels lying bottom-up: 128000 bytes, over two numbers.
    fn locked_port_of_two_64_kilobytes(system: &mut DrawingSystem) -> Port {
        const WIDTH: i16 = 640;
        const HEIGHT: i16 = 200;
        let bitmap = system.create_bitmap(WIDTH as usize * HEIGHT as usize);
        let window = system.keep_record(GrafRec {
            bitmap,
            ..GrafRec::default()
        });
        let mut port = Port {
            width: WIDTH,
            height: HEIGHT,
            row_bytes: WIDTH,
            window,
            ..Port::default()
        };
        mslock_graf(system, &mut port);
        port
    }

    #[test]
    fn a_pixel_is_found_across_64_kilobytes() {
        let mut system = DrawingSystem::default();
        let port = locked_port_of_two_64_kilobytes(&mut system);
        let row_crossing = 97;
        assert_eq!(
            grport_pixel_map(&system.memory, &port, 0, row_crossing),
            FarPointer(0x1_ff00)
        );
        assert_eq!(
            grport_pixel_map(&system.memory, &port, 300, row_crossing),
            FarPointer(0x2_002c)
        );
    }

    #[test]
    fn a_step_to_the_next_row_wraps_inside_its_64_kilobytes() {
        let mut system = DrawingSystem::default();
        let port = locked_port_of_two_64_kilobytes(&mut system);
        let row_above = grport_pixel_map(&system.memory, &port, 0, 96);
        assert_eq!(row_above, FarPointer(0x2_0180));
        let stepped = grport_next_scan_line(&system, &port, row_above);
        assert_eq!(stepped, FarPointer(0x2_ff00));
        assert_ne!(stepped, grport_pixel_map(&system.memory, &port, 0, 97));
        assert_eq!(grport_prev_scan_line(&system, &port, stepped), row_above);
    }

    #[test]
    #[should_panic(expected = "`GRPort_PixelMap` reads row 200 past the end of its table")]
    fn a_row_past_the_table_stops_the_port() {
        let mut system = DrawingSystem::default();
        let port = locked_port_of_two_64_kilobytes(&mut system);
        grport_pixel_map(&system.memory, &port, 0, 200);
    }
}
