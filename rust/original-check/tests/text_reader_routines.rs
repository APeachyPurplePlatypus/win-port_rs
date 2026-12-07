//! The routines that read the loaded text a line at a time, and a line a field at a time,
//! give the same results as the original ones.
//!
//! Every buffer a routine writes starts with bytes that are neither zero nor a character
//! the routines look for, so a write past the new text shows, and what is left after the
//! text is compared too.
//!
//! The original routines call the 1995 runtime library to find a character and to measure
//! a text. The oracle links stand-ins for those, so these comparisons show that the port
//! agrees with the game's routines on top of the stand-ins.
//!
//! Left out: a line that runs past the end of the loaded text, and a line buffer with no
//! terminator, where the original reads whatever lies beside the bytes. The port refuses
//! both.

use colonization_rules::text_reader::{
    text_buf_seek_end, text_get, text_item_binary, text_item_get, text_item_number, TextReader,
    READER_BUFFER_BYTES,
};
use original_check::{assert_matches_original, pattern_byte};

/// The size of the loaded text the oracle's `text_get` runner reads with each case.
const LOADED_TEXT_BYTES: usize = 128;
const LONGEST_LINE: usize = READER_BUFFER_BYTES - 1;

type ReaderBuffer = [u8; READER_BUFFER_BYTES];

/// A byte no routine here looks for, different from its neighbours.
fn plain_byte(position: usize, salt: usize) -> u8 {
    pattern_byte(position, salt) | 0x80
}

fn plain_buffer(salt: usize) -> ReaderBuffer {
    std::array::from_fn(|position| plain_byte(position, salt))
}

fn buffer_holding(text: &[u8]) -> ReaderBuffer {
    let mut buffer = plain_buffer(text.len());
    buffer[..text.len()].copy_from_slice(text);
    buffer[text.len()] = 0;
    buffer
}

/// Every text of up to `longest` characters taken from `alphabet`, shortest first.
fn every_text_of(alphabet: &[u8], longest: usize) -> Vec<Vec<u8>> {
    let mut texts = vec![Vec::new()];
    let mut first_of_previous_length = 0;
    for _ in 0..longest {
        let first_of_this_length = texts.len();
        for shorter in first_of_previous_length..first_of_this_length {
            for character in alphabet {
                let mut text = texts[shorter].clone();
                text.push(*character);
                texts.push(text);
            }
        }
        first_of_previous_length = first_of_this_length;
    }
    texts
}

/// A line of `length` plain characters with an underscore as every seventh.
fn long_line(length: usize) -> Vec<u8> {
    (0..length)
        .map(|position| {
            if position % 7 == 3 {
                b'_'
            } else {
                plain_byte(position, length)
            }
        })
        .collect()
}

fn place_in(buffer: &ReaderBuffer, text: *const u8) -> i16 {
    (text as usize - buffer.as_ptr() as usize) as i16
}

struct LineCase {
    loaded_text: Vec<u8>,
    read_position: usize,
}

impl LineCase {
    /// A loaded text whose line starts at `read_position` and is followed by `line_end`.
    fn of(line: &[u8], line_end: u8, read_position: usize) -> LineCase {
        let mut loaded_text: Vec<u8> = (0..LOADED_TEXT_BYTES)
            .map(|position| plain_byte(position, line.len()))
            .collect();
        let line_end_position = read_position + line.len();
        loaded_text[read_position..line_end_position].copy_from_slice(line);
        loaded_text[line_end_position] = line_end;
        LineCase {
            loaded_text,
            read_position,
        }
    }
}

/// Every line of up to four characters from a letter, a space, a tab, an underscore and a
/// comma, ended by a newline and by a zero byte, at the start of the loaded text and
/// further in; then lines around the longest the buffer takes, which are cut.
#[test]
fn text_get_matches_the_original() {
    const LINE_CHARACTERS: &[u8] = b"a \t_,";
    const LINE_ENDS: [u8; 2] = [b'\n', 0];
    const READ_POSITIONS: [usize; 2] = [0, 5];
    const LENGTHS_AROUND_THE_LONGEST: [usize; 5] = [
        LONGEST_LINE - 1,
        LONGEST_LINE,
        LONGEST_LINE + 1,
        LONGEST_LINE + 2,
        LONGEST_LINE + 20,
    ];

    let mut cases = Vec::new();
    for line in every_text_of(LINE_CHARACTERS, 4) {
        for line_end in LINE_ENDS {
            for read_position in READ_POSITIONS {
                cases.push(LineCase::of(&line, line_end, read_position));
            }
        }
    }
    for length in LENGTHS_AROUND_THE_LONGEST {
        cases.push(LineCase::of(&long_line(length), b'\n', 1));
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        let mut reader = TextReader::empty();
        reader.line = plain_buffer(case.read_position);
        reader.line_cursor = usize::MAX;
        reader.read_position = case.read_position;
        reader.loaded_text = case.loaded_text;
        oracle_input.extend(&reader.loaded_text);
        oracle_input.extend((reader.read_position as i16).to_le_bytes());
        oracle_input.extend(reader.line);

        let returned = text_get(&mut reader).as_ptr();
        ported_results.extend(reader.line);
        ported_results.extend((reader.read_position as i16).to_le_bytes());
        ported_results.extend((reader.line_cursor as i16).to_le_bytes());
        ported_results.extend(place_in(&reader.line, returned).to_le_bytes());
    }
    assert_matches_original("text_get", &oracle_input, &ported_results);
}

#[test]
fn text_get_gives_the_tidied_line() {
    let mut reader = TextReader::empty();
    reader.loaded_text = b"  New_World, 2 \nnext".to_vec();
    assert_eq!(text_get(&mut reader), b"New World, 2");
}

#[test]
#[should_panic(expected = "text_get would read byte 3 of a loaded text of 3 bytes")]
fn text_get_refuses_a_line_that_runs_past_the_loaded_text() {
    let mut reader = TextReader::empty();
    reader.loaded_text = b"abc".to_vec();
    text_get(&mut reader);
}

/// Every line of up to four characters from a letter, a space, a tab and a comma, read
/// from every place in it; then a line that fills the buffer with one field, and one whose
/// last character before the terminator is a comma.
#[test]
fn text_item_get_matches_the_original() {
    const LINE_CHARACTERS: &[u8] = b"a \t,";

    let mut lines = every_text_of(LINE_CHARACTERS, 4);
    lines.push(long_line(LONGEST_LINE));
    let mut ends_with_separator = long_line(LONGEST_LINE);
    ends_with_separator[LONGEST_LINE - 1] = b',';
    lines.push(ends_with_separator);

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in lines {
        for cursor in 0..=line.len() {
            let mut reader = TextReader::empty();
            reader.line = buffer_holding(&line);
            reader.line_cursor = cursor;
            reader.field = plain_buffer(cursor);
            oracle_input.extend(reader.line);
            oracle_input.extend((cursor as i16).to_le_bytes());
            oracle_input.extend(reader.field);

            let returned = text_item_get(&mut reader).as_ptr();
            ported_results.extend(reader.field);
            ported_results.extend((reader.line_cursor as i16).to_le_bytes());
            ported_results.extend(place_in(&reader.field, returned).to_le_bytes());
            ported_results.extend(reader.line);
        }
    }
    assert_matches_original("text_item_get", &oracle_input, &ported_results);
}

#[test]
fn text_item_get_gives_each_field_in_turn() {
    let mut reader = TextReader::empty();
    reader.line = buffer_holding(b"one , two");
    assert_eq!(text_item_get(&mut reader), b"one");
    assert_eq!(text_item_get(&mut reader), b"two");
    assert_eq!(text_item_get(&mut reader), b"");
}

#[test]
#[should_panic(expected = "text_item_get would read byte 80 of the line buffer of 80 bytes")]
fn text_item_get_refuses_a_line_without_an_end() {
    let mut reader = TextReader::empty();
    reader.line = [b'a'; READER_BUFFER_BYTES];
    text_item_get(&mut reader);
}

fn assert_field_number_matches(
    routine: &str,
    read_field_number: fn(&mut TextReader) -> i16,
    lines: &[Vec<u8>],
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in lines {
        for cursor in 0..=line.len() {
            let mut reader = TextReader::empty();
            reader.line = buffer_holding(line);
            reader.line_cursor = cursor;
            reader.field = plain_buffer(cursor);
            oracle_input.extend(reader.line);
            oracle_input.extend((cursor as i16).to_le_bytes());
            oracle_input.extend(reader.field);

            ported_results.extend(read_field_number(&mut reader).to_le_bytes());
            ported_results.extend(reader.field);
            ported_results.extend((reader.line_cursor as i16).to_le_bytes());
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Every line of up to four characters from the digits and letters a prefix is made of, a
/// digit of each base, a comma, a space and a minus sign, read from every place in it;
/// then numbers at the limits of 16 bits. The low 16 bits are compared: the oracle keeps
/// 32 where the original keeps 16.
#[test]
fn text_item_number_matches_the_original() {
    let mut lines = every_text_of(b"01xb9F, -", 4);
    lines.extend([b" 32767 ,-32768,65536".to_vec(), b"0XfF,0D12,0B11".to_vec()]);
    assert_field_number_matches("text_item_number", text_item_number, &lines);
}

/// Every line of up to five characters from both binary digits, another digit, a comma
/// and a space, read from every place in it; then runs of digits longer than the eight
/// bits the number is kept in.
#[test]
fn text_item_binary_matches_the_original() {
    let mut lines = every_text_of(b"012, ", 5);
    lines.extend([
        b"11111111,111111111".to_vec(),
        b"100000000,1000000001".to_vec(),
        b"10101010101".to_vec(),
    ]);
    assert_field_number_matches(
        "text_item_binary",
        |reader| i16::from(text_item_binary(reader)),
        &lines,
    );
}

/// A line of every length the buffer takes.
#[test]
fn text_buf_seek_end_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for length in 0..=LONGEST_LINE {
        let mut reader = TextReader::empty();
        reader.line = buffer_holding(&long_line(length));
        reader.line_cursor = usize::MAX;
        oracle_input.extend(reader.line);
        text_buf_seek_end(&mut reader);
        ported_results.extend((reader.line_cursor as i16).to_le_bytes());
    }
    assert_matches_original("text_buf_seek_end", &oracle_input, &ported_results);
}
