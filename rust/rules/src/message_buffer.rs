//! The one long line the game builds a message in before showing it, and the short buffer
//! it writes a number in on the way there.

use crate::text::{append_text, write_decimal, LONGEST_NUMBER_BYTES, TERMINATOR};

pub const MESSAGE_BUFFER_BYTES: usize = 2048;
pub const NUMBER_BUFFER_BYTES: usize = 32;

/// The message being built and the number last written into it, each a text ended by a
/// zero byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageBuffer {
    pub text: [u8; MESSAGE_BUFFER_BYTES],
    pub number: [u8; NUMBER_BUFFER_BYTES],
}

impl MessageBuffer {
    pub const BLANK: MessageBuffer = MessageBuffer {
        text: [TERMINATOR; MESSAGE_BUFFER_BYTES],
        number: [TERMINATOR; NUMBER_BUFFER_BYTES],
    };
}

/// Makes `text` the message. What the buffer holds after the new terminator is left alone.
///
/// Panics, naming `routine`, when the text does not fit the buffer: the original would
/// write over whatever lies beside it, and no routine has been shown to do so.
fn replace_message(buffer: &mut MessageBuffer, text: &[u8], routine: &str) {
    buffer.text[0] = TERMINATOR;
    append_text(&mut buffer.text, text, routine);
}

/// Writes the number in decimal to the number buffer, then adds it to the message.
fn append_number(buffer: &mut MessageBuffer, number: i16, routine: &str) {
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let digits = write_decimal(i32::from(number), &mut number_bytes);
    buffer.number[..digits.len()].copy_from_slice(digits);
    buffer.number[digits.len()] = TERMINATOR;
    append_text(&mut buffer.text, digits, routine);
}

/// The original's `message_buf_clear`: makes the message empty. Only the first byte of the
/// buffer changes.
pub fn message_buf_clear(buffer: &mut MessageBuffer) {
    buffer.text[0] = TERMINATOR;
}

/// The original's `message_buf_1030_e99a`: the buffer the message is built in.
pub fn message_buf_1030_e99a(buffer: &mut MessageBuffer) -> &mut [u8; MESSAGE_BUFFER_BYTES] {
    &mut buffer.text
}

/// The original's `message_buf_1058_bec6`: the buffer the message is built in.
pub fn message_buf_1058_bec6(buffer: &mut MessageBuffer) -> &mut [u8; MESSAGE_BUFFER_BYTES] {
    &mut buffer.text
}

/// The original's `message_buf_1060_686e`: the buffer the message is built in.
pub fn message_buf_1060_686e(buffer: &mut MessageBuffer) -> &mut [u8; MESSAGE_BUFFER_BYTES] {
    &mut buffer.text
}

/// The original's `message_buf_1060_899e`: the buffer the message is built in.
pub fn message_buf_1060_899e(buffer: &mut MessageBuffer) -> &mut [u8; MESSAGE_BUFFER_BYTES] {
    &mut buffer.text
}

/// The original's `message_buf_cat_1058_c084`: adds `text`, which is given without its
/// terminator, to the message.
pub fn message_buf_cat_1058_c084(buffer: &mut MessageBuffer, text: &[u8]) {
    append_text(&mut buffer.text, text, "message_buf_cat_1058_c084");
}

/// The original's `message_buf_cat_1060_684c`: adds `text`, which is given without its
/// terminator, to the message.
pub fn message_buf_cat_1060_684c(buffer: &mut MessageBuffer, text: &[u8]) {
    append_text(&mut buffer.text, text, "message_buf_cat_1060_684c");
}

/// The original's `message_buf_cat_1060_897c`: adds `text`, which is given without its
/// terminator, to the message.
pub fn message_buf_cat_1060_897c(buffer: &mut MessageBuffer, text: &[u8]) {
    append_text(&mut buffer.text, text, "message_buf_cat_1060_897c");
}

/// The original's `message_buf_set_1030_e978`: makes `text`, which is given without its
/// terminator, the message.
pub fn message_buf_set_1030_e978(buffer: &mut MessageBuffer, text: &[u8]) {
    replace_message(buffer, text, "message_buf_set_1030_e978");
}

/// The original's `message_buf_set_1058_c0a6`: makes `text`, which is given without its
/// terminator, the message.
pub fn message_buf_set_1058_c0a6(buffer: &mut MessageBuffer, text: &[u8]) {
    replace_message(buffer, text, "message_buf_set_1058_c0a6");
}

/// The original's `message_buf_set_1060_682a`: makes `text`, which is given without its
/// terminator, the message.
pub fn message_buf_set_1060_682a(buffer: &mut MessageBuffer, text: &[u8]) {
    replace_message(buffer, text, "message_buf_set_1060_682a");
}

/// The original's `message_buf_set_1060_8925`: makes `text`, which is given without its
/// terminator, the message.
pub fn message_buf_set_1060_8925(buffer: &mut MessageBuffer, text: &[u8]) {
    replace_message(buffer, text, "message_buf_set_1060_8925");
}

/// The original's `say_number_1058_bede`: adds a number to the message in decimal, with a minus
/// sign when it is negative, leaving its digits in the number buffer.
pub fn say_number_1058_bede(buffer: &mut MessageBuffer, number: i16) {
    append_number(buffer, number, "say_number_1058_bede");
}

/// The original's `say_number_1060_8947`: adds a number to the message in decimal, with a minus
/// sign when it is negative, leaving its digits in the number buffer.
pub fn say_number_1060_8947(buffer: &mut MessageBuffer, number: i16) {
    append_number(buffer, number, "say_number_1060_8947");
}
