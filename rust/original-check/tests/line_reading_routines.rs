//! Reading a file of text a line at a time gives the same results as the original routine.
//!
//! Nothing is worked out from the bytes read, so nothing is left out for the oracle's wider
//! `int`.

use colonization_rules::files::DiskFile;
use colonization_rules::host::FileSystem;
use colonization_rules::line_reading::{read_line_1040_6141, LONGEST_LINE};
use original_check::assert_matches_original;

/// These match `oracle/groups/line_reading.c`.
const SCRIPT_BYTES: usize = 300;
const LINE_BYTES: usize = 260;
const UNTOUCHED_LINE_BYTE: u8 = 0x5a;

const FILLER: u8 = b'z';

/// A file whose reads hand out the script's bytes in turn, the read numbered
/// `failing_read` failing.
struct ScriptedFile {
    script: Vec<u8>,
    position: usize,
    failing_read: usize,
    reads_asked: i16,
}

impl FileSystem for ScriptedFile {
    fn open_file(&mut self, _name: &[u8], _file: &mut DiskFile) -> i16 {
        unreachable!("read_line_1040_6141 opens no file")
    }

    fn create_file(&mut self, _name: &[u8], _file: &mut DiskFile) -> i16 {
        unreachable!("read_line_1040_6141 makes no file")
    }

    fn close_file(&mut self, _file: &mut DiskFile) -> i16 {
        unreachable!("read_line_1040_6141 closes no file")
    }

    fn read_file(&mut self, _file: &DiskFile, buffer: &mut [u8]) -> i16 {
        let read_number = self.reads_asked as usize;
        self.reads_asked += 1;
        if read_number == self.failing_read {
            return 0;
        }
        let end = self.position + buffer.len();
        buffer.copy_from_slice(&self.script[self.position..end]);
        self.position = end;
        1
    }

    fn write_file(&mut self, _file: &DiskFile, _bytes: &[u8]) -> i16 {
        unreachable!("read_line_1040_6141 writes no file")
    }

    fn seek_file(&mut self, _file: &DiskFile, _offset: i32) -> i16 {
        unreachable!("read_line_1040_6141 moves in no file")
    }

    fn file_size(&mut self, _file: &DiskFile) -> i32 {
        unreachable!("read_line_1040_6141 asks no file's size")
    }

    fn read_text_line(&mut self, _file: &DiskFile, _line: &mut [u8], _most: i16) -> i16 {
        unreachable!("read_line_1040_6141 reads no line of text")
    }
}

fn script_starting(bytes: &[u8]) -> Vec<u8> {
    let mut script = bytes.to_vec();
    script.resize(SCRIPT_BYTES, FILLER);
    script
}

/// Lines ended by a newline, by a carriage return and a newline, by a 0xff byte, and not at
/// all; an empty line; carriage returns one after another and inside the line; a zero byte
/// inside the line; bytes above 0x7f; and lines one shorter than, as long as, and longer
/// than the longest kept.
fn scripts() -> Vec<Vec<u8>> {
    let mut scripts = [
        &b"abc\nnext"[..],
        b"abc\r\nnext",
        b"abc\xffnext",
        b"\n",
        b"\r\n",
        b"\r\r\rx\r\n",
        b"a\rb\r\rc\n",
        b"ab\0cd\n",
        b"\x80\xfe\x7f\x01\n",
    ]
    .map(script_starting)
    .to_vec();
    for length in [LONGEST_LINE - 1, LONGEST_LINE, LONGEST_LINE + 1] {
        let mut line = vec![b'q'; length];
        line.push(b'\n');
        scripts.push(script_starting(&line));
    }
    scripts.push(vec![FILLER; SCRIPT_BYTES]);
    scripts
}

/// Each script with the first read failing, a read in the middle of a short line, the read
/// at its end, the reads around the longest line's end, and no read failing.
#[test]
fn read_line_1040_6141_matches_the_original() {
    const FAILING_READS: [i16; 7] = [0, 1, 4, 255, 256, 257, 1000];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for script in scripts() {
        for failing_read in FAILING_READS {
            oracle_input.extend(failing_read.to_le_bytes());
            oracle_input.extend(&script);

            let mut file = ScriptedFile {
                script: script.clone(),
                position: 0,
                failing_read: failing_read as usize,
                reads_asked: 0,
            };
            let mut line = [UNTOUCHED_LINE_BYTE; LINE_BYTES];
            let has_read = read_line_1040_6141(&mut file, &DiskFile::default(), &mut line);
            ported_results.push(u8::from(has_read));
            ported_results.extend(file.reads_asked.to_le_bytes());
            ported_results.extend(line);
        }
    }
    assert_matches_original("read_line_1040_6141", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "read_line_1040_6141 writes byte 10 of a line of 10 bytes")]
fn a_line_too_long_for_its_buffer_is_refused() {
    let mut file = ScriptedFile {
        script: vec![FILLER; SCRIPT_BYTES],
        position: 0,
        failing_read: usize::MAX,
        reads_asked: 0,
    };
    read_line_1040_6141(&mut file, &DiskFile::default(), &mut [0; 10]);
}
