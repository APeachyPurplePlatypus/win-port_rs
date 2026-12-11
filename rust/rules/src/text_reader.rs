//! Reading a loaded text file a line at a time, and a line a field at a time.
//!
//! The game's settings and messages come from text files held whole in memory. A line is
//! copied into one shared buffer and tidied there; its fields, separated by commas, are
//! copied one by one into a second shared buffer.

use crate::far_pointer::FarPointer;
use crate::host::Resources;
use crate::message_arguments::{set_name_slot, MessageArguments};
use crate::system_resources::{
    mslock_resource_1040_a99c, msrelease_resource_1040_a9d8, msunlock_resource_1040_a9bc,
    resource_find_1040_a976, ResourceKind, ResourceRef,
};
use crate::text::{strings_store, terminated_text, text_close, TextPool, TERMINATOR};
use crate::text_edit::{fileio_purge_all_spaces, stoi};

/// How many bytes the game keeps for the text it has loaded.
pub const LOADED_TEXT_BYTES: usize = 4096;

/// How many bytes each of the two shared buffers holds.
pub const READER_BUFFER_BYTES: usize = 80;

const LONGEST_LINE: usize = READER_BUFFER_BYTES - 1;
const NEWLINE: u8 = b'\n';
const FIELD_SEPARATOR: u8 = b',';
const WRITTEN_SPACE: u8 = b'_';
const SPACE: u8 = b' ';

/// Where the game is in the text file it has loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextReader {
    /// The file's bytes as loaded.
    pub loaded_text: Vec<u8>,
    /// The place in `loaded_text` the next line starts at.
    pub read_position: usize,
    /// The line last read, ended by a zero byte.
    pub line: [u8; READER_BUFFER_BYTES],
    /// The place the next field starts at: in `line`, or in `loaded_text` from when a
    /// text is loaded until its first line is read.
    pub line_cursor: usize,
    pub reads_fields_from_loaded_text: bool,
    /// The field last read, ended by a zero byte.
    pub field: [u8; READER_BUFFER_BYTES],
}

impl TextReader {
    /// The reader before any file is loaded.
    pub fn empty() -> TextReader {
        TextReader {
            loaded_text: Vec::new(),
            read_position: 0,
            line: [TERMINATOR; READER_BUFFER_BYTES],
            line_cursor: 0,
            reads_fields_from_loaded_text: false,
            field: [TERMINATOR; READER_BUFFER_BYTES],
        }
    }

    fn loaded_character(&self, routine: &str) -> u8 {
        *self.loaded_text.get(self.read_position).unwrap_or_else(|| {
            panic!(
                "{routine} would read byte {} of a loaded text of {} bytes",
                self.read_position,
                self.loaded_text.len()
            )
        })
    }

    fn field_character(&self, routine: &str) -> u8 {
        let (source, source_name) = if self.reads_fields_from_loaded_text {
            (&self.loaded_text[..], "loaded text")
        } else {
            (&self.line[..], "line buffer")
        };
        *source.get(self.line_cursor).unwrap_or_else(|| {
            panic!(
                "{routine} would read byte {} of the {source_name} of {} bytes",
                self.line_cursor,
                source.len()
            )
        })
    }
}

pub(crate) const TEXT_KIND: ResourceKind = ResourceKind(*b"TEXT");
const RESOURCE_NAME_BYTES: usize = 0x20;
/// What [`text_open`] gives when it did not fail.
pub const TEXT_OPENED: i16 = 0;

fn end_of_loaded_text(resource_size: u32) -> usize {
    assert!(
        (resource_size as usize) < LOADED_TEXT_BYTES,
        "text_open would end a text of {resource_size} bytes past the {LOADED_TEXT_BYTES} bytes the game keeps for it"
    );
    resource_size as usize
}

/// A text's name as the system is handed it to look the text up: copied into bytes of its
/// own, ended by a zero byte. Panics for a name too long for them, which the original
/// copies past their end.
pub(crate) fn name_to_look_up(name: &[u8], routine: &str) -> [u8; RESOURCE_NAME_BYTES] {
    assert!(
        name.len() < RESOURCE_NAME_BYTES,
        "{routine} would copy a name of {} letters into {RESOURCE_NAME_BYTES} bytes",
        name.len()
    );
    let mut name_as_looked_up = [TERMINATOR; RESOURCE_NAME_BYTES];
    name_as_looked_up[..name.len()].copy_from_slice(name);
    name_as_looked_up
}

/// The original's `text_open`: loads the text the game's resources hold under a name over
/// the text loaded before, ends it with a zero byte, and has lines and fields read from
/// its start. What the text loaded before held past the new text's end stays. The answer
/// is 0 whether the text was loaded or not: with no name, with no such resource, or with
/// one the system cannot hold in place, nothing is loaded.
///
/// The original takes a second value that it does not read, and notes the resource and
/// the place of its bytes in two globals no routine reads; the port has neither.
///
/// Panics for a name that does not fit the 32 bytes the original copies it into, and for
/// a text that does not fit the bytes the game keeps for the loaded text with its ending.
pub fn text_open(
    reader: &mut TextReader,
    resources: &mut impl Resources,
    name: Option<&[u8]>,
) -> i16 {
    let Some(name) = name else {
        return TEXT_OPENED;
    };
    let mut name_as_looked_up = name_to_look_up(name, "text_open");
    let resource = resource_find_1040_a976(resources, &TEXT_KIND, &mut name_as_looked_up);
    if resource == ResourceRef::NONE {
        return TEXT_OPENED;
    }
    let place = mslock_resource_1040_a99c(resources, resource);
    if place == FarPointer::NONE {
        return TEXT_OPENED;
    }
    reader.loaded_text.resize(LOADED_TEXT_BYTES, TERMINATOR);
    let copied = end_of_loaded_text(resources.resource_size(resource));
    resources.copy_resource_bytes(place, &mut reader.loaded_text[..copied]);
    let end = end_of_loaded_text(resources.resource_size(resource));
    reader.loaded_text[end] = TERMINATOR;
    reader.read_position = 0;
    reader.line_cursor = 0;
    reader.reads_fields_from_loaded_text = true;
    msunlock_resource_1040_a9bc(resources, resource);
    msrelease_resource_1040_a9d8(resources, resource);
    TEXT_OPENED
}

const TEXT_FOUND: i16 = 0;
const TEXT_NOT_FOUND: i16 = 1;

/// The original's `text_search`: loads the text the game's resources hold under a name
/// and reads its lines up to the one numbered `line`, counting from nought, which is then
/// in the line buffer; below nought no line is read. The answer is 0, as [`text_open`]
/// never says the text was not loaded: where it was not, the lines are read from the text
/// loaded before.
pub fn text_search(
    reader: &mut TextReader,
    resources: &mut impl Resources,
    name: Option<&[u8]>,
    line: i16,
) -> i16 {
    if text_open(reader, resources, name) != TEXT_OPENED {
        text_close();
        return TEXT_NOT_FOUND;
    }
    for _ in 0..=line {
        text_get(reader);
    }
    text_close();
    TEXT_FOUND
}

const GREAT_TEXTS: &[u8] = b"GREAT";

/// The original's `great`: sets one of the names for the next message to a line of the
/// text the game's resources hold under `GREAT` followed by `name`: the line numbered
/// `line`, counting from nought. Below nought no line is read and the name set is the
/// name the text was looked up under.
pub fn great(
    reader: &mut TextReader,
    arguments: &mut MessageArguments,
    resources: &mut impl Resources,
    slot: i16,
    name: &[u8],
    line: i16,
) {
    let resource_name = [GREAT_TEXTS, name].concat();
    let mut name_for_slot = resource_name.clone();
    if text_open(reader, resources, Some(&resource_name)) == TEXT_OPENED {
        for _ in 0..=line {
            name_for_slot = text_get(reader).to_vec();
        }
    }
    set_name_slot(arguments, slot, &name_for_slot);
    text_close();
}

const MEEKNESS_TEXT: &[u8] = b"MEEKNESS";

/// The original's `meek`: sets one of the names for the next message to the first line of
/// the text the game's resources hold under `MEEKNESS`, or to its second.
pub fn meek(
    reader: &mut TextReader,
    arguments: &mut MessageArguments,
    resources: &mut impl Resources,
    slot: i16,
    takes_first_line: bool,
) {
    let last_line = if takes_first_line { 0 } else { 1 };
    text_search(reader, resources, Some(MEEKNESS_TEXT), last_line);
    let name_for_slot = terminated_text(&reader.line, 0, "meek").to_vec();
    set_name_slot(arguments, slot, &name_for_slot);
    text_close();
}

/// The original's `text_get`: reads the next line of the loaded text into the line buffer,
/// without the blanks at its ends and with every underscore turned into a space, and gives
/// the line. The first field to be read is then the line's first.
///
/// A line longer than the buffer is cut, and the character it is cut at is lost: the next
/// line starts one character further on.
///
/// Panics when the line runs past the end of the loaded text.
pub fn text_get(reader: &mut TextReader) -> &[u8] {
    const ROUTINE: &str = "text_get";

    let mut length = 0;
    loop {
        let character = reader.loaded_character(ROUTINE);
        let is_line_over = character == NEWLINE || character == TERMINATOR;
        if is_line_over || length == LONGEST_LINE {
            break;
        }
        reader.line[length] = character;
        length += 1;
        reader.read_position += 1;
    }
    reader.line[length] = TERMINATOR;
    reader.read_position += 1;
    reader.reads_fields_from_loaded_text = false;

    fileio_purge_all_spaces(&mut reader.line);
    let tidied_length = terminated_text(&reader.line, 0, ROUTINE).len();
    for character in &mut reader.line[..tidied_length] {
        if *character == WRITTEN_SPACE {
            *character = SPACE;
        }
    }
    reader.line_cursor = 0;
    &reader.line[..tidied_length]
}

/// The original's `text_item_get`: reads the line's next field, up to a comma or the end
/// of the line, into the field buffer without the blanks at its ends, and gives the field.
/// At the end of the line every further field is empty.
///
/// Panics when the line has no end inside its buffer.
pub fn text_item_get(reader: &mut TextReader) -> &[u8] {
    const ROUTINE: &str = "text_item_get";

    let mut length = 0;
    loop {
        let character = reader.field_character(ROUTINE);
        if character == TERMINATOR {
            break;
        }
        reader.line_cursor += 1;
        if character == FIELD_SEPARATOR {
            break;
        }
        reader.field[length] = character;
        length += 1;
    }
    reader.field[length] = TERMINATOR;
    fileio_purge_all_spaces(&mut reader.field);
    terminated_text(&reader.field, 0, ROUTINE)
}

/// The original's `text_item_number`: reads the line's next field and gives the number it
/// spells, as [`stoi`] reads it.
pub fn text_item_number(reader: &mut TextReader) -> i16 {
    text_item_get(reader);
    stoi(&reader.field)
}

/// The original's `text_item_binary`: reads the line's next field and gives the low eight
/// bits of the number its leading binary digits spell, 0 when it has none.
pub fn text_item_binary(reader: &mut TextReader) -> u8 {
    text_item_get(reader)
        .iter()
        .map_while(|character| match character {
            b'0' => Some(0),
            b'1' => Some(1),
            _ => None,
        })
        .fold(0, |number: u8, digit| {
            number.wrapping_mul(2).wrapping_add(digit)
        })
}

/// The original's `text_string`: reads the next line of the loaded text, stores it in the
/// pool and gives its number there.
pub fn text_string(reader: &mut TextReader, pool: &mut TextPool) -> i16 {
    text_get(reader);
    strings_store(pool, &reader.line)
}

/// The original's `text_item_string`: reads the line's next field, stores it in the pool
/// and gives its number there.
pub fn text_item_string(reader: &mut TextReader, pool: &mut TextPool) -> i16 {
    text_item_get(reader);
    strings_store(pool, &reader.field)
}

/// The original's `text_buf_seek_end`: leaves no field of the line to be read.
pub fn text_buf_seek_end(reader: &mut TextReader) {
    reader.reads_fields_from_loaded_text = false;
    reader.line_cursor = terminated_text(&reader.line, 0, "text_buf_seek_end").len();
}
