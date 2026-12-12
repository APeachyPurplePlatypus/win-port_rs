//! The surfaces the system gives the drawing library's ports: the original's WinG bitmaps,
//! and the record `MSInitGraf` keeps for each.

use std::collections::HashMap;

use colonization_rules::far_pointer::FarPointer;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::WindowRef;

use crate::memory::Memory;

/// The record of a port's surface: the bitmap its pixels are in, and how that lies in
/// memory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GrafRec {
    pub handle: u16,
    pub device_context: u16,
    pub selected_object: i16,
    pub bitmap: u16,
    pub previous_object: u16,
    /// 1 where the bitmap's first row is first in memory.
    pub top_down: i16,
    pub width: i16,
    pub height: i16,
    pub stride: i16,
}

/// Where a surface record is: the far pointer the original keeps in a port.
const FIRST_RECORD_PLACE: u32 = 0x9000_0000;
const RECORD_PLACE_STEP: u32 = 0x1_0000;

/// What the system keeps for the drawing library: its memory, its bitmaps, and the records
/// of the ports' surfaces.
#[derive(Debug, Default)]
pub struct DrawingSystem {
    pub memory: Memory,
    /// The pixels of each bitmap, by the bitmap's handle.
    bitmaps: Vec<FarPointer>,
    /// The surface records, by the 32 bits of the far pointer a port keeps to each.
    records: HashMap<u32, GrafRec>,
    /// The colour text and lines are drawn in.
    pub line_colour: u8,
    /// The number of the drawing library's last error.
    pub error_code: i16,
}

impl DrawingSystem {
    /// Makes a bitmap of `byte_count` bytes and gives its handle, which is never nought.
    pub fn create_bitmap(&mut self, byte_count: usize) -> u16 {
        let pixels = self.memory.allocate(byte_count);
        self.bitmaps.push(pixels);
        u16::try_from(self.bitmaps.len()).expect("the system makes fewer than 65536 bitmaps")
    }

    /// The pixels of a bitmap, as WinG's `WinGGetDIBPointer` gives them: nowhere for a
    /// handle that is no bitmap.
    pub fn bitmap_pixels(&self, bitmap: u16) -> FarPointer {
        usize::from(bitmap)
            .checked_sub(1)
            .and_then(|slot| self.bitmaps.get(slot))
            .copied()
            .unwrap_or(FarPointer::NONE)
    }

    /// Keeps a surface record and gives the far pointer a port keeps to it.
    pub fn keep_record(&mut self, record: GrafRec) -> WindowRef {
        let place = FIRST_RECORD_PLACE + RECORD_PLACE_STEP * self.records.len() as u32;
        let surface = WindowRef(place);
        self.records.insert(place, record);
        surface
    }

    pub fn record(&self, surface: WindowRef, routine: &str) -> &GrafRec {
        self.records
            .get(&surface.0)
            .unwrap_or_else(|| panic!("`{routine}` reads {surface:x?}, which is no surface"))
    }
}

/// The original's `MSGrafOrient`: 1 for a surface whose first row is first in memory, else
/// nought.
pub fn msgraf_orient(system: &DrawingSystem, surface: WindowRef) -> i16 {
    i16::from(system.record(surface, "MSGrafOrient").top_down == 1)
}

/// The original's `wing_dib_pointer`: where a surface's pixels are, nowhere for no surface.
pub fn wing_dib_pointer(system: &DrawingSystem, surface: WindowRef) -> FarPointer {
    if surface == WindowRef::NONE {
        return FarPointer::NONE;
    }
    let bitmap = system.record(surface, "wing_dib_pointer").bitmap;
    system.bitmap_pixels(bitmap)
}

/// The original's `return_null`: nowhere, whichever surface it is asked about.
pub fn return_null(_surface: WindowRef) -> FarPointer {
    FarPointer::NONE
}

/// Where two areas overlap, as the system's `IntersectRect` gives it: an area of all
/// noughts where they do not.
pub fn intersect_rect(first: &Rect, second: &Rect) -> Rect {
    let overlap = Rect {
        left: first.left.max(second.left),
        top: first.top.max(second.top),
        right: first.right.min(second.right),
        bottom: first.bottom.min(second.bottom),
    };
    if overlap.is_empty() {
        Rect::default()
    } else {
        overlap
    }
}
