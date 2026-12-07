//! Reading a loaded text file a line at a time, and a line a field at a time.
//!
//! The game's settings and messages come from text files held whole in memory. A line is
//! copied into one shared buffer and tidied there; its fields, separated by commas, are
//! copied one by one into a second shared buffer.

use crate::text::{strings_store, terminated_text, TextPool, TERMINATOR};
use crate::text_edit::{fileio_purge_all_spaces, stoi};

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
    /// The place in `line` the next field starts at.
    pub line_cursor: usize,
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

    fn line_character(&self, routine: &str) -> u8 {
        *self.line.get(self.line_cursor).unwrap_or_else(|| {
            panic!(
                "{routine} would read byte {} of the line buffer of {READER_BUFFER_BYTES} bytes",
                self.line_cursor
            )
        })
    }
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
        let character = reader.line_character(ROUTINE);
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
    reader.line_cursor = terminated_text(&reader.line, 0, "text_buf_seek_end").len();
}
