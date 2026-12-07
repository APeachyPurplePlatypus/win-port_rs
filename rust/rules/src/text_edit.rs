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
