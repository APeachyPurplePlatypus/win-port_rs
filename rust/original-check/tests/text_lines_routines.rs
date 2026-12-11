//! Reading lines of a file of text through the system gives the same results as the
//! original routines.
//!
//! The count of a paragraph's bytes stays below 0x300, so nothing is left out for the
//! oracle's wider `int`.

use colonization_rules::files::DiskFile;
use colonization_rules::host::FileSystem;
use colonization_rules::line_reading::{read_text_line_1040_a89b, read_text_paragraph};
use original_check::assert_matches_original;

/// These match `oracle/groups/text_lines.c`.
const SCRIPTED_LINES: usize = 6;
const SCRIPTED_TEXT_BYTES: usize = 0x100;
const LINE_BYTES: usize = 0x100;
const PARAGRAPH_BYTES: usize = 0x226;
const UNTOUCHED_BYTE: u8 = 0x5a;
const PARAGRAPH_FILE_HANDLE: i16 = 7;

/// A line the reader hands out: what it answers, and the text it puts where the line goes.
#[derive(Clone)]
struct ScriptedLine {
    answer: i16,
    text: Vec<u8>,
}

impl ScriptedLine {
    fn bytes(&self) -> Vec<u8> {
        let mut bytes = self.answer.to_le_bytes().to_vec();
        bytes.extend(&self.text);
        bytes.resize(2 + SCRIPTED_TEXT_BYTES, 0);
        bytes
    }
}

/// A file of text whose line reader notes the handle and the most it was last given and
/// hands out the script's lines in turn; past the last it answers nought with an empty line.
struct ScriptedTextFile {
    script: Vec<ScriptedLine>,
    reads_asked: i16,
    noted_handle: i16,
    noted_most: i16,
}

impl ScriptedTextFile {
    fn new(script: &[ScriptedLine]) -> ScriptedTextFile {
        ScriptedTextFile {
            script: script.to_vec(),
            reads_asked: 0,
            noted_handle: 0,
            noted_most: 0,
        }
    }

    fn what_the_reader_was_given(&self) -> Vec<u8> {
        [self.reads_asked, self.noted_handle, self.noted_most]
            .into_iter()
            .flat_map(i16::to_le_bytes)
            .collect()
    }
}

impl FileSystem for ScriptedTextFile {
    fn open_file(&mut self, _name: &[u8], _file: &mut DiskFile) -> i16 {
        unreachable!("no routine checked here opens a file")
    }

    fn create_file(&mut self, _name: &[u8], _file: &mut DiskFile) -> i16 {
        unreachable!("no routine checked here makes a file")
    }

    fn close_file(&mut self, _file: &mut DiskFile) -> i16 {
        unreachable!("no routine checked here closes a file")
    }

    fn read_file(&mut self, _file: &DiskFile, _buffer: &mut [u8]) -> i16 {
        unreachable!("no routine checked here reads bytes but a line's")
    }

    fn write_file(&mut self, _file: &DiskFile, _bytes: &[u8]) -> i16 {
        unreachable!("no routine checked here writes a file")
    }

    fn seek_file(&mut self, _file: &DiskFile, _offset: i32) -> i16 {
        unreachable!("no routine checked here moves in a file")
    }

    fn file_size(&mut self, _file: &DiskFile) -> i32 {
        unreachable!("no routine checked here asks a file's size")
    }

    fn read_text_line(&mut self, file: &DiskFile, line: &mut [u8], most: i16) -> i16 {
        self.noted_handle = file.handle;
        self.noted_most = most;
        let read_number = self.reads_asked as usize;
        self.reads_asked += 1;
        let Some(given) = self.script.get(read_number) else {
            line[0] = 0;
            return 0;
        };
        line[..given.text.len()].copy_from_slice(&given.text);
        line[given.text.len()] = 0;
        given.answer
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
                let line_given = ScriptedLine {
                    answer,
                    text: (0..7).map(|letter| b'a' + letter + place as u8).collect(),
                };
                for given in [handle, writable, most] {
                    oracle_input.extend(given.to_le_bytes());
                }
                oracle_input.extend(line_given.bytes());

                let mut files = ScriptedTextFile::new(&[line_given]);
                let file = DiskFile { writable, handle };
                let mut line = [UNTOUCHED_BYTE; LINE_BYTES];
                let result = read_text_line_1040_a89b(&mut files, &file, &mut line, most);
                ported_results.extend(result.to_le_bytes());
                ported_results.extend(files.what_the_reader_was_given());
                ported_results.extend(line);
            }
        }
    }
    assert_matches_original("read_text_line_1040_a89b", &oracle_input, &ported_results);
}

struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % sides
    }

    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.roll(choices.len() as u32) as usize]
    }
}

/// A line of letters of a length the dice choose, empty at times, now and then left out of
/// the paragraph by its first letter, and answered with nought, one, a number whose low byte
/// is nought, or another.
fn scripted_line(dice: &mut Dice) -> ScriptedLine {
    let length = dice.pick(&[0, 1, 2, 9, 60, 120, 200, 255]);
    let mut text: Vec<u8> = (0..length).map(|_| b'a' + dice.roll(26) as u8).collect();
    if length > 0 && dice.roll(5) == 0 {
        text[0] = b'@';
    }
    let answer = dice.pick(&[1, 1, 1, 1, 1, 0, 0x100, -1, 7]);
    ScriptedLine { answer, text }
}

/// The bytes the paragraph of a script takes, with the zero byte after it, as the original
/// writes it.
fn paragraph_bytes(script: &[ScriptedLine]) -> usize {
    let mut written = 0;
    let mut counted = 0;
    for line in script {
        if line.answer as u8 == 0 || line.text.is_empty() || counted >= 0x1ff {
            break;
        }
        if line.text[0] != b'@' {
            written += line.text.len() + 1;
            counted += line.text.len() - 1;
        }
    }
    written + 1
}

/// Scripts of lines of every length and answer, which end the paragraph by an empty line,
/// a failed read, the count of its bytes, or the end of the script. Left out: scripts
/// whose paragraph would not fit the caller's buffer, where the port stops.
#[test]
fn read_text_paragraph_matches_the_original() {
    const CASES: usize = 2000;

    let mut dice = Dice(0x7a4a);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut checked = 0;
    while checked < CASES {
        let script: Vec<ScriptedLine> = (0..SCRIPTED_LINES)
            .map(|_| scripted_line(&mut dice))
            .collect();
        if paragraph_bytes(&script) > PARAGRAPH_BYTES {
            continue;
        }
        checked += 1;
        oracle_input.extend(script.iter().flat_map(ScriptedLine::bytes));

        let mut files = ScriptedTextFile::new(&script);
        let file = DiskFile {
            writable: 0,
            handle: PARAGRAPH_FILE_HANDLE,
        };
        let mut paragraph = [UNTOUCHED_BYTE; PARAGRAPH_BYTES];
        read_text_paragraph(&mut files, &file, &mut paragraph);
        ported_results.extend(files.what_the_reader_was_given());
        ported_results.extend(paragraph);
    }
    assert_matches_original("read_text_paragraph", &oracle_input, &ported_results);
}

#[test]
#[should_panic(
    expected = "read_text_paragraph would write byte 764 of a line buffer that holds 550"
)]
fn a_paragraph_past_its_buffer_is_refused() {
    let long_line = ScriptedLine {
        answer: 1,
        text: vec![b'a'; 0xfe],
    };
    let mut files = ScriptedTextFile::new(&[long_line.clone(), long_line.clone(), long_line]);
    let file = DiskFile {
        writable: 0,
        handle: PARAGRAPH_FILE_HANDLE,
    };
    let mut paragraph = [UNTOUCHED_BYTE; PARAGRAPH_BYTES];
    read_text_paragraph(&mut files, &file, &mut paragraph);
}
