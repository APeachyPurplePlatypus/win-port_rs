//! Reading a file of text a line at a time.

use crate::files::{read_file_1040_a84d, DiskFile};
use crate::host::FileSystem;
use crate::text::TERMINATOR;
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
