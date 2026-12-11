//! Reading a file of text a line at a time.

use crate::files::{read_file_1040_a84d, DiskFile};
use crate::host::FileSystem;
use crate::text::{append_text, terminated_text, TERMINATOR};
use crate::text_edit::strip_char;

/// The most characters a line keeps; the rest of a longer line is left for the next read.
pub const LONGEST_LINE: usize = 255;

const NEWLINE: u8 = b'\n';
const CARRIAGE_RETURN: u8 = b'\r';
/// A byte that ends a line as if the file ended there.
const END_OF_FILE_MARK: u8 = 0xff;

/// The original's `read_line_1040_6141`: reads one line of the file into `line`, one byte at
/// a time, up to a newline, a 0xff byte or [`LONGEST_LINE`] characters, and takes carriage
/// returns out of it. Gives whether every read worked; when one fails, `line` holds what was
/// read before it, without the zero byte that would end it.
pub fn read_line_1040_6141(files: &mut impl FileSystem, file: &DiskFile, line: &mut [u8]) -> bool {
    put_line_byte(line, 0, TERMINATOR);
    let mut length = 0;
    let Some(mut character) = read_one_byte(files, file) else {
        return false;
    };
    while character != END_OF_FILE_MARK && character != NEWLINE && length < LONGEST_LINE {
        put_line_byte(line, length, character);
        length += 1;
        let Some(next_character) = read_one_byte(files, file) else {
            return false;
        };
        character = next_character;
    }
    put_line_byte(line, length, TERMINATOR);
    strip_char(line, NEWLINE);
    strip_char(line, CARRIAGE_RETURN);
    true
}

fn read_one_byte(files: &mut impl FileSystem, file: &DiskFile) -> Option<u8> {
    let mut byte = [0];
    let has_read = read_file_1040_a84d(files, file, &mut byte) != 0;
    has_read.then_some(byte[0])
}

fn put_line_byte(line: &mut [u8], position: usize, byte: u8) {
    assert!(
        position < line.len(),
        "read_line_1040_6141 writes byte {position} of a line of {} bytes",
        line.len()
    );
    line[position] = byte;
}

/// The original's `read_text_line_1040_a89b`: reads a line of a file of text, at most
/// `most` bytes and a zero byte after them, and answers 0 where that failed.
pub fn read_text_line_1040_a89b(
    files: &mut impl FileSystem,
    file: &DiskFile,
    line: &mut [u8],
    most: i16,
) -> i16 {
    files.read_text_line(file, line, most)
}

/// The most bytes of a line a paragraph is read a line at a time with.
const LONGEST_PARAGRAPH_LINE: i16 = 0xff;
const PARAGRAPH_LINE_BYTES: usize = LONGEST_PARAGRAPH_LINE as usize + 1;
/// The count of a paragraph's bytes at which no more lines are read.
const MOST_PARAGRAPH_BYTES_COUNTED: i16 = 0x1ff;
/// A line that begins with this is left out of a paragraph.
const LEFT_OUT_LINE_MARK: u8 = b'@';
const LINE_JOIN: &[u8] = b" ";

/// The original's `read_text_paragraph`: joins the lines of a file of text that follow,
/// each with a space after it, up to the first empty line or the first line the reader
/// fails at, leaving out lines that begin with `@`. No line is read once the lines' bytes
/// past the first of each come to `0x1ff`.
///
/// Panics where the paragraph would not fit `paragraph`: the original writes on past the
/// buffer its caller gives, and no file of the game has been shown to make it.
pub fn read_text_paragraph(files: &mut impl FileSystem, file: &DiskFile, paragraph: &mut [u8]) {
    const ROUTINE: &str = "read_text_paragraph";

    paragraph[0] = TERMINATOR;
    let mut line = [TERMINATOR; PARAGRAPH_LINE_BYTES];
    let mut counted: i16 = 0;
    let mut has_line = read_paragraph_line(files, file, &mut line);
    while has_line && line[0] != TERMINATOR && counted < MOST_PARAGRAPH_BYTES_COUNTED {
        if line[0] != LEFT_OUT_LINE_MARK {
            let text = terminated_text(&line, 0, ROUTINE);
            append_text(paragraph, text, ROUTINE);
            append_text(paragraph, LINE_JOIN, ROUTINE);
            counted = counted.wrapping_add(text.len() as i16 - 1);
        }
        has_line = read_paragraph_line(files, file, &mut line);
    }
}

/// Reads a line of a paragraph and answers whether that worked, as the original does from
/// the low byte of the reader's answer alone.
fn read_paragraph_line(files: &mut impl FileSystem, file: &DiskFile, line: &mut [u8]) -> bool {
    read_text_line_1040_a89b(files, file, line, LONGEST_PARAGRAPH_LINE) as u8 != 0
}
