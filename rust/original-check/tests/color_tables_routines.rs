//! Setting a colour table's colours, and having the system's palette and a surface's bitmap
//! take them, give the same table, the same random numbers and the same colours as the
//! original's routines.
//!
//! Colours are set at every index the routines tell apart: inside the colours the system
//! keeps at either end, between them, and just outside the 256, which reaches the table's
//! own header and handle. Ranges that start before the first colour or past the last, or
//! that are of fewer than no colours, are left out where the system's palette is given
//! them: the original hands the system a count it cannot hold, where the port stops. So
//! are counts of reserved colours that reach past the table's record.

use colonization_host::color_tables::{
    ctable_fill, ctable_update_pal, grport_color_sync, mssetctentry, wing_set_dib_colours,
    PaletteEntry, Rgb, COLOUR_COUNT, CTABLE_BYTES,
};
use colonization_host::surfaces::{DrawingSystem, GrafRec};
use colonization_rules::drawing::Port;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::random::RandomGenerator;
use original_check::{assert_drawing_matches_original, pattern_byte};

const SYSTEM_PALETTE_AT: usize = 0x404;
const SEED_AT: usize = 0x406;
const ENTRIES_AT: usize = 4;
const ENTRY_BYTES: usize = 4;
const PICTURE_COLOUR_BYTES: usize = 3 * COLOUR_COUNT;
const GENERATOR_MULTIPLIER: u32 = 0x015a_4e35;

fn push_words(bytes: &mut Vec<u8>, words: &[i16]) {
    for word in words {
        bytes.extend(word.to_le_bytes());
    }
}

/// A table's record of patterned bytes, with a handle and a seed of its own.
fn table_bytes(salt: usize, seed: i16) -> Vec<u8> {
    let mut bytes: Vec<u8> = (0..CTABLE_BYTES)
        .map(|place| pattern_byte(place, salt))
        .collect();
    bytes[SYSTEM_PALETTE_AT..SYSTEM_PALETTE_AT + 2].copy_from_slice(&0x2c_u16.to_le_bytes());
    bytes[SEED_AT..SEED_AT + 2].copy_from_slice(&seed.to_le_bytes());
    bytes
}

fn colour_at(table: &[u8], index: usize) -> Rgb {
    let entry = ENTRIES_AT + ENTRY_BYTES * index;
    Rgb {
        red: table[entry],
        green: table[entry + 1],
        blue: table[entry + 2],
    }
}

/// A drawing system with a table of `bytes` in its memory.
fn system_with_table(bytes: &[u8]) -> (DrawingSystem, FarPointer) {
    let mut system = DrawingSystem::default();
    let table = system.memory.allocate(CTABLE_BYTES);
    system
        .memory
        .bytes_mut(table, "test")
        .copy_from_slice(bytes);
    (system, table)
}

fn table_after(system: &DrawingSystem, table: FarPointer) -> Vec<u8> {
    system.memory.bytes(table, "test")[..CTABLE_BYTES].to_vec()
}

#[test]
fn mssetctentry_matches_the_original() {
    let reserved_counts = [0, 1, 10, 128, -3, 200];
    let indices = [0, 5, 9, 10, 128, 245, 246, 255, -1, 256, 257];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for reserved_count in reserved_counts {
        for index in indices {
            let salt = oracle_input.len();
            let bytes = table_bytes(salt, 77);
            let colours = [
                colour_at(&bytes, 3),
                colour_at(&bytes, 250),
                colour_at(&bytes, 100),
                Rgb {
                    red: 1,
                    green: 2,
                    blue: 3,
                },
            ];
            for colour in colours {
                let (mut system, table) = system_with_table(&bytes);
                system.reserved_colour_count = reserved_count;
                mssetctentry(&mut system, table, index, colour);
                push_words(
                    &mut oracle_input,
                    &[
                        reserved_count,
                        index,
                        i16::from(colour.red),
                        i16::from(colour.green),
                        i16::from(colour.blue),
                    ],
                );
                oracle_input.extend(&bytes);
                ported_results.extend(table_after(&system, table));
            }
        }
    }
    assert_drawing_matches_original("MSSetCTEntry", &oracle_input, &ported_results);
}

/// The generator state from which the next value is nought, so that a reseed draws twice.
fn state_before_a_nought() -> u32 {
    let mut inverse = GENERATOR_MULTIPLIER;
    for _ in 0..5 {
        inverse =
            inverse.wrapping_mul(2u32.wrapping_sub(GENERATOR_MULTIPLIER.wrapping_mul(inverse)));
    }
    0u32.wrapping_sub(1).wrapping_mul(inverse)
}

#[derive(Clone, Copy)]
struct FillCase {
    palette_mode: i16,
    reserved_count: i16,
    generator: u32,
    start: i16,
    count: i16,
}

impl FillCase {
    fn oracle_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        push_words(&mut bytes, &[self.palette_mode, self.reserved_count]);
        bytes.extend(self.generator.to_le_bytes());
        push_words(&mut bytes, &[self.start, self.count]);
        bytes
    }
}

/// Palettes shown and not, generator states that reseed at once and after a nought, and
/// ranges that fit, that run past the last colour, that are empty, and that start in the
/// table's header where nothing is handed to the system.
fn fill_cases(ranges: &[(i16, i16)], header_ranges: &[(i16, i16)]) -> Vec<FillCase> {
    let mut cases = Vec::new();
    for palette_mode in [1, 0, 2] {
        for (reserved_count, generator) in
            [(10, 12_345), (0, state_before_a_nought()), (3, u32::MAX)]
        {
            let ranges_given = if palette_mode == 1 {
                ranges.to_vec()
            } else {
                [ranges, header_ranges].concat()
            };
            for (start, count) in ranges_given {
                cases.push(FillCase {
                    palette_mode,
                    reserved_count,
                    generator,
                    start,
                    count,
                });
            }
        }
    }
    cases
}

fn palette_colours(system: &DrawingSystem, bytes: &[u8]) -> Vec<u8> {
    let palette = u16::from_le_bytes([bytes[SYSTEM_PALETTE_AT], bytes[SYSTEM_PALETTE_AT + 1]]);
    let none = [PaletteEntry::default(); COLOUR_COUNT];
    let entries = system.palette_entries(palette).unwrap_or(&none);
    entries
        .iter()
        .flat_map(|entry| [entry.red, entry.green, entry.blue, entry.flags])
        .collect()
}

#[test]
fn ctable_fill_matches_the_original() {
    let ranges = [(0, 256), (10, 20), (250, 10), (0, 0), (255, 1)];
    let header_ranges = [(-1, 3), (300, 5)];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (number, case) in fill_cases(&ranges, &header_ranges).into_iter().enumerate() {
        let bytes = table_bytes(number, 501);
        let mut colours: Vec<u8> = (0..PICTURE_COLOUR_BYTES)
            .map(|place| pattern_byte(place, number + 3))
            .collect();
        let reserved_colour = colour_at(&bytes, 2);
        colours[3..6].copy_from_slice(&[
            reserved_colour.red,
            reserved_colour.green,
            reserved_colour.blue,
        ]);
        let (mut system, table) = system_with_table(&bytes);
        let colours_place = system.memory.allocate(PICTURE_COLOUR_BYTES);
        system
            .memory
            .bytes_mut(colours_place, "test")
            .copy_from_slice(&colours);
        system.palette_mode = case.palette_mode;
        system.reserved_colour_count = case.reserved_count;
        let mut random = RandomGenerator {
            state: case.generator,
        };
        ctable_fill(
            &mut system,
            &mut random,
            table,
            case.start,
            case.count,
            colours_place,
        );
        oracle_input.extend(case.oracle_bytes());
        oracle_input.extend(&bytes);
        oracle_input.extend(&colours);
        ported_results.extend(table_after(&system, table));
        ported_results.extend(random.state.to_le_bytes());
        ported_results.extend(palette_colours(&system, &bytes));
    }
    assert_drawing_matches_original("CTable_Fill", &oracle_input, &ported_results);
}

#[test]
fn ctable_update_pal_matches_the_original() {
    let ranges = [(0, 256), (10, 20), (100, 300), (0, 0)];
    let header_ranges = [(-2, 4)];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (number, case) in fill_cases(&ranges, &header_ranges).into_iter().enumerate() {
        let bytes = table_bytes(number, 9);
        let (mut system, table) = system_with_table(&bytes);
        system.palette_mode = case.palette_mode;
        system.reserved_colour_count = case.reserved_count;
        let mut random = RandomGenerator {
            state: case.generator,
        };
        ctable_update_pal(&mut system, &mut random, table, case.start, case.count);
        oracle_input.extend(case.oracle_bytes());
        oracle_input.extend(&bytes);
        ported_results.extend(table_after(&system, table));
        ported_results.extend(random.state.to_le_bytes());
        ported_results.extend(palette_colours(&system, &bytes));
    }
    assert_drawing_matches_original("CTable_UpdatePal", &oracle_input, &ported_results);
}

#[derive(Clone, Copy)]
struct SyncCase {
    device_context: i16,
    port_seed: i16,
    table_seed: i16,
    count: i16,
}

fn bitmap_colours(system: &DrawingSystem, device_context: u16) -> Vec<u8> {
    let none = [Rgb::default(); COLOUR_COUNT];
    let colours = system.bitmap_colours(device_context).unwrap_or(&none);
    colours
        .iter()
        .flat_map(|colour| [colour.blue, colour.green, colour.red, 0])
        .collect()
}

/// Runs `sync` over the cases and compares with the original's `routine`.
fn assert_sync_matches(
    routine: &str,
    cases: &[SyncCase],
    sync: impl Fn(&mut DrawingSystem, &mut Port, FarPointer, &SyncCase),
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (number, case) in cases.iter().enumerate() {
        let bytes = table_bytes(number, case.table_seed);
        let (mut system, table) = system_with_table(&bytes);
        let surface = system.keep_record(GrafRec {
            device_context: case.device_context as u16,
            ..GrafRec::default()
        });
        let mut port = Port {
            window: surface,
            color_seed: case.port_seed,
            ..Port::default()
        };
        sync(&mut system, &mut port, table, case);
        push_words(
            &mut oracle_input,
            &[case.device_context, case.port_seed, case.count],
        );
        oracle_input.extend(&bytes);
        push_words(&mut ported_results, &[port.color_seed]);
        ported_results.extend(bitmap_colours(&system, case.device_context as u16));
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn grport_color_sync_matches_the_original() {
    let mut cases = Vec::new();
    for device_context in [1, 7] {
        for (port_seed, table_seed) in [(1234, 1234), (0, 1234), (5, -5), (-5, -5)] {
            cases.push(SyncCase {
                device_context,
                port_seed,
                table_seed,
                count: 0,
            });
        }
    }
    assert_sync_matches("GRPort_ColorSync", &cases, |system, port, table, _case| {
        grport_color_sync(system, port, table);
    });
}

#[test]
fn wing_set_dib_colours_matches_the_original() {
    let cases: Vec<SyncCase> = [0, 1, 17, 255, 256]
        .into_iter()
        .map(|count| SyncCase {
            device_context: 3,
            port_seed: 0,
            table_seed: 40,
            count,
        })
        .collect();
    assert_sync_matches(
        "wing_set_dib_colours",
        &cases,
        |system, port, table, case| {
            wing_set_dib_colours(system, port.window, table, 0, case.count);
        },
    );
}
