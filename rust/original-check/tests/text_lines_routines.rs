//! Reading a line of a file of text through the system gives the same results as the
//! original routine.
//!
//! Nothing is worked out from the numbers given, so nothing is left out for the oracle's
//! wider `int`.

use colonization_rules::files::DiskFile;
use colonization_rules::host::FileSystem;
use colonization_rules::line_reading::read_text_line_1040_a89b;
use original_check::assert_matches_original;

/// These match `oracle/groups/text_lines.c`.
const GIVEN_TEXT_BYTES: usize = 8;
const LINE_BYTES: usize = 16;
const UNTOUCHED_LINE_BYTE: u8 = 0x5a;

/// A file of text whose line reader notes what it was given, puts the case's text where the
/// line goes and answers the case's answer.
struct TextLineFile {
    text: [u8; GIVEN_TEXT_BYTES],
    answer: i16,
    noted_handle: i16,
    noted_most: i16,
}

impl FileSystem for TextLineFile {
    fn open_file(&mut self, _name: &[u8], _file: &mut DiskFile) -> i16 {
        unreachable!("read_text_line_1040_a89b opens no file")
    }

    fn create_file(&mut self, _name: &[u8], _file: &mut DiskFile) -> i16 {
        unreachable!("read_text_line_1040_a89b makes no file")
    }

    fn close_file(&mut self, _file: &mut DiskFile) -> i16 {
        unreachable!("read_text_line_1040_a89b closes no file")
    }

    fn read_file(&mut self, _file: &DiskFile, _buffer: &mut [u8]) -> i16 {
        unreachable!("read_text_line_1040_a89b reads no bytes but a line's")
    }

    fn write_file(&mut self, _file: &DiskFile, _bytes: &[u8]) -> i16 {
        unreachable!("read_text_line_1040_a89b writes no file")
    }

    fn seek_file(&mut self, _file: &DiskFile, _offset: i32) -> i16 {
        unreachable!("read_text_line_1040_a89b moves in no file")
    }

    fn file_size(&mut self, _file: &DiskFile) -> i32 {
        unreachable!("read_text_line_1040_a89b asks no file's size")
    }

    fn read_text_line(&mut self, file: &DiskFile, line: &mut [u8], most: i16) -> i16 {
        self.noted_handle = file.handle;
        self.noted_most = most;
        line[..GIVEN_TEXT_BYTES].copy_from_slice(&self.text);
        self.answer
    }
}

/// Files open and not, writable and not; the most at nought, one, the line buffer's and
/// either end of 16 bits; answers of nought, one and others.
#[test]
fn read_text_line_1040_a89b_matches_the_original() {
    const HANDLES: [i16; 3] = [0, 5, -1];
    const MOSTS: [i16; 5] = [0, 1, 0xff, -1, i16::MAX];
    const ANSWERS: [i16; 4] = [0, 1, -1, 2];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (place, handle) in HANDLES.into_iter().enumerate() {
        for most in MOSTS {
            for answer in ANSWERS {
                let writable = (place % 2) as i16;
                let text: [u8; GIVEN_TEXT_BYTES] =
                    std::array::from_fn(|place| (b'a' + place as u8).wrapping_add(most as u8));
                for given in [handle, writable, most, answer] {
                    oracle_input.extend(given.to_le_bytes());
                }
                oracle_input.extend(text);

                let mut files = TextLineFile {
                    text,
                    answer,
                    noted_handle: 0,
                    noted_most: 0,
                };
                let file = DiskFile { writable, handle };
                let mut line = [UNTOUCHED_LINE_BYTE; LINE_BYTES];
                let result = read_text_line_1040_a89b(&mut files, &file, &mut line, most);
                for answered in [result, files.noted_handle, files.noted_most] {
                    ported_results.extend(answered.to_le_bytes());
                }
                ported_results.extend(line);
            }
        }
    }
    assert_matches_original("read_text_line_1040_a89b", &oracle_input, &ported_results);
}
