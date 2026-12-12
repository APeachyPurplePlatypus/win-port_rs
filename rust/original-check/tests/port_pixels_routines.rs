//! Locking the drawing library's ports, filling and copying areas of them, and cutting
//! pictures out of them give the same results as the original's.
//!
//! Each port is 32 pixels wide, its rows packed or padded, on a surface that lies top-down,
//! bottom-up, or with an orientation word that is neither 1 nor nought. Ports without a
//! surface or without a bitmap are left out of the fills and copies, where the original
//! writes through a null pointer; so are ports of no height in the locking, where it writes
//! past the table it makes. The port stops in both, as the host crate's own tests show.
//! The oracle's pointers do not wrap at 64 kilobytes, so the cuts are of bitmaps smaller
//! than that; the host crate's own tests show the wrap (B99).

use colonization_host::library_fields::byte_swap_1068_97f1;
use colonization_host::memory::{msallocate_handle, mshlock};
use colonization_host::ports::{
    grport_copy_to_port, grport_fill_color, grport_fill_color_all, grport_get_clip, grport_init,
    grport_init_wh, grport_is_locked, mslock_graf, msunlock_graf, CopyPorts,
};
use colonization_host::sprite_extraction::{
    sprite_extract, sprite_extract_key_rect, sprite_extract_mask, sprite_extract_sprite,
};
use colonization_host::surfaces::{
    round_up_4, set_wing_orientation, wing_dib_flip, DrawingSystem, GrafRec,
};
use colonization_rules::drawing::{Port, Sprite};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::WindowRef;
use original_check::{assert_drawing_matches_original, pattern_byte};

const BITMAP_BYTES: usize = 768;
const ROW_TABLE_ENTRIES: usize = 24;

#[derive(Clone, Copy)]
struct PortCase {
    height: i16,
    stride: i16,
    top_down: i16,
    has_surface: bool,
    has_bitmap: bool,
    is_locked: bool,
    clip: Rect,
}

impl PortCase {
    fn oracle_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        push_words(
            &mut bytes,
            &[
                self.height,
                self.stride,
                self.top_down,
                i16::from(self.has_surface),
                i16::from(self.has_bitmap),
                i16::from(self.is_locked),
            ],
        );
        push_rect(&mut bytes, &self.clip);
        bytes
    }
}

/// A port made from a case, and the bitmap its surface has.
struct MadePort {
    port: Port,
    bitmap: u16,
}

fn make_port(system: &mut DrawingSystem, case: &PortCase, pixels: &[u8]) -> MadePort {
    let bitmap = system.create_bitmap(BITMAP_BYTES);
    let bitmap_pixels = system.bitmap_pixels(bitmap);
    system
        .memory
        .bytes_mut(bitmap_pixels, "test")
        .copy_from_slice(pixels);
    let record = GrafRec {
        bitmap: if case.has_bitmap { bitmap } else { 0 },
        top_down: case.top_down,
        ..GrafRec::default()
    };
    let window = if case.has_surface {
        system.keep_record(record)
    } else {
        WindowRef::NONE
    };
    let mut port = Port {
        height: case.height,
        row_bytes: case.stride,
        clip: case.clip,
        window,
        ..Port::default()
    };
    if case.is_locked {
        port.pixels = bitmap_pixels;
        port.rows = system.memory.allocate(ROW_TABLE_ENTRIES * 4);
    }
    MadePort { port, bitmap }
}

fn push_words(bytes: &mut Vec<u8>, words: &[i16]) {
    for word in words {
        bytes.extend(word.to_le_bytes());
    }
}

fn push_rect(bytes: &mut Vec<u8>, area: &Rect) {
    push_words(bytes, &[area.left, area.top, area.right, area.bottom]);
}

fn rect(left: i16, top: i16, right: i16, bottom: i16) -> Rect {
    Rect {
        left,
        top,
        right,
        bottom,
    }
}

/// Every kind of port the routines tell apart, with surfaces of every orientation.
fn port_cases() -> Vec<PortCase> {
    let mut cases = Vec::new();
    for (height, stride) in [(24, 32), (21, 36), (1, 32), (2, 36)] {
        for top_down in [1, 0, 2] {
            for has_surface in [true, false] {
                for has_bitmap in [true, false] {
                    for is_locked in [false, true] {
                        let clips = [rect(0, 0, 32, height), rect(3, 1, 20, height - 1)];
                        let clip = clips[(cases.len() / 2) % 2];
                        cases.push(PortCase {
                            height,
                            stride,
                            top_down,
                            has_surface,
                            has_bitmap,
                            is_locked,
                            clip,
                        });
                    }
                }
            }
        }
    }
    cases
}

fn patterned_pixels(salt: usize) -> [u8; BITMAP_BYTES] {
    std::array::from_fn(|position| pattern_byte(position, salt))
}

#[test]
fn grport_is_locked_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in port_cases() {
        let mut system = DrawingSystem::default();
        let made = make_port(&mut system, &case, &patterned_pixels(0));
        oracle_input.extend(case.oracle_bytes());
        ported_results.push(grport_is_locked(&made.port) as u8);
    }
    assert_drawing_matches_original("GRPort_IsLocked", &oracle_input, &ported_results);
}

#[test]
fn grport_get_clip_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in port_cases() {
        let mut system = DrawingSystem::default();
        let made = make_port(&mut system, &case, &patterned_pixels(0));
        oracle_input.extend(case.oracle_bytes());
        push_rect(&mut ported_results, &grport_get_clip(&made.port));
    }
    assert_drawing_matches_original("GRPort_GetClip", &oracle_input, &ported_results);
}

/// The table of where rows start, where the port was locked by the routine; noughts
/// otherwise.
fn new_row_table(system: &DrawingSystem, case: &PortCase, port: &Port) -> Vec<u8> {
    let mut table = vec![0u8; ROW_TABLE_ENTRIES * 4];
    if !case.is_locked && port.pixels != FarPointer::NONE {
        let made = system.memory.bytes(port.rows, "test");
        let length = made.len().min(table.len());
        table[..length].copy_from_slice(&made[..length]);
    }
    table
}

#[test]
fn mslock_graf_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in port_cases() {
        let mut system = DrawingSystem::default();
        let mut made = make_port(&mut system, &case, &patterned_pixels(0));
        oracle_input.extend(case.oracle_bytes());
        mslock_graf(&mut system, &mut made.port);
        ported_results.push(grport_is_locked(&made.port) as u8);
        ported_results.push(u8::from(
            made.port.pixels == system.bitmap_pixels(made.bitmap),
        ));
        ported_results.extend(new_row_table(&system, &case, &made.port));
    }
    assert_drawing_matches_original("MSLockGraf", &oracle_input, &ported_results);
}

#[test]
fn msunlock_graf_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in port_cases() {
        let mut system = DrawingSystem::default();
        let mut made = make_port(&mut system, &case, &patterned_pixels(0));
        let rows_before = made.port.rows;
        oracle_input.extend(case.oracle_bytes());
        msunlock_graf(&mut system, &mut made.port);
        ported_results.push(grport_is_locked(&made.port) as u8);
        let table_was_given_back = case.is_locked && !system.memory.is_lent(rows_before);
        ported_results.push(u8::from(table_was_given_back));
    }
    assert_drawing_matches_original("MSUnlockGraf", &oracle_input, &ported_results);
}

/// Ports whose pixels a routine can write: those with a surface that has a bitmap, and
/// those locked already.
fn drawable_port_cases() -> Vec<PortCase> {
    port_cases()
        .into_iter()
        .filter(|case| case.has_surface && (case.has_bitmap || case.is_locked))
        .collect()
}

fn areas() -> Vec<Rect> {
    vec![
        rect(0, 0, 32, 24),
        rect(2, 3, 9, 7),
        rect(-5, -4, 6, 5),
        rect(25, 15, 40, 30),
        rect(4, 4, 4, 10),
        rect(10, 2, 3, 9),
        rect(31, 0, 32, 1),
    ]
}

fn check_fill(routine: &str, fills_the_whole_clip: bool) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (case_number, case) in drawable_port_cases().into_iter().enumerate() {
        for (area_number, area) in areas().into_iter().enumerate() {
            let color = i16::from(pattern_byte(area_number, case_number)) | 0x100;
            let pixels = patterned_pixels(case_number);
            let mut system = DrawingSystem::default();
            let mut made = make_port(&mut system, &case, &pixels);
            oracle_input.extend(case.oracle_bytes());
            oracle_input.extend(pixels);
            push_rect(&mut oracle_input, &area);
            push_words(&mut oracle_input, &[color]);
            if fills_the_whole_clip {
                grport_fill_color_all(&mut system, &mut made.port, color);
            } else {
                grport_fill_color(&mut system, &mut made.port, &area, color);
            }
            let bitmap_pixels = system.bitmap_pixels(made.bitmap);
            ported_results.extend(system.memory.bytes(bitmap_pixels, "test"));
            ported_results.push(grport_is_locked(&made.port) as u8);
        }
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn grport_fill_color_matches_the_original() {
    check_fill("GRPort_FillColor", false);
}

#[test]
fn grport_fill_color_all_matches_the_original() {
    check_fill("GRPort_FillColor_all", true);
}

/// Copies between two ports of every drawable kind, and within one port, in both
/// directions, partly outside either clip, and of nothing.
#[test]
fn grport_copy_to_port_matches_the_original() {
    let places = [
        (rect(0, 0, 32, 21), rect(0, 0, 32, 21)),
        (rect(2, 3, 12, 9), rect(5, 3, 15, 9)),
        (rect(5, 3, 15, 9), rect(2, 4, 12, 10)),
        (rect(-3, -2, 8, 6), rect(20, 15, 40, 30)),
        (rect(4, 4, 4, 9), rect(0, 0, 10, 10)),
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let cases = drawable_port_cases();
    for (from_number, from_case) in cases.iter().enumerate().step_by(3) {
        for (onto_number, onto_case) in cases.iter().enumerate().step_by(2) {
            for is_one_port in [false, true] {
                for (source, destination) in places {
                    let from_pixels = patterned_pixels(from_number);
                    let onto_pixels = patterned_pixels(onto_number + 50);
                    oracle_input.extend(from_case.oracle_bytes());
                    oracle_input.extend(onto_case.oracle_bytes());
                    push_words(&mut oracle_input, &[i16::from(is_one_port)]);
                    oracle_input.extend(from_pixels);
                    oracle_input.extend(onto_pixels);
                    push_rect(&mut oracle_input, &source);
                    push_rect(&mut oracle_input, &destination);

                    let mut system = DrawingSystem::default();
                    let mut onto = make_port(&mut system, onto_case, &onto_pixels);
                    let mut from = make_port(&mut system, from_case, &from_pixels);
                    let rows_before = [from.port.rows, onto.port.rows];
                    let mut ports = if is_one_port {
                        CopyPorts::Same(&mut onto.port)
                    } else {
                        CopyPorts::Apart {
                            from: &mut from.port,
                            onto: &mut onto.port,
                        }
                    };
                    grport_copy_to_port(&mut system, &mut ports, &source, &destination);
                    let from_port = if is_one_port { onto.port } else { from.port };
                    let onto_bitmap = system.bitmap_pixels(onto.bitmap);
                    ported_results.extend(system.memory.bytes(onto_bitmap, "test"));
                    ported_results.push(grport_is_locked(&from_port) as u8);
                    ported_results.push(grport_is_locked(&onto.port) as u8);
                    ported_results.push(tables_given_back(
                        &system,
                        &rows_before,
                        [from_port.rows, onto.port.rows],
                    ));
                }
            }
        }
    }
    assert_drawing_matches_original("GRPort_CopyToPort", &oracle_input, &ported_results);
}

/// How many tables of row starts a copy made and gave back: each port it locked for the
/// copy has a new table.
fn tables_given_back(
    system: &DrawingSystem,
    before: &[FarPointer; 2],
    after: [FarPointer; 2],
) -> u8 {
    let mut given_back: Vec<FarPointer> = Vec::new();
    for (before, after) in before.iter().zip(after) {
        let is_new = *before != after && !given_back.contains(&after);
        if is_new && !system.memory.is_lent(after) {
            given_back.push(after);
        }
    }
    given_back.len() as u8
}

/// What a cut takes a picture from, and how, as `oracle/drawing_groups/port_pixels.c` has
/// it.
#[derive(Clone, Copy)]
enum CutRoutine {
    ExtractSprite = 0,
    Extract = 1,
    ExtractKeyRect = 2,
    ExtractMask = 3,
}

/// The memory a picture holds before the cut.
#[derive(Clone, Copy, PartialEq)]
enum EarlierMemory {
    None = 0,
    Kept = 1,
    Held = 2,
}

const EARLIER_MEMORY_BYTES: u32 = 16;
const PACKED_BYTES_SHOWN: usize = 900;

#[derive(Clone, Copy)]
struct CutCase {
    routine: CutRoutine,
    key: i16,
    area: Rect,
    earlier: EarlierMemory,
}

impl CutCase {
    fn oracle_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        push_words(&mut bytes, &[self.routine as i16, self.key]);
        push_rect(&mut bytes, &self.area);
        push_words(&mut bytes, &[self.earlier as i16]);
        bytes
    }

    /// Cuts the picture as the case says, and gives the handle of the memory the cut gave.
    fn cut(&self, system: &mut DrawingSystem, sprite: &mut Sprite, port: &mut Port) -> i16 {
        let area = &self.area;
        let place = (area.left, area.top);
        let size = (area.right, area.bottom);
        match self.routine {
            CutRoutine::ExtractSprite => {
                return sprite_extract_sprite(system, sprite, port, self.key, area);
            }
            CutRoutine::Extract => sprite_extract(system, sprite, port, place, size),
            CutRoutine::ExtractKeyRect => {
                sprite_extract_key_rect(system, sprite, port, self.key as u8, area);
            }
            CutRoutine::ExtractMask => {
                sprite_extract_mask(system, sprite, port, self.key as u8, place, size);
            }
        }
        sprite.handle
    }
}

/// Where row `y` of a port's pixels starts in its bitmap.
fn row_start(case: &PortCase, y: i16) -> usize {
    let row = if case.top_down == 1 {
        y
    } else {
        case.height - 1 - y
    };
    row as usize * case.stride as usize
}

/// A bitmap all of the colour `key` but for a few shapes of patterned pixels, and,
/// where `speckled`, patterned pixels scattered over it.
fn shapes_on(
    case: &PortCase,
    key: u8,
    shapes: &[Rect],
    speckled: bool,
    salt: usize,
) -> [u8; BITMAP_BYTES] {
    let mut pixels = [key; BITMAP_BYTES];
    for y in 0..case.height {
        for x in 0..32i16 {
            let position = row_start(case, y) + x as usize;
            let is_in_a_shape = shapes.iter().any(|shape| {
                (shape.left..shape.right).contains(&x) && (shape.top..shape.bottom).contains(&y)
            });
            let is_speckle = speckled && pattern_byte(position, salt).is_multiple_of(7);
            if is_in_a_shape || is_speckle {
                pixels[position] = pattern_byte(position, salt);
            }
        }
    }
    pixels
}

/// Pictures that tell apart every pass of the cut: shapes away from every edge, against
/// the edges, a single pixel, a line down the last column, rows with nothing between rows
/// with something, no shape at all, scattered pixels, and shapes on a background of colour
/// nought.
fn cut_pictures(case: &PortCase) -> Vec<(u8, [u8; BITMAP_BYTES])> {
    const KEY: u8 = 0x2a;
    let last_row = case.height - 1;
    vec![
        (KEY, shapes_on(case, KEY, &[rect(5, 4, 12, 9)], false, 3)),
        (
            KEY,
            shapes_on(
                case,
                KEY,
                &[rect(0, 0, 3, 2), rect(28, last_row, 32, last_row + 1)],
                false,
                5,
            ),
        ),
        (KEY, shapes_on(case, KEY, &[rect(17, 6, 18, 7)], false, 9)),
        (
            KEY,
            shapes_on(
                case,
                KEY,
                &[rect(31, 2, 32, 6), rect(29, 8, 30, 12)],
                false,
                7,
            ),
        ),
        (
            KEY,
            shapes_on(
                case,
                KEY,
                &[rect(2, 1, 6, 3), rect(20, 8, 30, 10)],
                false,
                11,
            ),
        ),
        (KEY, shapes_on(case, KEY, &[], false, 13)),
        (KEY, shapes_on(case, KEY, &[], true, 17)),
        (0, shapes_on(case, 0, &[rect(8, 3, 15, 6)], false, 19)),
    ]
}

/// The cut numbered `number`: routines, keys, areas and the memory held before vary
/// independently, so that over the cases each meets each. Keys are of the top left pixel, of
/// none, of the picture's own colour, of another colour and of more than a byte; areas are
/// whole, inside the port, over its edges, of no width or height and of less.
fn cut_case(picture_key: u8, number: usize) -> CutCase {
    let key = i16::from(picture_key);
    let areas = [
        rect(0, 0, 32, 24),
        rect(1, 1, 30, 20),
        rect(-6, -3, 14, 12),
        rect(4, 4, 4, 10),
        rect(10, 2, 3, 9),
        rect(16, 5, 32, 24),
        rect(2, 0, 32, 12),
    ];
    let keys = [-1, -2, key, 0x55, key | 0x100, 0xff];
    let earlier_memories = [
        EarlierMemory::None,
        EarlierMemory::Kept,
        EarlierMemory::Held,
    ];
    let routines = [
        CutRoutine::ExtractSprite,
        CutRoutine::Extract,
        CutRoutine::ExtractKeyRect,
        CutRoutine::ExtractMask,
    ];
    let routine = routines[number % routines.len()];
    let key = keys[number / routines.len() % keys.len()];
    let area = areas[number / (routines.len() * keys.len()) % areas.len()];
    let earlier = earlier_memories
        [number / (routines.len() * keys.len() * areas.len()) % earlier_memories.len()];
    let area = match routine {
        CutRoutine::Extract | CutRoutine::ExtractMask => rect(
            area.left,
            area.top,
            area.right.wrapping_sub(area.left),
            area.bottom.wrapping_sub(area.top),
        ),
        CutRoutine::ExtractSprite | CutRoutine::ExtractKeyRect => area,
    };
    CutCase {
        routine,
        key,
        area,
        earlier,
    }
}

/// Ports of every shape and orientation with a bitmap, locked before the cut or not; their
/// clips lie on them, where the original would read rows past the table of where they start.
#[test]
fn sprite_extract_sprite_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    const CUTS_OF_EACH_PICTURE: usize = 5;
    let mut number = 0;
    let port_cases_with_pixels = port_cases()
        .into_iter()
        .filter(|case| case.has_surface && case.has_bitmap);
    for case in port_cases_with_pixels {
        for (picture_key, pixels) in cut_pictures(&case) {
            for _ in 0..CUTS_OF_EACH_PICTURE {
                let cut = cut_case(picture_key, number);
                number += 1;
                oracle_input.extend(case.oracle_bytes());
                oracle_input.extend(pixels);
                oracle_input.extend(cut.oracle_bytes());
                ported_results.extend(run_cut(&case, &pixels, &cut));
            }
        }
    }
    assert_drawing_matches_original("Sprite_ExtractSprite", &oracle_input, &ported_results);
}

fn run_cut(case: &PortCase, pixels: &[u8], cut: &CutCase) -> Vec<u8> {
    let mut system = DrawingSystem::default();
    let unlocked = PortCase {
        is_locked: false,
        ..*case
    };
    let mut port = make_port(&mut system, &unlocked, pixels).port;
    if case.is_locked {
        mslock_graf(&mut system, &mut port);
    }
    let mut sprite = Sprite::EMPTY;
    let mut earlier_handle = 0;
    if cut.earlier != EarlierMemory::None {
        earlier_handle = msallocate_handle(&mut system.memory, EARLIER_MEMORY_BYTES) as i16;
        sprite.handle = earlier_handle;
    }
    if cut.earlier == EarlierMemory::Held {
        sprite.pixels = mshlock(&system.memory, sprite.handle as u16);
    }
    let handle = cut.cut(&mut system, &mut sprite, &mut port);

    let mut results = Vec::new();
    push_words(
        &mut results,
        &[
            i16::from(handle != 0),
            i16::from(handle != 0 && handle == earlier_handle),
        ],
    );
    push_rect(&mut results, &sprite.bounds);
    push_rect(&mut results, &sprite.area);
    push_words(
        &mut results,
        &[
            sprite.hot_spot.x,
            sprite.hot_spot.y,
            i16::from(sprite.key),
            i16::from(sprite.handle != 0),
            i16::from(sprite.pixels != FarPointer::NONE),
        ],
    );
    results.push(grport_is_locked(&port) as u8);
    let mut packed = [0; PACKED_BYTES_SHOWN];
    let mut size_asked = 0;
    if handle != 0 {
        let memory = system
            .memory
            .bytes(mshlock(&system.memory, handle as u16), "test");
        packed[..memory.len()].copy_from_slice(memory);
        size_asked = memory.len() as i16;
    }
    push_words(&mut results, &[size_asked]);
    results.extend(packed);
    results
}

#[test]
fn round_up_4_matches_the_original() {
    // The oracle's int is 32 bits: numbers within three of the largest are left out, where
    // adding three wraps at 16 bits only.
    let numbers = i16::MIN..=i16::MAX - 3;
    let oracle_input: Vec<u8> = numbers.clone().flat_map(i16::to_le_bytes).collect();
    let ported_results: Vec<u8> = numbers
        .flat_map(|number| round_up_4(number).to_le_bytes())
        .collect();
    assert_drawing_matches_original("round_up_4", &oracle_input, &ported_results);
}

/// How a port is made anew: over an area, with no area, or over a width and a height from
/// the origin.
#[derive(Clone, Copy, PartialEq, Eq)]
enum InitRoutine {
    OverArea,
    WithNoArea,
    BySize,
}

/// What a port has before it is made anew.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EarlierSurface {
    None,
    Unlocked,
    Locked,
}

#[derive(Clone, Copy)]
struct InitCase {
    recommends_bottom_up: bool,
    orientation: i16,
    was_warned: bool,
    earlier: EarlierSurface,
    earlier_area: Rect,
    routine: InitRoutine,
    area: Rect,
}

impl InitCase {
    fn oracle_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let recommended_height = if self.recommends_bottom_up { 1 } else { -1 };
        push_words(
            &mut bytes,
            &[
                recommended_height,
                self.orientation,
                i16::from(self.was_warned),
                self.earlier as i16,
            ],
        );
        push_rect(&mut bytes, &self.earlier_area);
        push_words(&mut bytes, &[self.routine as i16]);
        push_rect(&mut bytes, &self.area);
        bytes
    }
}

/// Every setting of WinG and the game the surface's making tells apart, every surface a port
/// can have before, and areas of every kind: of a width that is a multiple of four or not,
/// and of no width, no height, or less than none.
fn init_cases() -> Vec<InitCase> {
    let earlier_areas = [rect(0, 0, 13, 9), rect(5, 2, 5, 9)];
    let areas = [
        (InitRoutine::OverArea, rect(2, 3, 39, 20)),
        (InitRoutine::OverArea, rect(0, 0, 32, 7)),
        (InitRoutine::OverArea, rect(4, 4, 4, 30)),
        (InitRoutine::OverArea, rect(1, 6, 30, 6)),
        (InitRoutine::OverArea, rect(10, 0, 5, 5)),
        (InitRoutine::OverArea, rect(0, 8, 5, 3)),
        (InitRoutine::WithNoArea, rect(0, 0, 0, 0)),
        (InitRoutine::BySize, rect(0, 0, 61, 30)),
        (InitRoutine::BySize, rect(0, 0, 0, 12)),
        (InitRoutine::BySize, rect(0, 0, 2, 1)),
    ];
    let mut cases = Vec::new();
    for recommends_bottom_up in [false, true] {
        for orientation in [1, -1, 0, 2] {
            for was_warned in [false, true] {
                for earlier in [
                    EarlierSurface::None,
                    EarlierSurface::Unlocked,
                    EarlierSurface::Locked,
                ] {
                    for (routine, area) in areas {
                        let earlier_area = earlier_areas[cases.len() % 3 / 2];
                        cases.push(InitCase {
                            recommends_bottom_up,
                            orientation,
                            was_warned,
                            earlier,
                            earlier_area,
                            routine,
                            area,
                        });
                    }
                }
            }
        }
    }
    cases
}

fn init_port(system: &mut DrawingSystem, port: &mut Port, case: &InitCase) -> i16 {
    match case.routine {
        InitRoutine::OverArea => grport_init(system, port, Some(&case.area)),
        InitRoutine::WithNoArea => grport_init(system, port, None),
        InitRoutine::BySize => grport_init_wh(system, port, case.area.right, case.area.bottom),
    }
}

/// What the oracle reports of a port made anew; see `run_grport_init_cases`.
fn describe_made_port(system: &DrawingSystem, port: &Port, made: i16) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_words(
        &mut bytes,
        &[
            made,
            port.width,
            port.height,
            port.row_bytes,
            port.color_seed,
        ],
    );
    push_rect(&mut bytes, &port.bounds);
    push_rect(&mut bytes, &port.clip);
    bytes.push(grport_is_locked(port) as u8);
    bytes.push(u8::from(port.window != WindowRef::NONE));
    let mut table = vec![0u8; ROW_TABLE_ENTRIES * 4];
    if port.pixels != FarPointer::NONE {
        let rows = system.memory.bytes(port.rows, "test");
        let length = rows.len().min(table.len());
        table[..length].copy_from_slice(&rows[..length]);
    }
    bytes.extend(table);
    let record = if port.window == WindowRef::NONE {
        GrafRec::default()
    } else {
        *system.record(port.window, "test")
    };
    push_words(
        &mut bytes,
        &[
            record.device_context as i16,
            record.selected_object,
            record.bitmap as i16,
            record.previous_object as i16,
            record.top_down,
            record.width,
            record.height,
            record.stride,
        ],
    );
    let bitmap_bytes = if port.window == WindowRef::NONE {
        0
    } else {
        system
            .memory
            .bytes(system.bitmap_pixels(record.bitmap), "test")
            .len() as i32
    };
    bytes.extend(bitmap_bytes.to_le_bytes());
    bytes
}

#[test]
fn grport_init_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in init_cases() {
        let mut system = DrawingSystem::default();
        system.recommends_bottom_up = case.recommends_bottom_up;
        system.wing_warned = i16::from(case.was_warned);
        set_wing_orientation(&mut system, case.orientation);
        let mut port = Port::default();
        let mut earlier_bitmap = 0;
        if case.earlier != EarlierSurface::None {
            grport_init(&mut system, &mut port, Some(&case.earlier_area));
            if port.window != WindowRef::NONE {
                earlier_bitmap = system.record(port.window, "test").bitmap;
            }
            if case.earlier == EarlierSurface::Unlocked {
                msunlock_graf(&mut system, &mut port);
            }
        }
        system.error_code = -1;
        let made = init_port(&mut system, &mut port, &case);
        oracle_input.extend(case.oracle_bytes());
        ported_results.extend(describe_made_port(&system, &port, made));
        let earlier_let_go =
            earlier_bitmap != 0 && system.bitmap_pixels(earlier_bitmap) == FarPointer::NONE;
        ported_results.push(u8::from(earlier_let_go));
        push_words(
            &mut ported_results,
            &[
                system.wing_warned,
                system.error_code,
                system.surface_count() as i16,
            ],
        );
        grport_init(&mut system, &mut port, None);
        push_words(
            &mut ported_results,
            &[system.memory.lent_block_count() as i16],
        );
    }
    assert_drawing_matches_original("GRPort_Init", &oracle_input, &ported_results);
}

#[test]
fn byte_swap_1068_97f1_matches_the_original() {
    let words = 0..=u16::MAX;
    let oracle_input: Vec<u8> = words.clone().flat_map(u16::to_le_bytes).collect();
    let ported_results: Vec<u8> = words
        .flat_map(|word| byte_swap_1068_97f1(word).to_le_bytes())
        .collect();
    assert_drawing_matches_original("byte_swap_1068_97f1", &oracle_input, &ported_results);
}

/// Surfaces of strides that are and are not multiples of four, of every height their bitmap
/// holds. Surfaces of no height are left out: the original points before the bitmap without
/// reading it, where the port stops; no surface the system makes has no height.
fn flip_cases() -> Vec<(i16, i16)> {
    let mut cases = Vec::new();
    for stride in [1, 3, 4, 6, 32, 36, 255] {
        let most_rows = BITMAP_BYTES as i16 / stride;
        cases.extend((1..=most_rows.min(40)).map(|height| (stride, height)));
        cases.push((stride, most_rows));
    }
    cases
}

#[test]
fn wing_dib_flip_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (number, (stride, height)) in flip_cases().into_iter().enumerate() {
        let pixels = patterned_pixels(number);
        let mut system = DrawingSystem::default();
        let bitmap = system.create_bitmap(BITMAP_BYTES);
        let bitmap_pixels = system.bitmap_pixels(bitmap);
        system
            .memory
            .bytes_mut(bitmap_pixels, "test")
            .copy_from_slice(&pixels);
        let surface = system.keep_record(GrafRec {
            bitmap,
            stride,
            height,
            ..GrafRec::default()
        });
        wing_dib_flip(&mut system, surface);
        push_words(&mut oracle_input, &[stride, height]);
        oracle_input.extend(pixels);
        ported_results.extend(system.memory.bytes(bitmap_pixels, "test"));
        let scratch_lent = system.memory.lent_block_count() - 1;
        push_words(&mut ported_results, &[scratch_lent as i16]);
    }
    assert_drawing_matches_original("wing_dib_flip", &oracle_input, &ported_results);
}
