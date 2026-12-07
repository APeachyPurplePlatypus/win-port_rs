//! The routines that read a number out of a text and tidy a text in place give the same
//! results as the original ones.
//!
//! Every case is a buffer of `TEXT_BYTES` bytes holding a text, its terminator, and then
//! bytes that are not zero, which shows that nothing past the text is touched. The texts are
//! every arrangement, up to a stated length, of a few characters chosen so that each kind
//! the routine tells apart is there along with its neighbours in the character set.
//!
//! The original routines call the 1995 runtime library for the length of a text, the last
//! place of a character, the upper case of a character and the class of a character. The
//! oracle links stand-ins for these that cover the characters 0 to 127, so the comparisons
//! show that the port agrees with the game's routines on top of those stand-ins, not with
//! the 1995 library itself. Characters above 127 are left out of the cases for `btoi` and
//! `xtoi`: what the library makes of them is not known, and the port's `xtoi` refuses them,
//! which a test at the end shows.

use colonization_rules::text_edit::{
    atol_1008_d87e, atol_1028_e4e9, atol_1040_a82d, atol_1050_8de2, btoi, cut_at_newline,
    fileio_purge_all_spaces, max_char_ptr, pascal_to_c, stoi, strip_char, to_pascal_string,
    to_upper, to_upper_char, trim_right, xtoi,
};
use original_check::{assert_matches_original, pattern_byte};

/// The buffer size the oracle's runners read with each case.
const TEXT_BYTES: usize = 16;
const NO_NEWLINE: i16 = -1;

/// A buffer holding `text`, its terminator, and bytes that are not zero after it.
fn buffer_holding(text: &[u8]) -> [u8; TEXT_BYTES] {
    let mut buffer = [0; TEXT_BYTES];
    for (position, byte) in buffer.iter_mut().enumerate() {
        *byte = pattern_byte(position, text.len()) | 0x80;
    }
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

fn assert_number_read_matches(routine: &str, read_number: fn(&[u8]) -> i16, texts: &[Vec<u8>]) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in texts {
        let buffer = buffer_holding(text);
        oracle_input.extend(buffer);
        ported_results.extend(read_number(&buffer).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

fn assert_tidied_text_matches(routine: &str, tidy: fn(&mut [u8]), texts: &[Vec<u8>]) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in texts {
        let mut buffer = buffer_holding(text);
        oracle_input.extend(buffer);
        tidy(&mut buffer);
        ported_results.extend(buffer);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// The longest text the buffer holds, made of one character.
fn run_of(character: u8, length: usize) -> Vec<u8> {
    vec![character; length]
}

/// Every text of up to six characters from both binary digits, the character after them, a
/// letter and a space; then every run of ones the buffer holds, the longest of which is the
/// largest number that fits 16 bits with its sign.
#[test]
fn btoi_matches_the_original() {
    let mut texts = every_text_of(b"012a ", 6);
    texts.extend((7..TEXT_BYTES).map(|length| run_of(b'1', length)));
    assert_number_read_matches("btoi", btoi, &texts);
}

/// Every single character from 1 to 127; every text of up to four characters from the first
/// and last digit and letter of each case and the characters either side of each range;
/// then runs of digits as long as the buffer holds. A run of more than four digits pushes
/// the first ones out of the 16-bit number. The oracle's number is 32 bits wide there, and
/// its low 16 bits are compared: shifting left and adding give the same low bits at either
/// width.
#[test]
fn xtoi_matches_the_original() {
    let mut texts: Vec<Vec<u8>> = (1..=127).map(|character| vec![character]).collect();
    texts.extend(every_text_of(b"09afAF/:@G`g", 4));
    for digit in *b"17fF" {
        texts.extend((5..TEXT_BYTES).map(|length| run_of(digit, length)));
    }
    assert_number_read_matches("xtoi", xtoi, &texts);
}

/// Every text of up to eight characters from a space, a tab and a letter.
#[test]
fn trim_right_matches_the_original() {
    assert_tidied_text_matches("trim_right", trim_right, &every_text_of(b" \ta", 8));
}

/// Every text of up to seven characters from three letters, with each of them, a character
/// the text never holds, and the terminator itself as the one to take out.
#[test]
fn strip_char_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in every_text_of(b"abc", 7) {
        for unwanted in [b'a', b'b', b'c', b'z', 0] {
            let mut buffer = buffer_holding(&text);
            oracle_input.extend(buffer);
            oracle_input.push(unwanted);
            strip_char(&mut buffer, unwanted);
            ported_results.extend(buffer);
        }
    }
    assert_matches_original("strip_char", &oracle_input, &ported_results);
}

/// Every text of up to eight characters from a newline, a carriage return and a letter.
#[test]
fn cut_at_newline_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in every_text_of(b"\n\ra", 8) {
        let mut buffer = buffer_holding(&text);
        oracle_input.extend(buffer);
        let cut = cut_at_newline(&mut buffer);
        ported_results.extend(buffer);
        ported_results.extend(cut.map_or(NO_NEWLINE, |place| place as i16).to_le_bytes());
    }
    assert_matches_original("cut_at_newline", &oracle_input, &ported_results);
}

/// Every length that keeps the terminator inside the buffer, over several fillings of it.
/// Longer lengths are left out: the original would write past the buffer, and the port
/// refuses them, which a test at the end shows.
#[test]
fn pascal_to_c_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for length in 0..TEXT_BYTES {
        for filling in 0..8 {
            let mut buffer: [u8; TEXT_BYTES] =
                std::array::from_fn(|position| pattern_byte(position, filling) | 1);
            buffer[0] = length as u8;
            oracle_input.extend(buffer);
            pascal_to_c(&mut buffer);
            ported_results.extend(buffer);
        }
    }
    assert_matches_original("pascal_to_c", &oracle_input, &ported_results);
}

/// Every pair of characters.
#[test]
fn max_char_ptr_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first in i8::MIN..=i8::MAX {
        for second in i8::MIN..=i8::MAX {
            oracle_input.extend([first as u8, second as u8]);
            let is_second_chosen = std::ptr::eq(max_char_ptr(&first, &second), &second);
            ported_results.push(u8::from(is_second_chosen));
        }
    }
    assert_matches_original("max_char_ptr", &oracle_input, &ported_results);
}

/// Every 16-bit number.
#[test]
fn to_upper_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for character in i16::MIN..=i16::MAX {
        oracle_input.extend(character.to_le_bytes());
        ported_results.extend(to_upper(character).to_le_bytes());
    }
    assert_matches_original("to_upper", &oracle_input, &ported_results);
}

/// Every character.
#[test]
fn to_upper_char_matches_the_original() {
    let oracle_input: Vec<u8> = (0..=u8::MAX).collect();
    let ported_results: Vec<u8> = oracle_input
        .iter()
        .map(|byte| to_upper_char(*byte))
        .collect();
    assert_matches_original("to_upper_char", &oracle_input, &ported_results);
}

/// Every text of up to seven characters from two letters, and every length the buffer
/// holds. Texts of more than 127 characters are left out: the buffer the oracle reads is
/// shorter, and the port refuses them, which a test at the end shows.
#[test]
fn to_pascal_string_matches_the_original() {
    let mut texts = every_text_of(b"ab", 7);
    texts.extend((8..TEXT_BYTES).map(|length| run_of(b'c', length)));
    assert_tidied_text_matches("to_pascal_string", to_pascal_string, &texts);
}

/// Every text of up to eight characters from a space, a tab and a letter.
#[test]
fn fileio_purge_all_spaces_matches_the_original() {
    assert_tidied_text_matches(
        "fileio_purge_all_spaces",
        fileio_purge_all_spaces,
        &every_text_of(b" \ta", 8),
    );
}

#[test]
#[should_panic(expected = "to_pascal_string is given a text of 128 characters")]
fn to_pascal_string_refuses_a_text_a_signed_byte_cannot_count() {
    let mut text = [b'a'; 129];
    text[128] = 0;
    to_pascal_string(&mut text);
}

#[test]
#[should_panic(expected = "xtoi looks up character 0x80")]
fn xtoi_refuses_a_character_the_class_table_does_not_cover() {
    xtoi(b"1\x80\0");
}

#[test]
#[should_panic(expected = "pascal_to_c would write byte 4 of a buffer that holds 4")]
fn pascal_to_c_refuses_a_length_that_reaches_the_end_of_the_buffer() {
    pascal_to_c(&mut [4, b'a', b'b', b'c']);
}

#[test]
#[should_panic(expected = "trim_right finds no end to the text")]
fn trim_right_refuses_a_text_without_an_end() {
    let mut unended_text = *b"a ";
    trim_right(&mut unended_text);
}

/// Texts that show each thing the runtime library's reading of a number tells apart: each
/// blank it passes over, each sign, digits followed by something else, a letter after a
/// zero that is no prefix, and the limits of 16 and 32 bits.
const NUMBER_TEXTS: [&[u8]; 26] = [
    b"+12",
    b" \t-45",
    b"\n\r\x0b\x0c 5",
    b"--5",
    b"+-5",
    b"- 5",
    b"12 34",
    b"7,8",
    b"0d-7",
    b"0D99",
    b"0B101",
    b"0XfF",
    b"0x",
    b"0H10",
    b"0o17",
    b"00x1",
    b"32767",
    b"32768",
    b"65535",
    b"65536",
    b"70000",
    b"-32768",
    b"-32769",
    b"999999999",
    b"2147483647",
    b"-2147483648",
];

/// Every text of up to four characters from the digits and letters a prefix is made of,
/// a digit of each base, a space and a minus sign; then [`NUMBER_TEXTS`].
fn number_texts() -> Vec<Vec<u8>> {
    let mut texts = every_text_of(b"019xbdF -", 4);
    texts.extend(NUMBER_TEXTS.map(<[u8]>::to_vec));
    texts
}

/// The oracle's `stoi` keeps 32 bits where the original keeps 16, so the low 16 bits are
/// compared, as for the other readers.
#[test]
fn stoi_matches_the_original() {
    assert_number_read_matches("stoi", stoi, &number_texts());
}

#[test]
fn atol_1050_8de2_matches_the_original() {
    assert_number_read_matches("ATOL_1050_8de2", atol_1050_8de2, &number_texts());
}

/// The oracle's stand-in for the runtime library's routine reads blanks, a sign and
/// decimal digits, as the library's documentation says of its own.
///
/// Left out: numbers past 32 bits and characters above 0x7f, which the port refuses.
fn assert_long_number_read_matches(routine: &str, read_number: fn(&[u8]) -> i32) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in number_texts() {
        let buffer = buffer_holding(&text);
        oracle_input.extend(buffer);
        ported_results.extend(read_number(&buffer).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn atol_1008_d87e_matches_the_original() {
    assert_long_number_read_matches("ATOL_1008_d87e", atol_1008_d87e);
}

#[test]
fn atol_1028_e4e9_matches_the_original() {
    assert_long_number_read_matches("ATOL_1028_e4e9", atol_1028_e4e9);
}

#[test]
fn atol_1040_a82d_matches_the_original() {
    assert_long_number_read_matches("ATOL_1040_a82d", atol_1040_a82d);
}

#[test]
#[should_panic(expected = "ATOL_1040_a82d reads 2147483648, past 32 bits")]
fn atol_refuses_a_number_past_32_bits() {
    atol_1040_a82d(b"2147483648\0");
}

#[test]
#[should_panic(expected = "ATOL_1008_d87e looks up character 0x80")]
fn atol_refuses_a_character_before_the_class_table() {
    atol_1008_d87e(b" \x80\0");
}
