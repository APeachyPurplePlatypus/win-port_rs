//! The drawing library's colour tables, held as the original's records: a logical palette
//! of 256 colours, the handle of the system's palette made from it, and a seed that changes
//! whenever the colours do. A port's surface takes a table's colours when the seed differs
//! from the one it took last.

use colonization_rules::color_tables::ctable_reseed;
use colonization_rules::drawing::Port;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::random::RandomGenerator;
use colonization_rules::window_ref::{ColorTable, WindowRef};

use crate::memory::{moved_by, Memory};
use crate::surfaces::DrawingSystem;

/// How many colours a table, a palette and a bitmap have.
pub const COLOUR_COUNT: usize = 0x100;
/// The bytes of a colour table's record.
pub const CTABLE_BYTES: usize = 0x41e;
/// Where a table's colours start: after the logical palette's version and count.
const ENTRIES_AT: i32 = 4;
const ENTRY_BYTES: i32 = 4;
const RED_AT: i32 = 0;
const GREEN_AT: i32 = 1;
const BLUE_AT: i32 = 2;
const FLAGS_AT: i32 = 3;
const SYSTEM_PALETTE_AT: i32 = 0x404;
const SEED_AT: i32 = 0x406;
/// A colour's flags: the system's own, which the game's colours do not shadow, and one of
/// the game's.
const RESERVED_COLOUR: u8 = 1;
const COLOUR_OF_THE_GAME: u8 = 4;
/// The palette mode of a screen that shows its colours through a palette.
const PALETTE_SCREEN: i16 = 1;
/// The bytes of a colour in a picture: red, green and blue.
const PICTURE_COLOUR_BYTES: i32 = 3;

/// A colour of a palette: its red, green and blue, and how the system treats it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PaletteEntry {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub flags: u8,
}

/// A colour of a bitmap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// The original's `ctable_seed`: the number a table's colours were last changed with.
pub fn ctable_seed(memory: &Memory, table: FarPointer) -> i16 {
    read_word(memory, table, SEED_AT, "ctable_seed")
}

/// The original's `MSSetCTEntry`: sets a colour of a table, flagged as the system's own
/// where the system keeps the same colour at either end of the table.
pub fn mssetctentry(system: &mut DrawingSystem, table: FarPointer, index: i16, colour: Rgb) {
    const ROUTINE: &str = "MSSetCTEntry";
    let memory = &mut system.memory;
    let entry = entry_place(table, index);
    memory.set_byte(moved_by(entry, RED_AT), colour.red, ROUTINE);
    memory.set_byte(moved_by(entry, GREEN_AT), colour.green, ROUTINE);
    memory.set_byte(moved_by(entry, BLUE_AT), colour.blue, ROUTINE);
    memory.set_byte(moved_by(entry, FLAGS_AT), COLOUR_OF_THE_GAME, ROUTINE);
    let reserved = system.reserved_colour_count;
    let lowest = 0..reserved;
    let highest = (COLOUR_COUNT as i16).wrapping_sub(reserved)..COLOUR_COUNT as i16;
    let is_the_systems = lowest
        .chain(highest)
        .any(|other| entry_colour(memory, table, other, ROUTINE) == colour);
    if is_the_systems {
        memory.set_byte(moved_by(entry, FLAGS_AT), RESERVED_COLOUR, ROUTINE);
    }
}

/// The original's `CTable_Fill`: sets `count` colours of a table from `start` on, as many
/// as fit, from a picture's colours of three bytes each, then has the system's palette take
/// them.
pub fn ctable_fill(
    system: &mut DrawingSystem,
    random: &mut RandomGenerator,
    table: FarPointer,
    start: i16,
    count: i16,
    colours: FarPointer,
) {
    let count = count_that_fits(start, count);
    let mut colour = colours;
    let mut index = start;
    while start.wrapping_add(count) > index {
        let picture_colour = read_picture_colour(&system.memory, colour);
        mssetctentry(system, table, index, picture_colour);
        colour = moved_by(colour, PICTURE_COLOUR_BYTES);
        index = index.wrapping_add(1);
    }
    ctable_update_pal(system, random, table, start, count);
}

/// The original's `CTable_UpdatePal`: has the system's palette of a table take `count` of
/// its colours from `start` on, as many as fit, and gives the table a new seed.
pub fn ctable_update_pal(
    system: &mut DrawingSystem,
    random: &mut RandomGenerator,
    table: FarPointer,
    start: i16,
    count: i16,
) {
    let count = count_that_fits(start, count);
    let palette = read_word(&system.memory, table, SYSTEM_PALETTE_AT, "CTable_UpdatePal") as u16;
    msupdate_palette(system, table, palette, start, count);
    let mut seeded = ColorTable {
        palette,
        seed: ctable_seed(&system.memory, table),
    };
    ctable_reseed(&mut seeded, random);
    write_word(
        &mut system.memory,
        table,
        SEED_AT,
        seeded.seed,
        "CTable_Reseed",
    );
}

/// The original's `MSUpdatePalette`: on a screen that shows its colours through a palette,
/// has a system palette take `count` of a table's colours from `start` on.
pub fn msupdate_palette(
    system: &mut DrawingSystem,
    table: FarPointer,
    palette: u16,
    start: i16,
    count: i16,
) {
    if system.palette_mode != PALETTE_SCREEN {
        return;
    }
    let count =
        usize::try_from(count).unwrap_or_else(|_| panic!("`MSUpdatePalette` sets {count} colours"));
    let entries: Vec<PaletteEntry> = (0..count)
        .map(|offset| read_entry(&system.memory, table, start.wrapping_add(offset as i16)))
        .collect();
    system.set_palette_entries(palette, start, &entries);
}

/// The original's `palette_get_entry_rgb`: a colour of a table.
pub fn palette_get_entry_rgb(memory: &Memory, table: FarPointer, index: i16) -> Rgb {
    entry_colour(memory, table, index, "palette_get_entry_rgb")
}

/// The original's `palette_entry_rgb`: [`palette_get_entry_rgb`], by another way in.
pub fn palette_entry_rgb(memory: &Memory, table: FarPointer, index: i16) -> Rgb {
    palette_get_entry_rgb(memory, table, index)
}

/// The original's `wing_set_dib_colours`: has the bitmap of a surface take `count` of a
/// table's colours from `start` on.
pub fn wing_set_dib_colours(
    system: &mut DrawingSystem,
    surface: WindowRef,
    table: FarPointer,
    start: i16,
    count: i16,
) {
    const ROUTINE: &str = "wing_set_dib_colours";
    let mut colours_to_send = [None; COLOUR_COUNT];
    let mut index = start;
    while start.wrapping_add(count) > index {
        let place = usize::try_from(index)
            .ok()
            .filter(|&place| place < COLOUR_COUNT)
            .unwrap_or_else(|| panic!("`{ROUTINE}` keeps colour {index}, outside its 256"));
        colours_to_send[place] = Some(palette_entry_rgb(&system.memory, table, index));
        index = index.wrapping_add(1);
    }
    let count =
        usize::try_from(count).unwrap_or_else(|_| panic!("`{ROUTINE}` sends {count} colours"));
    // The original sends its colours from the first of its 256, wherever it began keeping
    // them; it is only ever asked to begin at the first.
    let colours: Vec<Rgb> = colours_to_send[..count]
        .iter()
        .enumerate()
        .map(|(place, colour)| {
            colour
                .unwrap_or_else(|| panic!("`{ROUTINE}` sends colour {place}, which it never kept"))
        })
        .collect();
    let device_context = system.record(surface, ROUTINE).device_context;
    system.set_bitmap_colours(device_context, start, &colours);
}

/// The original's `set_all_dib_colours`: has the bitmap of a surface take all a table's
/// colours.
pub fn set_all_dib_colours(system: &mut DrawingSystem, surface: WindowRef, table: FarPointer) {
    wing_set_dib_colours(system, surface, table, 0, COLOUR_COUNT as i16);
}

/// The original's `GRPort_ColorSync`: has a port's surface take a table's colours, where
/// the table changed since the surface last took them.
pub fn grport_color_sync(system: &mut DrawingSystem, port: &mut Port, table: FarPointer) {
    if ctable_seed(&system.memory, table) == port.color_seed {
        return;
    }
    set_all_dib_colours(system, port.window, table);
    port.color_seed = ctable_seed(&system.memory, table);
}

/// How many of `count` colours from `start` on fit a table.
fn count_that_fits(start: i16, count: i16) -> i16 {
    let colour_count = COLOUR_COUNT as i16;
    if start.wrapping_add(count) > colour_count {
        colour_count.wrapping_sub(start)
    } else {
        count
    }
}

fn entry_place(table: FarPointer, index: i16) -> FarPointer {
    moved_by(table, ENTRIES_AT + ENTRY_BYTES * i32::from(index))
}

fn entry_colour(memory: &Memory, table: FarPointer, index: i16, routine: &str) -> Rgb {
    let entry = entry_place(table, index);
    Rgb {
        red: memory.byte_at(moved_by(entry, RED_AT), routine),
        green: memory.byte_at(moved_by(entry, GREEN_AT), routine),
        blue: memory.byte_at(moved_by(entry, BLUE_AT), routine),
    }
}

fn read_entry(memory: &Memory, table: FarPointer, index: i16) -> PaletteEntry {
    const ROUTINE: &str = "MSUpdatePalette";
    let colour = entry_colour(memory, table, index, ROUTINE);
    let flags_place = moved_by(entry_place(table, index), FLAGS_AT);
    PaletteEntry {
        red: colour.red,
        green: colour.green,
        blue: colour.blue,
        flags: memory.byte_at(flags_place, ROUTINE),
    }
}

fn read_picture_colour(memory: &Memory, colour: FarPointer) -> Rgb {
    const ROUTINE: &str = "CTable_Fill";
    Rgb {
        red: memory.byte_at(colour, ROUTINE),
        green: memory.byte_at(moved_by(colour, 1), ROUTINE),
        blue: memory.byte_at(moved_by(colour, 2), ROUTINE),
    }
}

fn read_word(memory: &Memory, table: FarPointer, offset: i32, routine: &str) -> i16 {
    let low = memory.byte_at(moved_by(table, offset), routine);
    let high = memory.byte_at(moved_by(table, offset + 1), routine);
    i16::from_le_bytes([low, high])
}

fn write_word(memory: &mut Memory, table: FarPointer, offset: i32, word: i16, routine: &str) {
    let [low, high] = word.to_le_bytes();
    memory.set_byte(moved_by(table, offset), low, routine);
    memory.set_byte(moved_by(table, offset + 1), high, routine);
}
