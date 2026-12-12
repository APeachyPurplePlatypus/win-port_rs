//! Cutting pictures out of a port: the rows of an area's pixels that are not the key colour,
//! packed into memory of the picture's own.

use colonization_rules::drawing::{Port, Sprite};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::screen_area::{Point, Rect};

use crate::library_fields::{rect_height_1068_96c8, rect_width_1068_96a9, report_error_1068_963d};
use crate::memory::{moved_by, msallocate_handle, msdispose_handle, mshlock, mshunlock, Memory};
use crate::ports::{
    grport_is_locked, grport_next_scan_line, grport_pixel_map, grport_prev_scan_line, mslock_graf,
    msunlock_graf,
};
use crate::sprite_loading::{sprite_lock, sprite_unlock};
use crate::surfaces::{intersect_rect, DrawingSystem};

const ROUTINE: &str = "Sprite_ExtractSprite";
/// The key that asks for the colour of the area's top left pixel.
pub const KEY_OF_THE_TOP_LEFT_PIXEL: i16 = -1;
/// The key that asks for every pixel of the area.
pub const NO_KEY: i16 = -2;
const LEFT_BEFORE_ANY_ROW: i16 = 10000;
const SCAN_TABLE_ROWS: i16 = 0x280;
const ROW_HEADER_BYTES: i32 = 4;
const END_MARK_BYTES: usize = 4;

/// The pixels of one row of the picture: where its first shown pixel is and how far from
/// the area's left, and how many pixels from there to its last shown one. A row with no
/// pixel shown has none.
#[derive(Clone, Copy, Default)]
struct ScannedRow {
    shown: Option<ShownPixels>,
}

#[derive(Clone, Copy)]
struct ShownPixels {
    first: FarPointer,
    start: i16,
    length: i16,
}

impl ScannedRow {
    fn start(&self) -> i16 {
        self.shown.map_or(0, |shown| shown.start)
    }

    fn length(&self) -> i16 {
        self.shown.map_or(0, |shown| shown.length)
    }
}

/// The way a scan goes from row to row.
#[derive(Clone, Copy)]
enum Toward {
    Below,
    Above,
}

/// What a scan of an area's rows reads: the port, the area's width and the key colour,
/// none where every pixel is shown.
struct Scan<'a> {
    system: &'a DrawingSystem,
    port: &'a Port,
    width: i16,
    key_color: Option<u8>,
}

impl Scan<'_> {
    fn is_shown(&self, pixel: FarPointer) -> bool {
        self.key_color != Some(self.system.memory.byte_at(pixel, ROUTINE))
    }

    fn step(&self, row: FarPointer, toward: Toward) -> FarPointer {
        match toward {
            Toward::Below => grport_next_scan_line(self.system, self.port, row),
            Toward::Above => grport_prev_scan_line(self.system, self.port, row),
        }
    }

    /// Of `row_count` rows from `row` on, the first with a pixel shown: how many rows on it
    /// is, and where it starts.
    fn first_shown_row(
        &self,
        mut row: FarPointer,
        row_count: i16,
        toward: Toward,
    ) -> Option<(i16, FarPointer)> {
        for rows_on in 0..row_count.max(0) {
            if self.first_shown_from_left(row).is_some() {
                return Some((rows_on, row));
            }
            row = self.step(row, toward);
        }
        None
    }

    /// The first pixel shown of a row, from its left: how far in it is, and where.
    fn first_shown_from_left(&self, row: FarPointer) -> Option<(i16, FarPointer)> {
        // BUG(1995) B99: the walk along a row moves a far pointer, which wraps inside its 64
        // kilobytes.
        (0..self.width.max(0))
            .map(|x| (x, moved_by(row, i32::from(x))))
            .find(|&(_, pixel)| self.is_shown(pixel))
    }

    /// How many pixels of a row are not shown after its last shown one.
    fn hidden_at_the_right(&self, row: FarPointer) -> Option<i16> {
        let last = moved_by(row, i32::from(self.width) - 1);
        (0..self.width.max(0)).find(|&x| self.is_shown(moved_by(last, -i32::from(x))))
    }

    fn scan_row(&self, row: FarPointer) -> ScannedRow {
        let Some((start, first)) = self.first_shown_from_left(row) else {
            return ScannedRow::default();
        };
        let hidden = self.hidden_at_the_right(row).unwrap_or_else(|| {
            panic!("`{ROUTINE}` finds a row's first shown pixel but not its last")
        });
        ScannedRow {
            shown: Some(ShownPixels {
                first,
                start,
                length: self.width - hidden - start,
            }),
        }
    }

    // BUG(1995) B100: the original keeps the rows in tables of 640, and writes past them for more.
    fn scan_rows(&self, mut row: FarPointer, row_count: i16) -> Vec<ScannedRow> {
        assert!(
            row_count <= SCAN_TABLE_ROWS,
            "`{ROUTINE}` scans {row_count} rows into tables of {SCAN_TABLE_ROWS}"
        );
        let mut rows = Vec::new();
        for _ in 0..row_count.max(0) {
            rows.push(self.scan_row(row));
            row = self.step(row, Toward::Below);
        }
        rows
    }
}

/// The original's `Sprite_ExtractSprite`: cuts the part of an area inside a port's clip out
/// of the port into a picture: the smallest area holding every pixel that is not the key
/// colour, each row of it packed as where its shown pixels start, how many there are and the
/// pixels. Gives the handle of the picture's new memory, which the picture is not given.
/// Where no pixel is shown the picture is left with no pixels, its memory kept, and nought
/// is given. A port that is not locked is locked for the cut only.
pub fn sprite_extract_sprite(
    system: &mut DrawingSystem,
    sprite: &mut Sprite,
    port: &mut Port,
    key: i16,
    source: &Rect,
) -> i16 {
    let area = intersect_rect(source, &port.clip);
    let was_locked = grport_is_locked(port) != 0;
    if !was_locked {
        report_error_1068_963d();
        mslock_graf(system, port);
    }
    let handle = cut_out(system, sprite, port, key, &area);
    if !was_locked {
        msunlock_graf(system, port);
    }
    handle
}

fn cut_out(
    system: &mut DrawingSystem,
    sprite: &mut Sprite,
    port: &Port,
    key: i16,
    area: &Rect,
) -> i16 {
    let width = area.right.wrapping_sub(area.left);
    let height = area.bottom.wrapping_sub(area.top);
    let top_row = grport_pixel_map(&system.memory, port, area.left, area.top);
    let key_color = match key {
        NO_KEY => None,
        KEY_OF_THE_TOP_LEFT_PIXEL => Some(system.memory.byte_at(top_row, ROUTINE)),
        colour => Some(colour as u8),
    };
    let scan = Scan {
        system,
        port,
        width,
        key_color,
    };
    let Some((top, first_row)) = scan.first_shown_row(top_row, height, Toward::Below) else {
        leave_with_no_pixels(sprite, area, key_color);
        return 0;
    };
    let bottom_row = grport_pixel_map(
        &system.memory,
        port,
        area.left,
        height.wrapping_add(area.top).wrapping_sub(1),
    );
    let (rows_up, _) = scan
        .first_shown_row(bottom_row, height, Toward::Above)
        .unwrap_or_else(|| panic!("`{ROUTINE}` finds no shown row from the bottom up"));
    let bottom = height - rows_up;
    let rows = scan.scan_rows(first_row, bottom - top);

    let left = rows
        .iter()
        .filter(|row| row.shown.is_some())
        .fold(LEFT_BEFORE_ANY_ROW, |left, row| left.min(row.start()));
    let right = rows
        .iter()
        .filter(|row| row.shown.is_some())
        .fold(0, |right, row| right.max(row.start() + row.length()));
    let handle = give_new_memory(&mut system.memory, sprite, packed_size(&rows));
    sprite.area = Rect {
        left,
        top,
        right,
        bottom,
    };
    describe_cut(sprite, area, key_color);
    pack_rows(&mut system.memory, handle, &rows);
    handle as i16
}

/// Lets go of the memory a picture holds, and gives the handle of new memory of `size`
/// bytes.
fn give_new_memory(memory: &mut Memory, sprite: &mut Sprite, size: i32) -> u16 {
    if sprite.pixels != FarPointer::NONE {
        sprite_unlock(sprite);
    }
    if sprite.handle != 0 {
        sprite.handle = msdispose_handle(memory, sprite.handle as u16) as i16;
    }
    msallocate_handle(memory, size as u32)
}

fn packed_size(rows: &[ScannedRow]) -> i32 {
    let row_bytes: i32 = rows
        .iter()
        .map(|row| ROW_HEADER_BYTES + i32::from(row.length()))
        .sum();
    row_bytes + END_MARK_BYTES as i32
}

/// The bounds of a cut, as large as the area cut from, its key colour and its hot spot.
fn describe_cut(sprite: &mut Sprite, area: &Rect, key_color: Option<u8>) {
    sprite.bounds = Rect {
        left: 0,
        top: 0,
        right: rect_width_1068_96a9(area),
        bottom: rect_height_1068_96c8(area),
    };
    sprite.key = key_color.unwrap_or(0);
    sprite.hot_spot = Point { x: 0, y: 0 };
}

fn leave_with_no_pixels(sprite: &mut Sprite, area: &Rect, key_color: Option<u8>) {
    sprite.area = Rect::default();
    describe_cut(sprite, area, key_color);
    sprite.pixels = FarPointer::NONE;
}

/// Writes each row into the memory with a handle as the game's pictures keep them, through
/// a far pointer, then the mark that ends them.
fn pack_rows(memory: &mut Memory, handle: u16, rows: &[ScannedRow]) {
    let mut packed = mshlock(memory, handle);
    let mut write = |memory: &mut Memory, byte: u8| {
        memory.set_byte(packed, byte, ROUTINE);
        packed = moved_by(packed, 1);
    };
    for row in rows {
        for byte in row
            .start()
            .to_le_bytes()
            .into_iter()
            .chain(row.length().to_le_bytes())
        {
            write(memory, byte);
        }
        if let Some(shown) = row.shown {
            let mut pixel = shown.first;
            for _ in 0..shown.length {
                let byte = memory.byte_at(pixel, ROUTINE);
                write(memory, byte);
                pixel = moved_by(pixel, 1);
            }
        }
    }
    for _ in 0..END_MARK_BYTES {
        write(memory, 0);
    }
    mshunlock(handle);
}

/// The original's `Sprite_Extract`: cuts a picture `width` wide and `height` high at `x`
/// and `y` out of a port, keyed on its top left pixel, and holds its memory.
pub fn sprite_extract(
    system: &mut DrawingSystem,
    sprite: &mut Sprite,
    port: &mut Port,
    place: (i16, i16),
    size: (i16, i16),
) {
    let area = area_at(place, size);
    sprite.handle = sprite_extract_sprite(system, sprite, port, KEY_OF_THE_TOP_LEFT_PIXEL, &area);
    sprite_lock(&system.memory, sprite);
}

/// The original's `Sprite_Extract_key_rect`: cuts a picture of an area out of a port,
/// keyed on `transparent`, and holds its memory.
pub fn sprite_extract_key_rect(
    system: &mut DrawingSystem,
    sprite: &mut Sprite,
    port: &mut Port,
    transparent: u8,
    area: &Rect,
) {
    sprite.handle = sprite_extract_sprite(system, sprite, port, i16::from(transparent), area);
    sprite_lock(&system.memory, sprite);
}

/// The original's `Sprite_Extract_mask`: as [`sprite_extract`], keyed on `transparent`.
pub fn sprite_extract_mask(
    system: &mut DrawingSystem,
    sprite: &mut Sprite,
    port: &mut Port,
    transparent: u8,
    place: (i16, i16),
    size: (i16, i16),
) {
    let area = area_at(place, size);
    sprite_extract_key_rect(system, sprite, port, transparent, &area);
}

fn area_at((x, y): (i16, i16), (width, height): (i16, i16)) -> Rect {
    Rect {
        left: x,
        top: y,
        right: x.wrapping_add(width),
        bottom: y.wrapping_add(height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfaces::GrafRec;

    #[test]
    #[should_panic(expected = "`Sprite_ExtractSprite` scans 700 rows into tables of 640")]
    fn a_cut_of_more_rows_than_its_tables_hold_stops_the_port() {
        const HEIGHT: i16 = 700;
        let mut system = DrawingSystem::default();
        let bitmap = system.create_bitmap(HEIGHT as usize);
        let window = system.keep_record(GrafRec {
            bitmap,
            top_down: 1,
            ..GrafRec::default()
        });
        let all_of_it = Rect {
            left: 0,
            top: 0,
            right: 1,
            bottom: HEIGHT,
        };
        let mut port = Port {
            width: 1,
            height: HEIGHT,
            row_bytes: 1,
            clip: all_of_it,
            bounds: all_of_it,
            window,
            ..Port::default()
        };
        let mut sprite = Sprite::EMPTY;
        sprite_extract_sprite(&mut system, &mut sprite, &mut port, NO_KEY, &all_of_it);
    }
}
