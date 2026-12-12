//! Locking the drawing library's ports, and filling and copying areas of them, give the same
//! results as the original's.
//!
//! Each port is 32 pixels wide, its rows packed or padded, on a surface that lies top-down,
//! bottom-up, or with an orientation word that is neither 1 nor nought. Ports without a
//! surface or without a bitmap are left out of the fills and copies, where the original
//! writes through a null pointer; so are ports of no height in the locking, where it writes
//! past the table it makes. The port stops in both, as the host crate's own tests show.

use colonization_host::ports::{
    grport_copy_to_port, grport_fill_color, grport_fill_color_all, grport_get_clip,
    grport_is_locked, mslock_graf, msunlock_graf, CopyPorts,
};
use colonization_host::surfaces::{DrawingSystem, GrafRec};
use colonization_rules::drawing::Port;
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
