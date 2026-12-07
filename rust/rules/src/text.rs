//! Text as the original keeps it: bytes in the game's character set, ended by a zero byte.
//!
//! The game's texts are loaded into one pool and fetched by number. A line for the screen is
//! built piece by piece in a buffer the caller owns, each routine adding to what is there.

pub(crate) const TERMINATOR: u8 = 0;

/// How many bytes the original sets aside for the text [`strings`] gives for a number past
/// the count.
pub const BEYOND_COUNT_TEXT_BYTES: usize = 5;

/// The texts loaded from the game's files, end to end, each followed by its terminator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextPool {
    /// The whole allocation: the stored texts, then whatever the rest of it holds.
    pub bytes: Vec<u8>,
    /// How many texts have been stored.
    pub count: i16,
    /// The text for a number past the count. It is part of the game's program file.
    pub beyond_count_text: [u8; BEYOND_COUNT_TEXT_BYTES],
}

impl TextPool {
    /// The pool before anything is loaded.
    pub fn empty() -> TextPool {
        TextPool {
            bytes: Vec::new(),
            count: 0,
            beyond_count_text: [TERMINATOR; BEYOND_COUNT_TEXT_BYTES],
        }
    }
}

/// The text that starts at `start` and runs up to its terminator.
///
/// Panics, naming `reader`, when no terminator follows: the original would read on into
/// whatever lies beside the bytes, and no routine has been shown to do so.
pub(crate) fn terminated_text<'a>(bytes: &'a [u8], start: usize, reader: &str) -> &'a [u8] {
    let following = &bytes[start..];
    let length = following
        .iter()
        .position(|byte| *byte == TERMINATOR)
        .unwrap_or_else(|| {
            panic!(
                "{reader} finds no end to the text at byte {start} of the {} it may read",
                bytes.len()
            )
        });
    &following[..length]
}

/// The original's `strings`: the text with the given number, counted from zero in the order
/// the texts were stored, without its terminator.
pub fn strings(pool: &TextPool, number: i16) -> &[u8] {
    const READER: &str = "strings";

    if number > pool.count {
        return terminated_text(&pool.beyond_count_text, 0, READER);
    }
    // BUG(1995) B60: a number equal to the count is let through, and a negative one is
    // counted down through zero as an unsigned 16-bit count of texts to step over.
    let texts_to_step_over = number as u16;
    let mut start = 0;
    for _ in 0..texts_to_step_over {
        start += terminated_text(&pool.bytes, start, READER).len() + 1;
    }
    terminated_text(&pool.bytes, start, READER)
}

/// Writes `addition` and a terminator over the terminator of the text in `line`.
///
/// Panics, naming `routine`, when the result does not fit the buffer: the original would
/// write over whatever lies beside it, and no routine has been shown to do so.
pub(crate) fn append_text(line: &mut [u8], addition: &[u8], routine: &str) {
    let old_length = terminated_text(line, 0, routine).len();
    let new_length = old_length + addition.len();
    assert!(
        new_length < line.len(),
        "{routine} would write byte {new_length} of a line buffer that holds {}",
        line.len()
    );
    line[old_length..new_length].copy_from_slice(addition);
    line[new_length] = TERMINATOR;
}

const SPACE: &[u8] = b" ";
const COMMA_AND_SPACE: &[u8] = b", ";
const COLON_AND_SPACE: &[u8] = b": ";
const PERCENT_SIGN: &[u8] = b"%";
const OPENING_PARENTHESIS: &[u8] = b"(";
const CLOSING_PARENTHESIS: &[u8] = b")";
const SENTENCE_END: &[u8] = b".  ";
const PLUS_SIGN: &[u8] = b"+";
const MINUS_SIGN: &[u8] = b"-";

/// The original's `space_string`: adds a space to the line.
pub fn space_string(line: &mut [u8]) {
    append_text(line, SPACE, "space_string");
}

/// The original's `comma_string`: adds a comma and a space to the line.
pub fn comma_string(line: &mut [u8]) {
    append_text(line, COMMA_AND_SPACE, "comma_string");
}

/// The original's `colon_string`: adds a colon and a space to the line.
pub fn colon_string(line: &mut [u8]) {
    append_text(line, COLON_AND_SPACE, "colon_string");
}

/// The original's `percent_string`: adds a percent sign to the line.
pub fn percent_string(line: &mut [u8]) {
    append_text(line, PERCENT_SIGN, "percent_string");
}

/// The original's `open_string`: adds an opening parenthesis to the line.
pub fn open_string(line: &mut [u8]) {
    append_text(line, OPENING_PARENTHESIS, "open_string");
}

/// The original's `close_string`: adds a closing parenthesis to the line.
pub fn close_string(line: &mut [u8]) {
    append_text(line, CLOSING_PARENTHESIS, "close_string");
}

/// The original's `period_string`: ends a sentence on the line with a period and two spaces.
pub fn period_string(line: &mut [u8]) {
    append_text(line, SENTENCE_END, "period_string");
}

/// The original's `plus_string`: adds a plus sign to the line.
pub fn plus_string(line: &mut [u8]) {
    append_text(line, PLUS_SIGN, "plus_string");
}

/// The original's `minus_string`: adds a minus sign to the line.
pub fn minus_string(line: &mut [u8]) {
    append_text(line, MINUS_SIGN, "minus_string");
}

/// The original's `say_string`: adds the stored text with the given number to the line.
pub fn say_string(line: &mut [u8], pool: &TextPool, number: i16) {
    append_text(line, strings(pool, number), "say_string");
}

const DECIMAL_BASE: u32 = 10;
/// A minus sign and the ten digits of the largest 32-bit magnitude.
pub(crate) const LONGEST_NUMBER_BYTES: usize = 11;

/// The original's `say_number`: adds a number to the line in decimal, with a minus sign
/// when it is negative.
pub fn say_number(line: &mut [u8], number: i16) {
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let number_text = write_decimal(i32::from(number), &mut number_bytes);
    append_text(line, number_text, "say_number");
}

/// The original's `say_long`: adds a 32-bit number to the line in decimal, with a minus sign
/// when it is negative.
pub fn say_long(line: &mut [u8], number: i32) {
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let number_text = write_decimal(number, &mut number_bytes);
    append_text(line, number_text, "say_long");
}

/// The sign the game's font draws as its mark for gold.
const GOLD_SIGN: &[u8] = b"\xa4";

/// The original's `say_bucks`: adds an amount of gold to the line: the number and the sign
/// for gold.
pub fn say_bucks(line: &mut [u8], amount: i32) {
    say_long(line, amount);
    append_text(line, GOLD_SIGN, "say_bucks");
}

/// The original's `spacer`: adds `count` spaces to the line, none when the count is not
/// positive.
pub fn spacer(line: &mut [u8], count: i16) {
    for _ in 0..count {
        space_string(line);
    }
}

const OPENING_BRACE: &[u8] = b"{";
const CLOSING_BRACE: &[u8] = b"}";
const TIMES_SIGN: &[u8] = b"x";
const NEWLINE: &[u8] = b"\n";
const ZERO_DIGIT: &[u8] = b"0";

/// The original's `append_lbrace`: adds an opening brace to the line.
pub fn append_lbrace(line: &mut [u8]) {
    append_text(line, OPENING_BRACE, "append_lbrace");
}

/// The original's `append_rbrace`: adds a closing brace to the line.
pub fn append_rbrace(line: &mut [u8]) {
    append_text(line, CLOSING_BRACE, "append_rbrace");
}

/// The original's `say_braced`: adds the text with the given number to the line, between
/// braces.
pub fn say_braced(line: &mut [u8], pool: &TextPool, number: i16) {
    append_lbrace(line);
    append_text(line, strings(pool, number), "say_braced");
    append_rbrace(line);
}

/// The original's `times_string`: adds the sign for "times" to the line.
pub fn times_string(line: &mut [u8]) {
    append_text(line, TIMES_SIGN, "times_string");
}

/// The original's `append_newline`: ends the line with a newline.
pub fn append_newline(line: &mut [u8]) {
    append_text(line, NEWLINE, "append_newline");
}

/// The original's `say_binary`: adds the 16 bits of a number to the line in binary, without
/// the leading zeros beyond eight digits.
pub fn say_binary(line: &mut [u8], number: i16) {
    let digits = format!("{:08b}", number as u16);
    append_text(line, digits.as_bytes(), "say_binary");
}

/// The original's `append_number_padded`: adds a number to the line in `digit_count`
/// decimal digits, with leading zeros. A negative number is written as zeros.
///
/// A number too large for its digits is not cut down: its leading digits are all added to
/// the first character, which then is no digit, and may come out as the end of the line.
///
/// Panics when the place value of the first digit, kept in 16 bits, has wrapped to zero and
/// the number is to be divided by it, which stops the original too.
pub fn append_number_padded(line: &mut [u8], number: i16, digit_count: i16) {
    const ROUTINE: &str = "append_number_padded";

    if digit_count <= 0 {
        return;
    }
    let first_digit_place = terminated_text(line, 0, ROUTINE).len();
    let mut place_value: i16 = 1;
    for _ in 1..digit_count {
        place_value = place_value.wrapping_mul(DECIMAL_BASE as i16);
    }
    for _ in 0..digit_count {
        append_text(line, ZERO_DIGIT, ROUTINE);
    }

    let mut number_left = number;
    let mut place = first_digit_place;
    while terminated_text(line, 0, ROUTINE).len() > place {
        if number_left >= place_value {
            assert!(
                place_value != 0,
                "{ROUTINE} divides {number_left} by a place value of zero"
            );
            let digit = number_left.wrapping_div(place_value);
            number_left = number_left.wrapping_sub(digit.wrapping_mul(place_value));
            line[place] = line[place].wrapping_add(digit as u8);
        }
        place_value /= DECIMAL_BASE as i16;
        place += 1;
    }
}

/// Writes `number` at the end of `number_bytes` and returns the part written.
pub(crate) fn write_decimal(number: i32, number_bytes: &mut [u8; LONGEST_NUMBER_BYTES]) -> &[u8] {
    let mut start = number_bytes.len();
    let mut digits_left = number.unsigned_abs();
    loop {
        start -= 1;
        number_bytes[start] = b'0' + (digits_left % DECIMAL_BASE) as u8;
        digits_left /= DECIMAL_BASE;
        if digits_left == 0 {
            break;
        }
    }
    if number < 0 {
        start -= 1;
        number_bytes[start] = b'-';
    }
    &number_bytes[start..]
}

/// The original's `text_close`: does nothing. The 1995 program calls it from fourteen places
/// and its body is empty.
pub fn text_close() {}
