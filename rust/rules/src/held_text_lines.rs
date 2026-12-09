//! Reading a text held in memory a line at a time, as the game's message boxes do.

use crate::far_pointer::FarPointer;
use crate::text::TERMINATOR;

/// How many bytes the shared line buffer holds.
pub const HELD_LINE_BYTES: usize = 256;

const LONGEST_LINE: usize = HELD_LINE_BYTES - 1;
const NEWLINE: u8 = b'\n';

/// Which text the game is reading lines of, and how far it has read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldTextLines {
    /// Where the text being read is held; none before any is read.
    pub text_place: FarPointer,
    /// The place in the text the next line starts at.
    pub cursor: usize,
    /// The line last read, ended by a zero byte.
    pub line: [u8; HELD_LINE_BYTES],
}

impl HeldTextLines {
    /// The reader before any text is read.
    pub const EMPTY: HeldTextLines = HeldTextLines {
        text_place: FarPointer::NONE,
        cursor: 0,
        line: [TERMINATOR; HELD_LINE_BYTES],
    };
}

fn text_byte(text: &[u8], position: usize) -> u8 {
    *text.get(position).unwrap_or_else(|| {
        panic!(
            "read_line reads byte {position} of a text of {} bytes",
            text.len()
        )
    })
}

/// The original's `read_line`: copies the next line of the text held at `text_place`,
/// whose bytes are `text`, into the line buffer and gives the buffer. Asking for a text other
/// than the last starts it from its beginning; asking for the same text again goes on where
/// the last line ended. Gives none when there is no text, and an emptied buffer once the zero
/// byte that ends the text has been passed.
///
/// A line longer than the buffer is cut, and the character it is cut at is lost: the next
/// line starts one character further on.
pub fn read_line<'reader>(
    reader: &'reader mut HeldTextLines,
    text_place: FarPointer,
    text: &[u8],
) -> Option<&'reader [u8; HELD_LINE_BYTES]> {
    reader.line[0] = TERMINATOR;
    if reader.text_place != text_place {
        reader.cursor = 0;
        reader.text_place = text_place;
    } else if text_place != FarPointer::NONE {
        let last_byte_passed = reader
            .cursor
            .checked_sub(1)
            .map(|position| text_byte(text, position))
            .unwrap_or_else(|| panic!("read_line reads the byte before the text"));
        if last_byte_passed == TERMINATOR {
            return Some(&reader.line);
        }
    }
    if text_place == FarPointer::NONE {
        return None;
    }
    let mut length = 0;
    while length < LONGEST_LINE {
        let character = text_byte(text, reader.cursor);
        if character == NEWLINE || character == TERMINATOR {
            break;
        }
        reader.line[length] = character;
        length += 1;
        reader.cursor += 1;
    }
    reader.line[length] = TERMINATOR;
    reader.cursor += 1;
    Some(&reader.line)
}
