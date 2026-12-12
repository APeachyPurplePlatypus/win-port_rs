//! The surfaces the system gives the drawing library's ports: the original's WinG bitmaps,
//! and the record `MSInitGraf` keeps for each.

use std::collections::HashMap;

use colonization_rules::far_pointer::FarPointer;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::WindowRef;

use crate::color_tables::{PaletteEntry, Rgb, COLOUR_COUNT};
use crate::memory::{
    hmemcpy, msallocate_handle, msdispose_handle, mshlock, mshunlock, report_error_1070_dc82,
    Memory,
};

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

/// The bytes `MSInitGraf` asks for to keep a surface's record in.
const RECORD_BYTES: u32 = 0x12;
/// The orientations the game can ask its surfaces to have, as `set_wing_orientation` is
/// given them; any other follows what WinG recommends.
const ORIENTATION_TOP_DOWN: i16 = 1;
const ORIENTATION_BOTTOM_UP: i16 = -1;
/// The bitmap a device context holds when it is made, which selecting another gives back.
pub const DEVICE_CONTEXT_BITMAP: u16 = 0x77;

/// What the system keeps for the drawing library: its memory, its bitmaps, and the records
/// of the ports' surfaces.
#[derive(Debug, Default)]
pub struct DrawingSystem {
    pub memory: Memory,
    /// The pixels of each bitmap, by the bitmap's handle; none for one deleted.
    bitmaps: Vec<FarPointer>,
    /// The surface records, by the 32 bits of the far pointer a port keeps to each.
    records: HashMap<u32, GrafRec>,
    /// How many device contexts the system has made.
    device_contexts_made: u16,
    /// How many surface records were kept outside the memory the library manages.
    records_kept_apart: u32,
    /// Whether WinG recommends bitmaps whose last row is first in memory; the port's own
    /// system recommends the other way, as the original expected.
    pub recommends_bottom_up: bool,
    /// The orientation the game asks its surfaces to have: the original's
    /// `g_wing_orientation`.
    pub wing_orientation: i16,
    /// Whether the warning that WinG recommends bottom-up surfaces was given: the original's
    /// `g_wing_warned`.
    pub wing_warned: i16,
    /// The colours of each of the system's palettes, by the palette's handle.
    palettes: HashMap<u16, [PaletteEntry; COLOUR_COUNT]>,
    /// The colours of each surface's bitmap, by the surface's device context.
    bitmap_colours: HashMap<u16, [Rgb; COLOUR_COUNT]>,
    /// How many colours the system keeps for itself at each end of a palette: the
    /// original's `g_reserved_count`.
    pub reserved_colour_count: i16,
    /// 1 where the screen shows its colours through a palette: the original's
    /// `g_palette_mode`.
    pub palette_mode: i16,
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

    /// Lets go of a bitmap and its pixels.
    fn delete_bitmap(&mut self, bitmap: u16) {
        let pixels = self.bitmap_pixels(bitmap);
        if pixels == FarPointer::NONE {
            return;
        }
        self.memory.free(pixels, "DeleteObject");
        self.bitmaps[usize::from(bitmap) - 1] = FarPointer::NONE;
    }

    /// The system's `SetPaletteEntries`: sets colours of a palette from `start` on.
    pub fn set_palette_entries(&mut self, palette: u16, start: i16, entries: &[PaletteEntry]) {
        let places = colour_places("SetPaletteEntries", start, entries.len());
        let colours = self
            .palettes
            .entry(palette)
            .or_insert([PaletteEntry::default(); COLOUR_COUNT]);
        colours[places].copy_from_slice(entries);
    }

    /// The colours of a palette, where any were set.
    pub fn palette_entries(&self, palette: u16) -> Option<&[PaletteEntry; COLOUR_COUNT]> {
        self.palettes.get(&palette)
    }

    /// WinG's `WinGSetDIBColorTable`: sets colours of the bitmap of a surface's device
    /// context from `start` on.
    pub fn set_bitmap_colours(&mut self, device_context: u16, start: i16, colours: &[Rgb]) {
        let places = colour_places("WinGSetDIBColorTable", start, colours.len());
        let table = self
            .bitmap_colours
            .entry(device_context)
            .or_insert([Rgb::default(); COLOUR_COUNT]);
        table[places].copy_from_slice(colours);
    }

    /// The colours of the bitmap of a surface's device context, where any were set.
    pub fn bitmap_colours(&self, device_context: u16) -> Option<&[Rgb; COLOUR_COUNT]> {
        self.bitmap_colours.get(&device_context)
    }

    /// Makes a device context and gives its handle, which is never nought.
    fn create_device_context(&mut self) -> u16 {
        self.device_contexts_made += 1;
        self.device_contexts_made
    }

    /// Keeps a surface record in the memory at `place`, and gives the far pointer a port
    /// keeps to it.
    fn keep_record_at(&mut self, place: FarPointer, record: GrafRec) -> WindowRef {
        self.records.insert(place.0, record);
        WindowRef(place.0)
    }

    /// Keeps a surface record and gives the far pointer a port keeps to it.
    pub fn keep_record(&mut self, record: GrafRec) -> WindowRef {
        let place = FIRST_RECORD_PLACE + RECORD_PLACE_STEP * self.records_kept_apart;
        self.records_kept_apart += 1;
        self.keep_record_at(FarPointer(place), record)
    }

    /// How many surfaces the system keeps records of.
    pub fn surface_count(&self) -> usize {
        self.records.len()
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

/// The original's `wing_dib_flip`: turns a surface's pixels upside down, swapping its top
/// and bottom rows through a row of scratch memory and walking inward.
pub fn wing_dib_flip(system: &mut DrawingSystem, surface: WindowRef) {
    const ROUTINE: &str = "wing_dib_flip";
    let record = *system.record(surface, ROUTINE);
    let row_bytes = i32::from(record.stride);
    let pixels = wing_dib_pointer(system, surface);
    let memory = &mut system.memory;
    let scratch_handle = msallocate_handle(memory, u32::from(record.stride as u16));
    let scratch = mshlock(memory, scratch_handle);
    let last_row_start = row_bytes * i32::from(record.height.wrapping_sub(1));
    let mut top = pixels;
    let mut bottom = memory.huge_moved_by(pixels, last_row_start, ROUTINE);
    for _ in 0..record.height / 2 {
        hmemcpy(memory, scratch, bottom, row_bytes, ROUTINE);
        hmemcpy(memory, bottom, top, row_bytes, ROUTINE);
        hmemcpy(memory, top, scratch, row_bytes, ROUTINE);
        top = memory.huge_moved_by(top, row_bytes, ROUTINE);
        bottom = memory.huge_moved_by(bottom, -row_bytes, ROUTINE);
    }
    msdispose_handle(memory, scratch_handle);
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

/// The places of `count` colours of a table of 256 from `start` on.
fn colour_places(call: &str, start: i16, count: usize) -> std::ops::Range<usize> {
    let first = usize::try_from(start).ok();
    let places = first.map(|first| first..first + count);
    places
        .filter(|places| places.end <= COLOUR_COUNT)
        .unwrap_or_else(|| panic!("`{call}` sets {count} colours from {start}, outside 256"))
}

/// The original's `round_up_4`: a number rounded up to a multiple of four.
pub fn round_up_4(number: i16) -> i16 {
    number.wrapping_add(3) / 4 * 4
}

/// The original's `set_wing_orientation`: the orientation the game's surfaces are made with
/// from now on: 1 top-down, -1 bottom-up, any other as WinG recommends.
pub fn set_wing_orientation(system: &mut DrawingSystem, orientation: i16) {
    system.wing_orientation = orientation;
}

/// The original's `MSInitGraf`: makes a surface of an area's size, its rows padded to a
/// multiple of four bytes, and keeps its record in memory of its own. An area without
/// width or height has no surface.
pub fn msinit_graf(system: &mut DrawingSystem, area: &Rect) -> WindowRef {
    let width = area.right.wrapping_sub(area.left);
    let height = area.bottom.wrapping_sub(area.top);
    if width <= 0 || height <= 0 {
        return WindowRef::NONE;
    }
    let device_context = system.create_device_context();
    let stride = round_up_4(width);
    if system.recommends_bottom_up {
        if system.wing_warned == 0 {
            report_error_1070_dc82();
        }
        system.wing_warned = 1;
    }
    let is_top_down = match system.wing_orientation {
        ORIENTATION_TOP_DOWN => true,
        ORIENTATION_BOTTOM_UP => false,
        _ => !system.recommends_bottom_up,
    };
    let row_bytes = usize::try_from(stride)
        .unwrap_or_else(|_| panic!("`MSInitGraf` makes a surface {width} pixels wide"));
    let bitmap = system.create_bitmap(row_bytes * height as usize);
    let handle = msallocate_handle(&mut system.memory, RECORD_BYTES);
    let place = mshlock(&system.memory, handle);
    let record = GrafRec {
        handle,
        device_context,
        selected_object: 0,
        bitmap,
        previous_object: DEVICE_CONTEXT_BITMAP,
        top_down: i16::from(is_top_down),
        width,
        height,
        stride,
    };
    system.keep_record_at(place, record)
}

/// The original's `dispose_wing_surface`: lets go of a surface: its bitmap, its device
/// context and the memory its record is kept in. Gives no surface, for the port to keep.
pub fn dispose_wing_surface(system: &mut DrawingSystem, surface: WindowRef) -> WindowRef {
    if surface == WindowRef::NONE {
        return WindowRef::NONE;
    }
    let record = *system.record(surface, "dispose_wing_surface");
    if record.device_context != 0 {
        system.delete_bitmap(record.bitmap);
    }
    mshunlock(record.handle);
    msdispose_handle(&mut system.memory, record.handle);
    system.records.remove(&surface.0);
    WindowRef::NONE
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE_ROW_BYTES: i16 = 640;
    const TALL_HEIGHT: i16 = 200;
    /// The row of a 640-pixel surface that starts 256 bytes before the 64 kilobytes' end.
    const ROW_ACROSS_THE_TILES: i16 = 102;

    fn row_bytes(system: &DrawingSystem, surface: WindowRef, row: i16) -> Vec<u8> {
        let start = i32::from(row) * i32::from(WIDE_ROW_BYTES);
        let pixels = wing_dib_pointer(system, surface);
        let place = system.memory.huge_moved_by(pixels, start, "test");
        system.memory.bytes(place, "test")[..WIDE_ROW_BYTES as usize].to_vec()
    }

    #[test]
    fn a_flip_moves_rows_across_a_surfaces_64_kilobytes() {
        let mut system = DrawingSystem::default();
        let surface = msinit_graf(
            &mut system,
            &Rect {
                left: 0,
                top: 0,
                right: WIDE_ROW_BYTES,
                bottom: TALL_HEIGHT,
            },
        );
        let pixels = wing_dib_pointer(&system, surface);
        let pixel_count = WIDE_ROW_BYTES as usize * TALL_HEIGHT as usize;
        let marked: Vec<u8> = (0..pixel_count).map(|place| (place % 251) as u8).collect();
        system.memory.bytes_mut(pixels, "test")[..pixel_count].copy_from_slice(&marked);
        let across_before = row_bytes(&system, surface, ROW_ACROSS_THE_TILES);
        let mirror_row = TALL_HEIGHT - 1 - ROW_ACROSS_THE_TILES;
        let mirror_before = row_bytes(&system, surface, mirror_row);

        wing_dib_flip(&mut system, surface);

        assert_eq!(row_bytes(&system, surface, mirror_row), across_before);
        assert_eq!(
            row_bytes(&system, surface, ROW_ACROSS_THE_TILES),
            mirror_before
        );
    }
}
