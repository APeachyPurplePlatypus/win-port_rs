//! Reading numbers out of a text and tidying a text in place.
//!
//! A text is bytes in the game's character set ended by a zero byte, in a buffer the caller
//! owns. A routine here that needs the end of the text refuses a buffer without one.

use crate::text::{terminated_text, TERMINATOR};

const SPACE: u8 = b' ';
const TAB: u8 = b'\t';
const NEWLINE: u8 = b'\n';
const HIGHEST_PLAIN_CHARACTER: u8 = 0x7f;
const BITS_PER_HEXADECIMAL_DIGIT: u32 = 4;
const DECIMAL_BASE: u32 = 10;
/// How far below zero a 32-bit number goes.
const MOST_NEGATIVE_MAGNITUDE: i64 = 1 << 31;
const CASE_DISTANCE: u8 = b'a' - b'A';
/// The longest text whose length the original keeps in a signed byte.
const LONGEST_COUNTED_TEXT: usize = 127;
/// The original tidies a text through a buffer of this many bytes.
const TIDYING_BUFFER_BYTES: usize = 0x100;

/// The original's `btoi`: the number the text's leading binary digits spell, 0 when it has
/// none. Whatever follows the digits is passed over.
pub fn btoi(text: &[u8]) -> i16 {
    terminated_text(text, 0, "btoi")
        .iter()
        .map_while(|character| binary_digit(*character))
        .fold(0, |number: i16, digit| {
            number.wrapping_mul(2).wrapping_add(digit)
        })
}

fn binary_digit(character: u8) -> Option<i16> {
    match character {
        b'0' => Some(0),
        b'1' => Some(1),
        _ => None,
    }
}

/// The original's `xtoi`: the number the text's leading hexadecimal digits spell, in either
/// case of letter, 0 when it has none. Whatever follows the digits is passed over.
///
/// Panics when a character above 0x7f comes before the first other character: the original
/// looks such a character up before the start of the runtime library's table of character
/// classes, and what it finds there has not been shown.
pub fn xtoi(text: &[u8]) -> i16 {
    terminated_text(text, 0, "xtoi")
        .iter()
        .map_while(|character| hexadecimal_digit(*character))
        .fold(0, |number: i16, digit| {
            number
                .wrapping_shl(BITS_PER_HEXADECIMAL_DIGIT)
                .wrapping_add(digit)
        })
}

fn hexadecimal_digit(character: u8) -> Option<i16> {
    assert!(
        character <= HIGHEST_PLAIN_CHARACTER,
        "xtoi looks up character {character:#04x}, which lies before the table of character \
         classes"
    );
    let digit = (character as char).to_digit(16)?;
    Some(digit as i16)
}

/// The characters the 1995 runtime library passes over before a number.
fn is_passed_over_before_number(character: u8) -> bool {
    matches!(character, b'\t'..=b'\r' | SPACE)
}

/// The number the 1995 runtime library reads from the start of a text: blanks, an optional
/// sign, then decimal digits; 0 when no digit follows. Whatever follows the digits is
/// passed over.
///
/// Panics, naming `routine`, on a character above 0x7f among those it looks at, which the
/// library looks up before the start of its table of character classes, and on a number
/// that does not fit 32 bits: what the library gives for either has not been shown.
fn number_read_by_runtime_library(text: &[u8], routine: &str) -> i32 {
    let characters = terminated_text(text, 0, routine);
    let mut looked_at = characters.iter().copied().inspect(|character| {
        assert!(
            *character <= HIGHEST_PLAIN_CHARACTER,
            "{routine} looks up character {character:#04x}, which lies before the table of \
             character classes"
        )
    });
    let mut next = looked_at.next();
    while next.is_some_and(is_passed_over_before_number) {
        next = looked_at.next();
    }
    let is_negative = next == Some(b'-');
    if is_negative || next == Some(b'+') {
        next = looked_at.next();
    }
    let mut magnitude: i64 = 0;
    while let Some(digit) = next.and_then(|character| (character as char).to_digit(10)) {
        magnitude = magnitude * i64::from(DECIMAL_BASE) + i64::from(digit);
        assert!(
            magnitude <= MOST_NEGATIVE_MAGNITUDE,
            "{routine} reads a number past 32 bits"
        );
        next = looked_at.next();
    }
    let number = if is_negative { -magnitude } else { magnitude };
    i32::try_from(number).unwrap_or_else(|_| panic!("{routine} reads {number}, past 32 bits"))
}

/// The original's `ATOL_1008_d87e`: the decimal number at the start of the text.
pub fn atol_1008_d87e(text: &[u8]) -> i32 {
    number_read_by_runtime_library(text, "ATOL_1008_d87e")
}

/// The original's `ATOL_1028_e4e9`: the decimal number at the start of the text.
pub fn atol_1028_e4e9(text: &[u8]) -> i32 {
    number_read_by_runtime_library(text, "ATOL_1028_e4e9")
}

/// The original's `ATOL_1040_a82d`: the decimal number at the start of the text.
pub fn atol_1040_a82d(text: &[u8]) -> i32 {
    number_read_by_runtime_library(text, "ATOL_1040_a82d")
}

/// The original's `ATOL_1050_8de2`: the low 16 bits of the decimal number at the start of
/// the text.
pub fn atol_1050_8de2(text: &[u8]) -> i16 {
    number_read_by_runtime_library(text, "ATOL_1050_8de2") as i16
}

const PREFIX_LENGTH: usize = 2;

/// The original's `stoi`: the low 16 bits of the number the text spells: hexadecimal
/// after `0x`, binary after `0b`, decimal after `0d` or with none of them. The letter of
/// the prefix may be a capital.
pub fn stoi(text: &[u8]) -> i16 {
    let has_prefix = text[0] == b'0';
    let prefix_letter = if has_prefix {
        to_upper_char(text[1])
    } else {
        TERMINATOR
    };
    match prefix_letter {
        b'X' => xtoi(&text[PREFIX_LENGTH..]),
        b'B' => btoi(&text[PREFIX_LENGTH..]),
        b'D' => atol_1040_a82d(&text[PREFIX_LENGTH..]) as i16,
        _ => atol_1040_a82d(text) as i16,
    }
}

/// The original's `trim_right`: ends the text before its trailing spaces and tabs, putting a
/// zero byte over each of them.
pub fn trim_right(text: &mut [u8]) {
    let length = terminated_text(text, 0, "trim_right").len();
    let kept_length = text[..length]
        .iter()
        .rposition(|character| !is_blank(*character))
        .map_or(0, |last_kept| last_kept + 1);
    text[kept_length..length].fill(TERMINATOR);
}

fn is_blank(character: u8) -> bool {
    character == SPACE || character == TAB
}

/// The original's `strip_char`: takes `unwanted` out of the text by moving what follows each
/// one a place down. The scan then moves on, so the second of two in a row stays.
pub fn strip_char(text: &mut [u8], unwanted: u8) {
    let mut length = terminated_text(text, 0, "strip_char").len();
    let mut position = 0;
    while position < length {
        if text[position] == unwanted {
            text.copy_within(position + 1..=length, position);
            length -= 1;
        }
        position += 1;
    }
}

/// The original's `cut_at_newline`: ends the text at its last newline and gives that
/// newline's place in it, or `None` when the text has no newline.
pub fn cut_at_newline(text: &mut [u8]) -> Option<usize> {
    let last_newline = terminated_text(text, 0, "cut_at_newline")
        .iter()
        .rposition(|character| *character == NEWLINE)?;
    text[last_newline] = TERMINATOR;
    Some(last_newline)
}

/// The original's `pascal_to_c`: turns a text that starts with its own length into one ended
/// by a zero byte, in the same bytes.
///
/// Panics when the length says the text runs to the buffer's last byte or past it: the
/// original would read and write whatever lies beside the buffer.
pub fn pascal_to_c(text: &mut [u8]) {
    let length = usize::from(text[0]);
    assert!(
        length < text.len(),
        "pascal_to_c would write byte {length} of a buffer that holds {}",
        text.len()
    );
    text.copy_within(1..=length, 0);
    text[length] = TERMINATOR;
}

/// The original's `max_char_ptr`: whichever of two signed characters is larger, the second
/// when they are equal.
pub fn max_char_ptr<'a>(first: &'a i8, second: &'a i8) -> &'a i8 {
    if *first > *second {
        first
    } else {
        second
    }
}

/// The original's `to_upper_char`: the capital of a small letter from a to z, and any other
/// character unchanged.
pub fn to_upper_char(character: u8) -> u8 {
    if character.is_ascii_lowercase() {
        character - CASE_DISTANCE
    } else {
        character
    }
}

/// The original's `to_upper`: [`to_upper_char`] for a character held in a 16-bit number.
/// A number that is no small letter comes back unchanged.
pub fn to_upper(character: i16) -> i16 {
    match u8::try_from(character) {
        Ok(byte) => i16::from(to_upper_char(byte)),
        Err(_) => character,
    }
}

/// The original's `to_pascal_string`: turns a text ended by a zero byte into one that
/// starts with its own length, in the same bytes. The length takes the place of the first
/// character and the last character that of the zero byte.
///
/// Panics for a text longer than 127 characters: the original keeps the length in a signed
/// byte and copies by it, so it would copy nothing or run far past the text.
pub fn to_pascal_string(text: &mut [u8]) {
    let length = terminated_text(text, 0, "to_pascal_string").len();
    assert!(
        length <= LONGEST_COUNTED_TEXT,
        "to_pascal_string is given a text of {length} characters, more than a signed byte counts"
    );
    text.copy_within(0..length, 1);
    text[0] = length as u8;
}

/// The original's `fileio_purge_all_spaces`: takes the spaces and tabs off both ends of the
/// text. The bytes of the trailing ones become zero; the rest of the buffer is left alone.
///
/// Panics when what is left does not fit the 256 bytes the original copies it through.
pub fn fileio_purge_all_spaces(text: &mut [u8]) {
    const ROUTINE: &str = "fileio_purge_all_spaces";

    trim_right(text);
    let length = terminated_text(text, 0, ROUTINE).len();
    let leading_blank_count = text[..length]
        .iter()
        .take_while(|character| is_blank(**character))
        .count();
    let kept_length = length - leading_blank_count;
    assert!(
        kept_length < TIDYING_BUFFER_BYTES,
        "{ROUTINE} would copy {kept_length} characters through a buffer of \
         {TIDYING_BUFFER_BYTES} bytes"
    );
    text.copy_within(leading_blank_count..=length, 0);
}
