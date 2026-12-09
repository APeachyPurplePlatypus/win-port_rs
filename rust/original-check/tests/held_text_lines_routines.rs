//! A text held in memory is read a line at a time as in the original.

use colonization_rules::far_pointer::FarPointer;
use colonization_rules::held_text_lines::{read_line, HeldTextLines};
use original_check::assert_matches_original;

/// Matches `oracle/groups/held_text_lines.c`.
const TEXT_COUNT: usize = 2;
const TEXT_BYTES: usize = 320;
const CALL_COUNT: usize = 10;
const NO_TEXT: i16 = 0;
const RESULT_NONE: i16 = 0;
const RESULT_LINE: i16 = 1;

/// Where each text is held, by its number from 1.
fn place_of_text(number: i16) -> FarPointer {
    if number == NO_TEXT {
        FarPointer::NONE
    } else {
        FarPointer(0x1000_0000 * number as u32)
    }
}

fn number_of_place(place: FarPointer) -> i16 {
    (1..=TEXT_COUNT as i16)
        .find(|number| place_of_text(*number) == place)
        .unwrap_or(NO_TEXT)
}

/// A text's bytes, with the rest of its room filled by a mark that is never read.
fn held_text(start: &[u8]) -> [u8; TEXT_BYTES] {
    let mut text = [b'#'; TEXT_BYTES];
    text[..start.len()].copy_from_slice(start);
    text
}

fn long_line(length: usize, after: &[u8]) -> Vec<u8> {
    let mut text = vec![b'x'; length];
    text.extend_from_slice(after);
    text
}

/// Texts of short lines, empty lines and lines that end at the text's end; with bytes
/// past 0x7f and carriage returns; an empty text; lines of one character less than the
/// buffer holds, as many as it holds and more; and text after the zero byte that ends one.
fn texts() -> Vec<[u8; TEXT_BYTES]> {
    vec![
        held_text(b"AB\nCD\n\nEF\0GH\nIJ\0"),
        held_text(b"\x80\xff\r\n\x01\0"),
        held_text(b"\0"),
        held_text(b"\n\n\0"),
        held_text(&long_line(254, b"\nyz\0")),
        held_text(&long_line(255, b"\nyz\0")),
        held_text(&long_line(256, b"Q\nyz\0")),
        held_text(&long_line(300, b"\nyz\0")),
    ]
}

/// One text read through and past its end; two read in turn, whole and line by line; and
/// reads with no text between and before them.
const CALL_ORDERS: [[i16; CALL_COUNT]; 5] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 2, 2, 1, 1, 2, 1, 2, 2],
    [0, 1, 0, 1, 1, 0, 0, 2, 2, 2],
    [2, 2, 2, 2, 2, 2, 1, 1, 1, 1],
    [1, 2, 1, 2, 1, 2, 1, 2, 1, 2],
];

fn texts_named(number: i16, held: &[[u8; TEXT_BYTES]; TEXT_COUNT]) -> &[u8] {
    if number == NO_TEXT {
        &[]
    } else {
        &held[number as usize - 1]
    }
}

fn ported_answers(held: &[[u8; TEXT_BYTES]; TEXT_COUNT], calls: &[i16; CALL_COUNT]) -> Vec<u8> {
    let mut reader = HeldTextLines::EMPTY;
    let mut answers = Vec::new();
    for number in calls {
        let result = read_line(
            &mut reader,
            place_of_text(*number),
            texts_named(*number, held),
        );
        let result_kind = if result.is_some() {
            RESULT_LINE
        } else {
            RESULT_NONE
        };
        let reading = number_of_place(reader.text_place);
        let cursor = if reading == NO_TEXT {
            0
        } else {
            reader.cursor as i16
        };
        for number in [result_kind, reading, cursor] {
            answers.extend(number.to_le_bytes());
        }
        answers.extend(reader.line);
    }
    answers
}

#[test]
fn read_line_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let texts = texts();
    for first in &texts {
        for second in &texts {
            let held = [*first, *second];
            for calls in CALL_ORDERS {
                oracle_input.extend(held.iter().flatten());
                oracle_input.extend(calls.iter().flat_map(|number| number.to_le_bytes()));
                ported_results.extend(ported_answers(&held, &calls));
            }
        }
    }
    assert_matches_original("read_line", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "read_line reads byte 3 of a text of 3 bytes")]
fn a_text_without_its_zero_byte_is_refused() {
    let mut reader = HeldTextLines::EMPTY;
    read_line(&mut reader, place_of_text(1), b"abc");
}

#[test]
#[should_panic(expected = "read_line reads byte 0 of a text of 0 bytes")]
fn a_held_text_of_no_bytes_is_refused() {
    let mut reader = HeldTextLines::EMPTY;
    read_line(&mut reader, place_of_text(1), &[]);
}
