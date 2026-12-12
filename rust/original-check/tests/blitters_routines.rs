//! The blitters give the same bitmaps as the original's.
//!
//! Every case runs over a bitmap of 32 pixels by 24 or 21 rows, top-down and bottom-up, its
//! rows packed or padded. Counts of nought, which run a blitter's loop 65536 times, and areas
//! that reach past the bitmap are left out: the original writes outside its bitmap there,
//! and the port stops, as the host crate's own tests show.

use colonization_host::blitters::{
    asm_copy_bits, asm_draw_mono_sprite, asm_draw_sprite, asm_fill_rect, asm_wipe_rows, Area,
    BitmapShape, CopyBitmaps, SpriteBlit, WipeRows,
};
use original_check::{assert_drawing_matches_original, pattern_byte};

const BITMAP_BYTES: usize = 768;
const BITMAP_WIDTH: i16 = 32;
const SPRITE_BYTES: usize = 512;
const SCALE_MAP_ENTRIES: usize = 128;
const ORDER_BYTES: usize = 256;
const ROW_TABLE_ENTRIES: usize = 32;

const SHAPES: [BitmapShape; 4] = [
    BitmapShape {
        stride: 32,
        height: 24,
    },
    BitmapShape {
        stride: -32,
        height: 24,
    },
    BitmapShape {
        stride: 36,
        height: 21,
    },
    BitmapShape {
        stride: -36,
        height: 21,
    },
];

fn patterned<const BYTE_COUNT: usize>(salt: usize) -> [u8; BYTE_COUNT] {
    std::array::from_fn(|position| pattern_byte(position, salt))
}

fn push_words(bytes: &mut Vec<u8>, words: &[i16]) {
    for word in words {
        bytes.extend(word.to_le_bytes());
    }
}

/// Areas of a bitmap of `height` rows, from one pixel to the whole of it.
fn areas_within(height: i16) -> Vec<Area> {
    let mut areas = Vec::new();
    for x in [0, 1, 13, 31] {
        for y in [0, 1, 7, height - 1] {
            for width in [1, 2, 7, BITMAP_WIDTH - x] {
                for area_height in [1, 3, height - y] {
                    if x + width <= BITMAP_WIDTH && y + area_height <= height {
                        areas.push(Area {
                            x,
                            y,
                            width,
                            height: area_height,
                        });
                    }
                }
            }
        }
    }
    areas
}

#[test]
fn asm_fill_rect_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (shape_number, shape) in SHAPES.into_iter().enumerate() {
        for (area_number, area) in areas_within(shape.height).into_iter().enumerate() {
            let mut bitmap: [u8; BITMAP_BYTES] = patterned(shape_number);
            let color = pattern_byte(area_number, 3);
            oracle_input.extend(bitmap);
            push_words(
                &mut oracle_input,
                &[
                    i16::from(color),
                    area.x,
                    area.y,
                    area.width,
                    area.height,
                    shape.stride,
                    shape.height,
                ],
            );
            asm_fill_rect(&mut bitmap, shape, area, color);
            ported_results.extend(bitmap);
        }
    }
    assert_drawing_matches_original("asm_fill_rect", &oracle_input, &ported_results);
}

struct CopyCase {
    from: BitmapShape,
    onto: BitmapShape,
    from_area: Area,
    onto_x: i16,
    onto_y: i16,
    within_one_bitmap: bool,
}

fn copy_cases() -> Vec<CopyCase> {
    let mut cases = Vec::new();
    for from in SHAPES {
        for onto in SHAPES {
            let height = from.height.min(onto.height);
            for from_area in areas_within(height) {
                let places = [
                    (0, 0),
                    (BITMAP_WIDTH - from_area.width, 2),
                    (from_area.x + 1, from_area.y),
                    (from_area.x + 3, from_area.y),
                ];
                for (onto_x, onto_y) in places {
                    if onto_x + from_area.width > BITMAP_WIDTH || onto_y + from_area.height > height
                    {
                        continue;
                    }
                    for within_one_bitmap in [false, true] {
                        if within_one_bitmap && from != onto {
                            continue;
                        }
                        cases.push(CopyCase {
                            from,
                            onto,
                            from_area,
                            onto_x,
                            onto_y,
                            within_one_bitmap,
                        });
                    }
                }
            }
        }
    }
    cases
}

/// Copies within one bitmap overlap in both directions, so a forward copy that reads what it
/// has just written shows.
#[test]
fn asm_copy_bits_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (case_number, case) in copy_cases().into_iter().enumerate() {
        let from: [u8; BITMAP_BYTES] = patterned(case_number);
        let mut onto: [u8; BITMAP_BYTES] = patterned(case_number + 1);
        oracle_input.extend(from);
        oracle_input.extend(onto);
        push_words(
            &mut oracle_input,
            &[
                i16::from(case.within_one_bitmap),
                case.from_area.x,
                case.from_area.y,
                case.onto_x,
                case.onto_y,
                case.from_area.width,
                case.from_area.height,
                case.from.height,
                case.onto.height,
                case.from.stride,
                case.onto.stride,
            ],
        );
        let mut bitmaps = if case.within_one_bitmap {
            CopyBitmaps::Same(&mut onto)
        } else {
            CopyBitmaps::Apart {
                from: &from,
                onto: &mut onto,
            }
        };
        asm_copy_bits(
            &mut bitmaps,
            case.from,
            case.onto,
            case.from_area,
            case.onto_x,
            case.onto_y,
        );
        ported_results.extend(onto);
    }
    assert_drawing_matches_original("asm_copy_bits", &oracle_input, &ported_results);
}

const SPRITE_ROW_COUNT: i16 = 12;
const SPRITE_KEY: u8 = 0x31;

/// A picture of twelve rows, each starting at one of the first three columns, some of them
/// empty, with pixels of the key colour among the others.
fn sprite_rows() -> [u8; SPRITE_BYTES] {
    let mut rows = Vec::new();
    for row in 0..SPRITE_ROW_COUNT as usize {
        let starting_column = (row % 3) as i16;
        let pixel_count = [0, 5, 8, 3, 6, 1][row % 6];
        push_words(&mut rows, &[starting_column, pixel_count]);
        for column in 0..pixel_count as usize {
            let pixel = if (row + column) % 4 == 0 {
                SPRITE_KEY
            } else {
                pattern_byte(row * 16 + column, 9)
            };
            rows.push(pixel);
        }
    }
    let mut bytes: [u8; SPRITE_BYTES] = patterned(11);
    bytes[..rows.len()].copy_from_slice(&rows);
    bytes
}

/// Maps that draw a picture at its size, at twice it and at half it.
fn scale_maps() -> [[i16; SCALE_MAP_ENTRIES]; 3] {
    let place = |entry: usize| entry as i16;
    [
        std::array::from_fn(place),
        std::array::from_fn(|entry| place(entry) / 2),
        std::array::from_fn(|entry| place(entry) * 2),
    ]
}

struct SpriteCase {
    key: u8,
    x: i16,
    y: i16,
    columns: i16,
    rows: i16,
    clipped_left: i16,
    clipped_top: i16,
    first_row: i16,
    scaled_inset_left: i16,
    scaled_inset_top: i16,
    ink: u8,
}

/// Cases that keep within the picture's rows and the bitmap: the last row drawn shows one of
/// the picture's rows, and the drawing ends inside the bitmap. Counts of rows of nought and
/// below draw one row, and of columns of nought and below none.
fn sprite_cases(shape: BitmapShape, scale_map: &[i16]) -> Vec<SpriteCase> {
    let mut cases = Vec::new();
    for variant in 0..48usize {
        let rows = [1, 4, 8, 0, -1, 6][variant % 6];
        let columns = [1, 6, 12, 0, -2, 9, 20, 3][variant % 8];
        let case = SpriteCase {
            key: [SPRITE_KEY, 0][variant % 2],
            x: [0, 11, 31 - columns.max(1)][variant % 3].max(0),
            y: [0, 9, shape.height - rows.max(1)][(variant + 1) % 3].max(0),
            columns,
            rows,
            clipped_left: [0, 3, 1][variant / 3 % 3],
            clipped_top: [0, 2][variant / 2 % 2],
            first_row: [0, 2][variant / 4 % 2],
            scaled_inset_left: [0, 1][variant / 6 % 2],
            scaled_inset_top: [0, 1][variant / 12 % 2],
            ink: pattern_byte(variant, 5),
        };
        let first_map_row = (case.clipped_top + case.scaled_inset_top) as usize;
        let last_map_row = first_map_row + rows.max(1) as usize - 1;
        let last_row_shown = scale_map[first_map_row..=last_map_row]
            .iter()
            .max()
            .copied()
            .unwrap_or(0);
        let fits_the_picture = last_row_shown < case.first_row + SPRITE_ROW_COUNT;
        let fits_the_bitmap =
            case.x + columns.max(0) <= BITMAP_WIDTH && case.y + rows.max(1) <= shape.height;
        if fits_the_picture && fits_the_bitmap {
            cases.push(case);
        }
    }
    cases
}

fn check_sprite_drawing(routine: &str, draw: impl Fn(&SpriteBlit, &mut [u8], u8)) {
    let sprite_rows = sprite_rows();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut case_count = 0;
    for (shape_number, shape) in SHAPES.into_iter().enumerate() {
        for scale_map in scale_maps() {
            for case in sprite_cases(shape, &scale_map) {
                let mut bitmap: [u8; BITMAP_BYTES] = patterned(shape_number);
                oracle_input.extend(sprite_rows);
                push_words(&mut oracle_input, &scale_map);
                oracle_input.extend(bitmap);
                push_words(
                    &mut oracle_input,
                    &[
                        i16::from(case.key),
                        case.x,
                        case.y,
                        shape.stride,
                        shape.height,
                        case.columns,
                        case.rows,
                        case.clipped_left,
                        case.clipped_top,
                        0,
                        case.first_row,
                        case.scaled_inset_left,
                        case.scaled_inset_top,
                        i16::from(case.ink),
                    ],
                );
                let blit = SpriteBlit {
                    sprite_rows: &sprite_rows,
                    scale_map: &scale_map,
                    key: case.key,
                    x: case.x,
                    y: case.y,
                    bitmap: shape,
                    columns: case.columns,
                    rows: case.rows,
                    clipped_left: case.clipped_left,
                    clipped_top: case.clipped_top,
                    first_row: case.first_row,
                    scaled_inset_left: case.scaled_inset_left,
                    scaled_inset_top: case.scaled_inset_top,
                };
                draw(&blit, &mut bitmap, case.ink);
                ported_results.extend(bitmap);
                case_count += 1;
            }
        }
    }
    assert!(
        case_count > 300,
        "only {case_count} cases kept for `{routine}`"
    );
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn asm_draw_sprite_matches_the_original() {
    check_sprite_drawing("asm_draw_sprite", |blit, bitmap, _ink| {
        asm_draw_sprite(blit, bitmap)
    });
}

#[test]
fn asm_draw_mono_sprite_matches_the_original() {
    check_sprite_drawing("asm_draw_mono_sprite", asm_draw_mono_sprite);
}

/// Where each of the bitmap's 24 rows starts, top-down or bottom-up; the table's last
/// entries are past the bitmap and never read.
fn row_starts(bottom_up: bool) -> [i32; ROW_TABLE_ENTRIES] {
    const ROWS: i32 = 24;
    std::array::from_fn(|row| {
        let row = row as i32;
        let row_in_memory = if bottom_up { ROWS - 1 - row } else { row };
        row_in_memory.clamp(0, ROWS - 1) * i32::from(BITMAP_WIDTH)
    })
}

/// A bitmap with pixels of 0xff among the others, the colour a key of -1 would leave out if
/// it were taken as a byte.
fn with_every_fifth_pixel_ff(mut bitmap: [u8; BITMAP_BYTES]) -> [u8; BITMAP_BYTES] {
    for pixel in bitmap.iter_mut().step_by(5) {
        *pixel = 0xff;
    }
    bitmap
}

/// Passes of nought or fewer rows bring one row over, and widths of nought or below one
/// column.
#[test]
fn asm_wipe_rows_matches_the_original() {
    const ROWS: i16 = 24;
    let order: [u8; ORDER_BYTES] = patterned(17);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut case_count = 0;
    for variant in 0..360usize {
        let from_rows = row_starts(variant % 2 == 1);
        let onto_rows = row_starts(variant % 4 >= 2);
        let width = [1, 7, 32, 0, -3, 12][variant % 6];
        let height = [1, 5, 24, 13, 2][variant % 5];
        let wipe = WipeRows {
            order: &order,
            from_rows: &from_rows,
            onto_rows: &onto_rows,
            first_row: [0, 5, 100, 1][variant / 4 % 4],
            width,
            height,
            rows_this_pass: [1, 3, 24, 0, -5][variant / 6 % 5],
            from_left: [0, 9][variant / 30 % 2],
            from_top: [0, 6][variant / 60 % 2],
            x: [0, 20][variant / 3 % 2],
            y: [0, 11][variant / 5 % 2],
            key: [-1, i16::from(pattern_byte(3, 7)), 0x100][variant / 120 % 3],
        };
        let columns = width.max(1);
        let fits_across = wipe.from_left.max(wipe.x) + columns <= BITMAP_WIDTH;
        let fits_down = wipe.from_top.max(wipe.y) + height <= ROWS;
        let passes = if (1..=24).contains(&wipe.rows_this_pass) {
            wipe.rows_this_pass
        } else {
            1
        };
        let fits_the_order = (wipe.first_row + passes) * 2 <= ORDER_BYTES as i16
            && height + columns * 2 <= ORDER_BYTES as i16;
        if !(fits_across && fits_down && fits_the_order) {
            continue;
        }
        let from = with_every_fifth_pixel_ff(patterned(variant));
        let mut onto: [u8; BITMAP_BYTES] = patterned(variant + 1);
        oracle_input.extend(from);
        oracle_input.extend(onto);
        oracle_input.extend(order);
        for row_start in from_rows.iter().chain(&onto_rows) {
            oracle_input.extend(row_start.to_le_bytes());
        }
        push_words(
            &mut oracle_input,
            &[
                wipe.first_row,
                wipe.width,
                wipe.height,
                wipe.rows_this_pass,
                wipe.from_left,
                wipe.from_top,
                wipe.x,
                wipe.y,
                wipe.key,
            ],
        );
        asm_wipe_rows(&wipe, &from, &mut onto);
        ported_results.extend(onto);
        case_count += 1;
    }
    assert!(case_count > 150, "only {case_count} wipe cases kept");
    assert_drawing_matches_original("asm_wipe_rows", &oracle_input, &ported_results);
}
