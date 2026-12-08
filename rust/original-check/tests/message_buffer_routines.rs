//! The routines that build the message in its one long buffer give the same results as
//! the original ones.
//!
//! The buffer starts with bytes that are not zero after its text, so a write past the new
//! text shows. Every message fits the buffer; one that does not is refused by the routine
//! these build on, which has its own tests.
//!
//! The original routines call the 1995 runtime library to copy and join texts and to write
//! a number. The oracle links stand-ins for those, so these comparisons show that the port
//! agrees with the game's routines on top of the stand-ins.

use colonization_rules::message_buffer::{
    message_buf_1030_e99a, message_buf_1058_bec6, message_buf_1060_686e, message_buf_1060_899e,
    message_buf_cat_1058_c084, message_buf_cat_1060_684c, message_buf_cat_1060_897c,
    message_buf_clear, message_buf_set_1030_e978, message_buf_set_1058_c0a6,
    message_buf_set_1060_682a, message_buf_set_1060_8925, say_number_1058_bede,
    say_number_1060_8947, MessageBuffer, MESSAGE_BUFFER_BYTES,
};
use original_check::{assert_matches_original, pattern_byte};

/// The size of the text the oracle's runners read with each case.
const ADDED_TEXT_BYTES: usize = 16;
const MESSAGE_LENGTHS: [usize; 5] = [0, 1, 79, 1000, MESSAGE_BUFFER_BYTES - ADDED_TEXT_BYTES];
const ADDED_TEXTS: [&[u8]; 4] = [b"", b"a", b"two words", b"fifteen letters"];

/// A buffer whose message is `length` bytes that are not zero, with bytes that are not
/// zero after its terminator too.
fn buffer_with_message_of(length: usize) -> MessageBuffer {
    let mut buffer = MessageBuffer::BLANK;
    for (position, byte) in buffer.text.iter_mut().enumerate() {
        *byte = 0x80 | pattern_byte(position, length);
    }
    buffer.text[length] = 0;
    for (position, byte) in buffer.number.iter_mut().enumerate() {
        *byte = 0x80 | pattern_byte(position, length + 1);
    }
    buffer
}

fn terminated(text: &[u8]) -> [u8; ADDED_TEXT_BYTES] {
    let mut bytes = [0x7e; ADDED_TEXT_BYTES];
    bytes[..text.len()].copy_from_slice(text);
    bytes[text.len()] = 0;
    bytes
}

fn assert_buffer_given(
    routine: &str,
    message_buffer: fn(&mut MessageBuffer) -> &mut [u8; MESSAGE_BUFFER_BYTES],
) {
    const MARKER: [u8; 1] = [0x5a];

    let mut buffer = MessageBuffer::BLANK;
    let buffer_start = buffer.text.as_ptr() as usize;
    let given_start = message_buffer(&mut buffer).as_ptr() as usize;
    let place_given = (given_start - buffer_start) as i16;
    assert_matches_original(routine, &MARKER, &place_given.to_le_bytes());
}

/// Each text given to a buffer holding a message of each length.
fn assert_text_routine_matches(routine: &str, change_message: fn(&mut MessageBuffer, &[u8])) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for message_length in MESSAGE_LENGTHS {
        for text in ADDED_TEXTS {
            let mut buffer = buffer_with_message_of(message_length);
            oracle_input.extend(buffer.text);
            oracle_input.extend(terminated(text));
            change_message(&mut buffer, text);
            ported_results.extend(buffer.text);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Numbers of every count of digits and both signs, the 16-bit limits among them, added
/// to a message of each length.
fn assert_number_routine_matches(routine: &str, say_number: fn(&mut MessageBuffer, i16)) {
    const NUMBERS: [i16; 12] = [
        0,
        1,
        9,
        10,
        99,
        100,
        1492,
        10000,
        i16::MAX,
        -1,
        -10,
        i16::MIN,
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for message_length in MESSAGE_LENGTHS {
        for number in NUMBERS {
            let mut buffer = buffer_with_message_of(message_length);
            oracle_input.extend(buffer.text);
            oracle_input.extend(buffer.number);
            oracle_input.extend(number.to_le_bytes());
            say_number(&mut buffer, number);
            ported_results.extend(buffer.text);
            ported_results.extend(buffer.number);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn message_buf_clear_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for message_length in MESSAGE_LENGTHS {
        let mut buffer = buffer_with_message_of(message_length);
        oracle_input.extend(buffer.text);
        message_buf_clear(&mut buffer);
        ported_results.extend(buffer.text);
    }
    assert_matches_original("message_buf_clear", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "message_buf_cat_1058_c084 would write byte 2048")]
fn message_buf_cat_refuses_a_message_past_the_buffer() {
    let mut buffer = buffer_with_message_of(MESSAGE_BUFFER_BYTES - 1);
    message_buf_cat_1058_c084(&mut buffer, b"x");
}

macro_rules! routine_tests {
    ($assert:ident: $($test_name:ident: $routine:ident;)*) => {$(
        #[test]
        fn $test_name() {
            $assert(stringify!($routine), $routine);
        }
    )*};
}

routine_tests! { assert_buffer_given:
    message_buf_1030_e99a_matches_the_original: message_buf_1030_e99a;
    message_buf_1058_bec6_matches_the_original: message_buf_1058_bec6;
    message_buf_1060_686e_matches_the_original: message_buf_1060_686e;
    message_buf_1060_899e_matches_the_original: message_buf_1060_899e;
}

routine_tests! { assert_text_routine_matches:
    message_buf_cat_1058_c084_matches_the_original: message_buf_cat_1058_c084;
    message_buf_cat_1060_684c_matches_the_original: message_buf_cat_1060_684c;
    message_buf_cat_1060_897c_matches_the_original: message_buf_cat_1060_897c;
    message_buf_set_1030_e978_matches_the_original: message_buf_set_1030_e978;
    message_buf_set_1058_c0a6_matches_the_original: message_buf_set_1058_c0a6;
    message_buf_set_1060_682a_matches_the_original: message_buf_set_1060_682a;
    message_buf_set_1060_8925_matches_the_original: message_buf_set_1060_8925;
}

routine_tests! { assert_number_routine_matches:
    say_number_1058_bede_matches_the_original: say_number_1058_bede;
    say_number_1060_8947_matches_the_original: say_number_1060_8947;
}
