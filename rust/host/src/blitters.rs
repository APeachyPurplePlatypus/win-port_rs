//! The original's blitters: the routines at the bottom of the drawing library that fill,
//! copy and draw pixels in a bitmap.
//!
//! A bitmap is one byte a pixel. Its rows are `stride` bytes apart: a positive stride puts
//! the first row first in memory, any other puts it last, as a bottom-up bitmap of the
//! system's does. The original works over 32-bit pointers and 16-bit counts; where it would
//! reach outside a bitmap, the port stops and names the routine (rule 5).

/// The bitmap a copy reads and the one it writes, which may be the same bitmap.
pub enum CopyBitmaps<'a> {
    Apart { from: &'a [u8], onto: &'a mut [u8] },
    Same(&'a mut [u8]),
}

impl CopyBitmaps<'_> {
    fn read(&self, at: i64) -> u8 {
        match self {
            CopyBitmaps::Apart { from, .. } => byte_at(from, at, COPY_BITS),
            CopyBitmaps::Same(bitmap) => byte_at(bitmap, at, COPY_BITS),
        }
    }

    fn write(&mut self, at: i64, pixel: u8) {
        match self {
            CopyBitmaps::Apart { onto, .. } => *byte_mut(onto, at, COPY_BITS) = pixel,
            CopyBitmaps::Same(bitmap) => *byte_mut(bitmap, at, COPY_BITS) = pixel,
        }
    }
}

/// A bitmap's shape as the blitters are told it: how far apart its rows are and how many
/// rows it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitmapShape {
    pub stride: i16,
    pub height: i16,
}

impl BitmapShape {
    /// How far from the bitmap's start the pixel at `x` across and `y` down is, as the
    /// original's 32-bit arithmetic gives it.
    fn pixel_offset(self, x: i16, y: i16) -> i64 {
        let (row, row_bytes) = if self.stride > 0 {
            (y as u16, u32::from(self.stride as u16))
        } else {
            let row_from_the_last = (self.height as u16).wrapping_sub(1).wrapping_sub(y as u16);
            (row_from_the_last, u32::from(self.stride.unsigned_abs()))
        };
        let offset = u32::from(row)
            .wrapping_mul(row_bytes)
            .wrapping_add(u32::from(x as u16));
        i64::from(offset)
    }
}

/// An area of a bitmap: where it starts, across then down, and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
}

/// A picture to draw, and how the drawing library has scaled and clipped it.
///
/// A picture's pixels are kept row by row, each row a 16-bit column it starts at, a 16-bit
/// count of pixels, and the pixels. The scale map gives, for each place of the drawn
/// picture, across or down, the place of the picture it shows.
#[derive(Clone, Copy, Debug)]
pub struct SpriteBlit<'a> {
    pub sprite_rows: &'a [u8],
    pub scale_map: &'a [i16],
    /// The colour of the picture's pixels that are not drawn.
    pub key: u8,
    /// Where the picture's first drawn pixel goes on the bitmap.
    pub x: i16,
    pub y: i16,
    pub bitmap: BitmapShape,
    /// How many columns and rows of the drawn picture are drawn.
    pub columns: i16,
    pub rows: i16,
    /// How far the clip moved the first drawn pixel across and down.
    pub clipped_left: i16,
    pub clipped_top: i16,
    /// The number of the picture's first kept row: how far its area is inset from its
    /// bounds.
    pub first_row: i16,
    /// How far the area is inset from the bounds once scaled, across and down.
    pub scaled_inset_left: i16,
    pub scaled_inset_top: i16,
}

/// One pass of a wipe: some rows of a shuffled order, each brought over from one bitmap to
/// another at a column's own random shift.
#[derive(Clone, Copy, Debug)]
pub struct WipeRows<'a> {
    /// The shuffled rows as 16-bit numbers, then the columns' shifts, as one block.
    pub order: &'a [u8],
    /// Where each row of the two bitmaps starts.
    pub from_rows: &'a [i32],
    pub onto_rows: &'a [i32],
    /// The place in the shuffled order this pass starts at.
    pub first_row: i16,
    pub width: i16,
    pub height: i16,
    /// How many rows of the shuffled order this pass brings over.
    pub rows_this_pass: i16,
    pub from_left: i16,
    pub from_top: i16,
    pub x: i16,
    pub y: i16,
    /// The colour that is not brought over; none where it is negative.
    pub key: i16,
}

const FILL_RECT: &str = "asm_fill_rect";
const COPY_BITS: &str = "asm_copy_bits";
const DRAW_SPRITE: &str = "asm_draw_sprite";
const DRAW_MONO_SPRITE: &str = "asm_draw_mono_sprite";
const WIPE_ROWS: &str = "asm_wipe_rows";

/// The bytes of a row header of a picture: its starting column and its count.
const SPRITE_ROW_HEADER_BYTES: i64 = 4;

/// The original's `asm_fill_rect`: fills an area of a bitmap with one colour.
pub fn asm_fill_rect(bitmap: &mut [u8], shape: BitmapShape, area: Area, color: u8) {
    let mut at = shape.pixel_offset(area.x, area.y);
    let row_gap = fill_row_gap(shape.stride, area.width);
    for _ in 0..passes_counting_to_nought(area.height) {
        for _ in 0..passes_counting_to_nought(area.width) {
            *byte_mut(bitmap, at, FILL_RECT) = color;
            at += 1;
        }
        at += row_gap;
    }
}

/// How far the fill moves from the end of one row to the start of the next: the stride
/// less the width, worked out in the lower 16 bits of the sign-extended stride only, so that
/// a borrow never reaches the upper half.
fn fill_row_gap(stride: i16, width: i16) -> i64 {
    let extended_stride = i32::from(stride) as u32;
    let lower_half = (extended_stride as u16).wrapping_sub(width as u16);
    let gap = (extended_stride & 0xffff_0000) | u32::from(lower_half);
    i64::from(gap as i32)
}

/// The original's `asm_copy_bits`: copies an area of one bitmap onto another, or onto
/// itself, pixel by pixel from the area's first row and first column on.
pub fn asm_copy_bits(
    bitmaps: &mut CopyBitmaps,
    from: BitmapShape,
    onto: BitmapShape,
    from_area: Area,
    onto_x: i16,
    onto_y: i16,
) {
    let mut from_at = from.pixel_offset(from_area.x, from_area.y);
    let mut onto_at = onto.pixel_offset(onto_x, onto_y);
    let width = i64::from(from_area.width as u16);
    for _ in 0..passes_counting_to_nought(from_area.height) {
        for _ in 0..passes_counting_to_nought(from_area.width) {
            let pixel = bitmaps.read(from_at);
            bitmaps.write(onto_at, pixel);
            from_at += 1;
            onto_at += 1;
        }
        from_at += i64::from(from.stride) - width;
        onto_at += i64::from(onto.stride) - width;
    }
}

/// The original's `asm_draw_sprite`: draws a scaled and clipped picture on a bitmap, leaving
/// out the pixels of its key colour.
pub fn asm_draw_sprite(blit: &SpriteBlit, bitmap: &mut [u8]) {
    draw_through_scale_map(blit, bitmap, None, DRAW_SPRITE);
}

/// The original's `asm_draw_mono_sprite`: draws the shape of a scaled and clipped picture on
/// a bitmap, every pixel it draws in `ink`.
pub fn asm_draw_mono_sprite(blit: &SpriteBlit, bitmap: &mut [u8], ink: u8) {
    draw_through_scale_map(blit, bitmap, Some(ink), DRAW_MONO_SPRITE);
}

fn draw_through_scale_map(blit: &SpriteBlit, bitmap: &mut [u8], ink: Option<u8>, routine: &str) {
    let mut row_pixels_at = SPRITE_ROW_HEADER_BYTES;
    let mut row_number = blit.first_row;
    let mut drawn_row_at = blit.bitmap.pixel_offset(blit.x, blit.y);
    let first_row_map_at = i64::from(blit.clipped_top.wrapping_add(blit.scaled_inset_top) as u16);
    let last_row_map_at = first_row_map_at + i64::from(passes_while_positive(blit.rows));
    for row_map_at in first_row_map_at..last_row_map_at {
        let shown_row = map_entry(blit.scale_map, row_map_at, routine);
        while row_number < shown_row {
            let pixel_count = word_at(blit.sprite_rows, row_pixels_at - 2, routine);
            row_pixels_at += i64::from(pixel_count) + SPRITE_ROW_HEADER_BYTES;
            row_number = row_number.wrapping_add(1);
        }
        let row = SpriteRow {
            starting_column: word_at(blit.sprite_rows, row_pixels_at - 4, routine),
            pixel_count: word_at(blit.sprite_rows, row_pixels_at - 2, routine),
            pixels_at: row_pixels_at,
        };
        if row.pixel_count != 0 {
            draw_sprite_row(blit, &row, bitmap, drawn_row_at, ink, routine);
        }
        drawn_row_at += i64::from(blit.bitmap.stride);
    }
}

struct SpriteRow {
    starting_column: u16,
    pixel_count: u16,
    pixels_at: i64,
}

fn draw_sprite_row(
    blit: &SpriteBlit,
    row: &SpriteRow,
    bitmap: &mut [u8],
    drawn_row_at: i64,
    ink: Option<u8>,
    routine: &str,
) {
    let mut column_map_at =
        i64::from(blit.clipped_left.wrapping_add(blit.scaled_inset_left) as u16);
    let mut drawn_at = drawn_row_at;
    let mut columns_left = blit.columns;
    let starting_column = row.starting_column as i16;
    while starting_column > map_entry(blit.scale_map, column_map_at, routine) {
        column_map_at += 1;
        drawn_at += 1;
        columns_left = columns_left.wrapping_sub(1);
    }
    for _ in 0..columns_left {
        let shown_column = map_entry(blit.scale_map, column_map_at, routine);
        let place_in_row = shown_column.wrapping_sub(starting_column);
        if place_in_row >= row.pixel_count as i16 {
            return;
        }
        let pixel_at = row.pixels_at + i64::from(place_in_row as u16);
        let pixel = byte_at(blit.sprite_rows, pixel_at, routine);
        if pixel != blit.key {
            *byte_mut(bitmap, drawn_at, routine) = ink.unwrap_or(pixel);
        }
        column_map_at += 1;
        drawn_at += 1;
    }
}

/// The original's `asm_wipe_rows`: brings one pass of a wipe from one bitmap onto another.
pub fn asm_wipe_rows(wipe: &WipeRows, from: &[u8], onto: &mut [u8]) {
    let height = wipe.height as u16;
    if height == 0 {
        panic!("`{WIPE_ROWS}` divides by a height of nought");
    }
    for pass in 0..passes_while_positive(wipe.rows_this_pass) {
        let place_in_order = (pass as u16).wrapping_add(wipe.first_row as u16);
        let shuffled_row = word_at(
            wipe.order,
            i64::from(place_in_order.wrapping_mul(2)),
            WIPE_ROWS,
        );
        for column in 0..passes_while_positive(wipe.width) {
            let column = column as u16;
            // BUG(1995) B97: the shifts are read `height` bytes into the order, not `height`
            // 16-bit numbers in, where the routine that fills the order puts them.
            let shift_at = height.wrapping_add(column.wrapping_mul(2));
            let shift = word_at(wipe.order, i64::from(shift_at), WIPE_ROWS);
            let row = shuffled_row.wrapping_add(shift) % height;
            let from_at = row_start(wipe.from_rows, row.wrapping_add(wipe.from_top as u16))
                .wrapping_add(u32::from(wipe.from_left as u16))
                .wrapping_add(u32::from(column));
            let pixel = byte_at(from, i64::from(from_at), WIPE_ROWS);
            if wipe.key < 0 || pixel != wipe.key as u8 {
                let onto_at = row_start(wipe.onto_rows, row.wrapping_add(wipe.y as u16))
                    .wrapping_add(u32::from(wipe.x as u16))
                    .wrapping_add(u32::from(column));
                *byte_mut(onto, i64::from(onto_at), WIPE_ROWS) = pixel;
            }
        }
    }
}

fn row_start(row_starts: &[i32], row: u16) -> u32 {
    let start = row_starts.get(usize::from(row)).unwrap_or_else(|| {
        panic!(
            "`{WIPE_ROWS}` reads the start of row {row} of a table of {} rows",
            row_starts.len()
        )
    });
    *start as u32
}

/// How many times a loop of the original's runs that counts a 16-bit number down and stops
/// at nought, testing after each pass: a count of nought runs it 65536 times.
fn passes_counting_to_nought(count: i16) -> u32 {
    match count as u16 {
        0 => 1 << 16,
        count => u32::from(count),
    }
}

/// How many times a loop of the original's runs that counts a 16-bit number down and goes
/// on while it is above nought as a signed number, testing after each pass: each count from
/// one to 0x8000 runs that many times, and any other once.
fn passes_while_positive(count: i16) -> u32 {
    match count as u16 {
        count @ 1..=0x8000 => u32::from(count),
        _ => 1,
    }
}

fn byte_at(bytes: &[u8], at: i64, routine: &str) -> u8 {
    usize::try_from(at)
        .ok()
        .and_then(|at| bytes.get(at))
        .copied()
        .unwrap_or_else(|| outside(routine, at, bytes.len()))
}

fn byte_mut<'a>(bytes: &'a mut [u8], at: i64, routine: &str) -> &'a mut u8 {
    let length = bytes.len();
    usize::try_from(at)
        .ok()
        .and_then(|at| bytes.get_mut(at))
        .unwrap_or_else(|| outside(routine, at, length))
}

fn word_at(bytes: &[u8], at: i64, routine: &str) -> u16 {
    u16::from_le_bytes([byte_at(bytes, at, routine), byte_at(bytes, at + 1, routine)])
}

fn map_entry(scale_map: &[i16], at: i64, routine: &str) -> i16 {
    usize::try_from(at)
        .ok()
        .and_then(|at| scale_map.get(at))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "`{routine}` reads entry {at} of a scale map of {} entries",
                scale_map.len()
            )
        })
}

fn outside(routine: &str, at: i64, length: usize) -> ! {
    panic!("`{routine}` reaches byte {at} of a block of {length} bytes")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOP_DOWN: BitmapShape = BitmapShape {
        stride: 4,
        height: 2,
    };

    #[test]
    #[should_panic(expected = "`asm_fill_rect` reaches byte")]
    fn a_fill_wider_than_the_stride_leaves_the_bitmap() {
        let mut bitmap = [0u8; 8];
        let area = Area {
            x: 0,
            y: 0,
            width: 6,
            height: 2,
        };
        asm_fill_rect(&mut bitmap, TOP_DOWN, area, 1);
    }

    #[test]
    #[should_panic(expected = "`asm_fill_rect` reaches byte")]
    fn a_fill_of_no_width_runs_65536_times() {
        let mut bitmap = [0u8; 8];
        let area = Area {
            x: 0,
            y: 0,
            width: 0,
            height: 1,
        };
        asm_fill_rect(&mut bitmap, TOP_DOWN, area, 1);
    }

    #[test]
    #[should_panic(expected = "`asm_wipe_rows` divides by a height of nought")]
    fn a_wipe_of_no_height_stops() {
        let wipe = WipeRows {
            order: &[0; 4],
            from_rows: &[0],
            onto_rows: &[0],
            first_row: 0,
            width: 1,
            height: 0,
            rows_this_pass: 1,
            from_left: 0,
            from_top: 0,
            x: 0,
            y: 0,
            key: -1,
        };
        asm_wipe_rows(&wipe, &[0], &mut [0]);
    }

    #[test]
    fn the_original_loops_run_as_their_16_bit_counts_say() {
        assert_eq!(passes_counting_to_nought(0), 65536);
        assert_eq!(passes_counting_to_nought(-1), 65535);
        assert_eq!(passes_while_positive(0), 1);
        assert_eq!(passes_while_positive(i16::MIN), 0x8000);
        assert_eq!(passes_while_positive(i16::MIN + 1), 1);
    }
}
