//! The routines that fetch a stored text and build a line of text give the same results as
//! the original ones.
//!
//! The pool, the text for a number past the count and the line buffers are filled by the
//! cases themselves, never with the game's own texts. Cases in which the original would read
//! or write outside the bytes it was given are left out of the comparison: the port refuses
//! those, which the tests at the end show, and what the original does there depends on what
//! lies beside the buffer.
//!
//! The original routines call two routines of the 1995 runtime library, one that appends a
//! text and one that writes an int in decimal. The oracle links stand-ins for them, so these
//! comparisons show that the port agrees with the game's routines on top of those stand-ins,
//! not with the 1995 library itself.

use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::map_planes::MapPlanes;
use colonization_rules::shutdown::clean_up;
use colonization_rules::text::{
    append_lbrace, append_newline, append_number_padded, append_rbrace, close_string, colon_string,
    comma_string, minus_string, open_string, percent_string, period_string, plus_string,
    say_binary, say_braced, say_bucks, say_long, say_number, say_string, space_string, spacer,
    strings, strings_init, strings_shutdown, strings_store, text_close, times_string, TextPool,
    BEYOND_COUNT_TEXT_BYTES,
};
use colonization_rules::treasury::say_my_bucks;
use original_check::assert_matches_original;

/// The pool size the oracle's `strings` runner reads with each case.
const POOL_BYTES: usize = 32;
const ANSWER_FROM_BEYOND_COUNT_TEXT: i16 = -1;

/// A pool whose bytes all differ and are not zero, except for a terminator at each of
/// `terminator_positions`.
fn pool_with_terminators_at(terminator_positions: &[usize]) -> Vec<u8> {
    let mut pool: Vec<u8> = (0..POOL_BYTES).map(|position| position as u8 + 1).collect();
    for position in terminator_positions {
        pool[*position] = 0;
    }
    pool
}

fn block_of(pool: &TextPool) -> &Vec<u8> {
    pool.heap.memory.as_ref().expect("the pool has a block")
}

struct StringsCase {
    pool: TextPool,
    number: i16,
}

impl StringsCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = block_of(&self.pool).clone();
        input.extend(self.pool.count.to_le_bytes());
        input.extend(self.pool.beyond_count_text);
        input.extend(self.number.to_le_bytes());
        input
    }

    fn ported_result(&self) -> Vec<u8> {
        let text = strings(&self.pool, self.number);

        let pool_addresses = block_of(&self.pool).as_ptr_range();
        let start_in_pool = if pool_addresses.contains(&text.as_ptr()) {
            (text.as_ptr() as usize - pool_addresses.start as usize) as i16
        } else {
            ANSWER_FROM_BEYOND_COUNT_TEXT
        };
        let mut result = Vec::new();
        result.extend(start_in_pool.to_le_bytes());
        result.extend((text.len() as i16).to_le_bytes());
        result.extend(text);
        result.resize(2 + 2 + POOL_BYTES, 0);
        result
    }
}

/// Every count from below zero to past the texts the pool holds, with every number that
/// either is past the count or names a text that ends inside the pool. That includes the
/// number equal to the count (B60) and negative numbers above a negative count.
///
/// Left out: a negative number not above the count. The 1995 program steps over 65,536 minus
/// that many texts and the 32-bit oracle over four thousand million; both leave the pool.
/// Also left out: a number that steps past the last terminator in the pool.
fn strings_cases() -> Vec<StringsCase> {
    /// Texts of several lengths, empty texts side by side, one text filling the pool, and
    /// the pool's first byte a terminator. Each ends with a terminator in the last byte.
    const TERMINATOR_LAYOUTS: [&[usize]; 4] = [
        &[3, 4, 10, 31],
        &[0, 1, 2, 31],
        &[31],
        &[5, 11, 17, 23, 29, 30, 31],
    ];
    /// An empty text, a full one, and one with a second terminator inside it.
    const BEYOND_COUNT_TEXTS: [[u8; BEYOND_COUNT_TEXT_BYTES]; 3] = [
        [0, 0x91, 0x92, 0x93, 0x94],
        [0xa1, 0xa2, 0xa3, 0xa4, 0],
        [0xb1, 0xb2, 0, 0xb3, 0],
    ];

    let mut cases = Vec::new();
    for terminator_positions in TERMINATOR_LAYOUTS {
        let texts_in_pool = terminator_positions.len() as i16;
        for beyond_count_text in BEYOND_COUNT_TEXTS {
            for count in -3..=texts_in_pool + 1 {
                for number in -4..=texts_in_pool + 3 {
                    let is_past_count = number > count;
                    let names_text_in_pool = (0..texts_in_pool).contains(&number);
                    if !is_past_count && !names_text_in_pool {
                        continue;
                    }
                    cases.push(StringsCase {
                        pool: TextPool {
                            heap: Heap::locked_over(pool_with_terminators_at(terminator_positions)),
                            count,
                            beyond_count_text,
                        },
                        number,
                    });
                }
            }
        }
    }
    cases
}

#[test]
fn strings_matches_the_original() {
    let cases = strings_cases();
    let oracle_input: Vec<u8> = cases.iter().flat_map(StringsCase::oracle_input).collect();
    let ported_results: Vec<u8> = cases.iter().flat_map(StringsCase::ported_result).collect();
    assert_matches_original("strings", &oracle_input, &ported_results);
}

/// The line buffer size the oracle's line runners read with each case.
const LINE_BYTES: usize = 24;

type Line = [u8; LINE_BYTES];

/// What a line buffer holds after the terminator of its text.
#[derive(Clone, Copy)]
enum AfterText {
    /// Bytes that all differ and are not zero, so a write past the new terminator shows.
    DistinctBytes,
    Zeros,
    /// Distinct bytes with one more terminator in the buffer's last byte.
    SecondTerminator,
}

const AFTER_TEXTS: [AfterText; 3] = [
    AfterText::DistinctBytes,
    AfterText::Zeros,
    AfterText::SecondTerminator,
];

/// A line buffer holding a text of `text_length` bytes that all differ.
fn line_holding(text_length: usize, after_text: AfterText) -> Line {
    const FIRST_BYTE_AFTER_TEXT: u8 = 0x80;

    let mut line: Line = std::array::from_fn(|position| match after_text {
        _ if position < text_length => position as u8 + 1,
        AfterText::Zeros => 0,
        _ => FIRST_BYTE_AFTER_TEXT + position as u8,
    });
    line[text_length] = 0;
    if matches!(after_text, AfterText::SecondTerminator) {
        line[LINE_BYTES - 1] = 0;
    }
    line
}

/// Every line a piece of `piece_length` bytes still fits: each text length from empty to
/// the longest that leaves room, with each kind of content after the text.
///
/// Left out: longer texts, where the original writes past the buffer.
fn lines_with_room_for(piece_length: usize) -> Vec<Line> {
    let longest_text = LINE_BYTES - 1 - piece_length;
    let mut lines = Vec::new();
    for text_length in 0..=longest_text {
        lines.extend(AFTER_TEXTS.map(|after_text| line_holding(text_length, after_text)));
    }
    lines
}

fn assert_piece_matches(routine: &str, piece_length: usize, add_piece: fn(&mut [u8])) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut line in lines_with_room_for(piece_length) {
        oracle_input.extend(line);
        add_piece(&mut line);
        ported_results.extend(line);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn space_string_matches_the_original() {
    assert_piece_matches("space_string", 1, space_string);
}

#[test]
fn comma_string_matches_the_original() {
    assert_piece_matches("comma_string", 2, comma_string);
}

#[test]
fn colon_string_matches_the_original() {
    assert_piece_matches("colon_string", 2, colon_string);
}

#[test]
fn percent_string_matches_the_original() {
    assert_piece_matches("percent_string", 1, percent_string);
}

#[test]
fn open_string_matches_the_original() {
    assert_piece_matches("open_string", 1, open_string);
}

#[test]
fn close_string_matches_the_original() {
    assert_piece_matches("close_string", 1, close_string);
}

#[test]
fn period_string_matches_the_original() {
    assert_piece_matches("period_string", 3, period_string);
}

#[test]
fn plus_string_matches_the_original() {
    assert_piece_matches("plus_string", 1, plus_string);
}

#[test]
fn minus_string_matches_the_original() {
    assert_piece_matches("minus_string", 1, minus_string);
}

/// A minus sign and five digits.
const LONGEST_NUMBER_LENGTH: usize = 6;

/// Every 16-bit number added to one short text, then numbers of every length and sign added
/// to every line that has room for the longest number. Nothing is left out for width: the
/// routine takes a 16-bit int and does no arithmetic on it before the library call.
fn say_number_cases() -> Vec<(Line, i16)> {
    const SHORT_TEXT_LENGTH: usize = 3;
    const NUMBERS_OF_EVERY_LENGTH: [i16; 14] = [
        0,
        9,
        10,
        99,
        100,
        999,
        1000,
        9999,
        10000,
        i16::MAX,
        -1,
        -10,
        -9999,
        i16::MIN,
    ];

    let short_line = line_holding(SHORT_TEXT_LENGTH, AfterText::DistinctBytes);
    let mut cases: Vec<(Line, i16)> = (i16::MIN..=i16::MAX)
        .map(|number| (short_line, number))
        .collect();
    for line in lines_with_room_for(LONGEST_NUMBER_LENGTH) {
        cases.extend(NUMBERS_OF_EVERY_LENGTH.map(|number| (line, number)));
    }
    cases
}

#[test]
fn say_number_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (mut line, number) in say_number_cases() {
        oracle_input.extend(line);
        oracle_input.extend(number.to_le_bytes());
        say_number(&mut line, number);
        ported_results.extend(line);
    }
    assert_matches_original("say_number", &oracle_input, &ported_results);
}

#[test]
fn append_lbrace_matches_the_original() {
    assert_piece_matches("append_lbrace", 1, append_lbrace);
}

#[test]
fn append_rbrace_matches_the_original() {
    assert_piece_matches("append_rbrace", 1, append_rbrace);
}

#[test]
fn times_string_matches_the_original() {
    assert_piece_matches("times_string", 1, times_string);
}

#[test]
fn append_newline_matches_the_original() {
    assert_piece_matches("append_newline", 1, append_newline);
}

const BINARY_DIGITS_OF_A_NUMBER: usize = 16;

/// Every 16-bit number added to one short text, then numbers of every length in binary
/// added to every line that has room for the longest.
#[test]
fn say_binary_matches_the_original() {
    const SHORT_TEXT_LENGTH: usize = 3;

    let short_line = line_holding(SHORT_TEXT_LENGTH, AfterText::DistinctBytes);
    let mut cases: Vec<(Line, i16)> = (i16::MIN..=i16::MAX)
        .map(|number| (short_line, number))
        .collect();
    for line in lines_with_room_for(BINARY_DIGITS_OF_A_NUMBER) {
        cases.extend((0..BINARY_DIGITS_OF_A_NUMBER).map(|bit| (line, (1u16 << bit) as i16)));
        cases.push((line, 0));
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (mut line, number) in cases {
        oracle_input.extend(line);
        oracle_input.extend(number.to_le_bytes());
        say_binary(&mut line, number);
        ported_results.extend(line);
    }
    assert_matches_original("say_binary", &oracle_input, &ported_results);
}

/// The most digits whose place values fit 16 bits. More are left out: the original keeps the
/// place value in a 16-bit int, which wraps from six digits on, and the oracle's is wider.
const MOST_DIGITS_COMPARED: i16 = 5;

/// Every 16-bit number in every count of digits from below none to five, added to one short
/// text; then numbers at the ends of each count of digits added to every line with room.
/// The numbers too large for their digits are among them, with the ones whose leading digits
/// turn the first character into the end of the line.
#[test]
fn append_number_padded_matches_the_original() {
    const SHORT_TEXT_LENGTH: usize = 3;
    const NUMBERS_AT_THE_ENDS: [i16; 12] = [0, 1, 9, 10, 99, 100, 999, 1000, 9999, 10000, -1, 2080];

    let short_line = line_holding(SHORT_TEXT_LENGTH, AfterText::DistinctBytes);
    let mut cases = Vec::new();
    for digit_count in -2..=MOST_DIGITS_COMPARED {
        cases.extend((i16::MIN..=i16::MAX).map(|number| (short_line, number, digit_count)));
        for line in lines_with_room_for(MOST_DIGITS_COMPARED as usize) {
            cases.extend(NUMBERS_AT_THE_ENDS.map(|number| (line, number, digit_count)));
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (mut line, number, digit_count) in cases {
        oracle_input.extend(line);
        oracle_input.extend(number.to_le_bytes());
        oracle_input.extend(digit_count.to_le_bytes());
        append_number_padded(&mut line, number, digit_count);
        ported_results.extend(line);
    }
    assert_matches_original("append_number_padded", &oracle_input, &ported_results);
}

/// Seventeen digits put the first place value, ten to the sixteenth, at zero in 16 bits.
#[test]
#[should_panic(expected = "append_number_padded divides 7 by a place value of zero")]
fn append_number_padded_stops_where_the_original_divides_by_zero() {
    let mut line = [0; 32];
    append_number_padded(&mut line, 7, 17);
}

/// A minus sign and ten digits.
const LONGEST_LONG_NUMBER_LENGTH: usize = 11;

/// Numbers of every length and sign, and the extremes, added to every line that has room
/// for the longest; then numbers spread over the whole 32-bit range added to one short text.
/// Nothing is left out for width: the routine does no arithmetic before the library call.
#[test]
fn say_long_matches_the_original() {
    const SHORT_TEXT_LENGTH: usize = 3;
    const SPREAD_STEP: usize = 65_521;
    const MAGNITUDES_OF_EVERY_LENGTH: [i32; 19] = [
        9,
        10,
        99,
        100,
        999,
        1000,
        9999,
        10_000,
        99_999,
        100_000,
        999_999,
        1_000_000,
        9_999_999,
        10_000_000,
        99_999_999,
        100_000_000,
        999_999_999,
        1_000_000_000,
        i32::MAX,
    ];

    let mut numbers = vec![0, i32::MIN];
    for magnitude in MAGNITUDES_OF_EVERY_LENGTH {
        numbers.extend([magnitude, -magnitude]);
    }
    let mut cases: Vec<(Line, i32)> = Vec::new();
    for line in lines_with_room_for(LONGEST_LONG_NUMBER_LENGTH) {
        cases.extend(numbers.iter().map(|number| (line, *number)));
    }
    let short_line = line_holding(SHORT_TEXT_LENGTH, AfterText::DistinctBytes);
    cases.extend(
        (i32::MIN..=i32::MAX)
            .step_by(SPREAD_STEP)
            .map(|number| (short_line, number)),
    );

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (mut line, number) in cases {
        oracle_input.extend(line);
        oracle_input.extend(number.to_le_bytes());
        say_long(&mut line, number);
        ported_results.extend(line);
    }
    assert_matches_original("say_long", &oracle_input, &ported_results);
}

/// A nation's gold, of every length and sign, added to every line that has room for the
/// longest and the sign for gold.
#[test]
fn say_my_bucks_matches_the_original() {
    const GOLD_SIGN_LENGTH: usize = 1;
    const RICH_NATION: i16 = 2;
    const NATION_GOLD_OFFSET: usize = 42;
    const AMOUNTS: [i32; 9] = [0, 7, -7, 100, 65_536, -65_536, 999_999, i32::MAX, i32::MIN];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in lines_with_room_for(LONGEST_LONG_NUMBER_LENGTH + GOLD_SIGN_LENGTH) {
        for amount in AMOUNTS {
            let mut line = line;
            oracle_input.extend(line);
            oracle_input.extend(amount.to_le_bytes());
            game.nations[RICH_NATION as usize].0[NATION_GOLD_OFFSET..][..4]
                .copy_from_slice(&amount.to_le_bytes());
            say_my_bucks(&game.nations, RICH_NATION, &mut line);
            ported_results.extend(line);
        }
    }
    assert_matches_original("say_my_bucks", &oracle_input, &ported_results);
}

/// Amounts of every length and sign added to every line that has room for the longest and
/// the sign for gold.
#[test]
fn say_bucks_matches_the_original() {
    const GOLD_SIGN_LENGTH: usize = 1;
    const AMOUNTS: [i32; 9] = [
        0,
        7,
        -7,
        100,
        65_536,
        -65_536,
        1_234_567,
        i32::MAX,
        i32::MIN,
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in lines_with_room_for(LONGEST_LONG_NUMBER_LENGTH + GOLD_SIGN_LENGTH) {
        for amount in AMOUNTS {
            let mut line = line;
            oracle_input.extend(line);
            oracle_input.extend(amount.to_le_bytes());
            say_bucks(&mut line, amount);
            ported_results.extend(line);
        }
    }
    assert_matches_original("say_bucks", &oracle_input, &ported_results);
}

/// Every count of spaces from below nothing to as many as fit, added to every line.
///
/// Left out: counts that do not fit the line, where the original writes past the buffer.
#[test]
fn spacer_matches_the_original() {
    const COUNTS_BELOW_NOTHING: [i16; 3] = [i16::MIN, -2, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut line in lines_with_room_for(0) {
        let text_length = line.iter().position(|byte| *byte == 0).unwrap_or(0);
        let most_spaces = (LINE_BYTES - 1 - text_length) as i16;
        for count in COUNTS_BELOW_NOTHING.into_iter().chain(0..=most_spaces) {
            let line_before = line;
            oracle_input.extend(line);
            oracle_input.extend(count.to_le_bytes());
            spacer(&mut line, count);
            ported_results.extend(line);
            line = line_before;
        }
    }
    assert_matches_original("spacer", &oracle_input, &ported_results);
}

/// The texts `say_string` is compared on, each on every line with room for it and its two
/// braces.
#[test]
fn say_braced_matches_the_original() {
    const TERMINATOR_POSITIONS: [usize; 4] = [3, 4, 10, 31];
    const STORED_TEXT_COUNT: i16 = TERMINATOR_POSITIONS.len() as i16;
    const BEYOND_COUNT_TEXT: [u8; BEYOND_COUNT_TEXT_BYTES] = [0xa1, 0xa2, 0, 0xa3, 0];
    const BRACE_COUNT: usize = 2;

    let pool = TextPool {
        heap: Heap::locked_over(pool_with_terminators_at(&TERMINATOR_POSITIONS)),
        count: STORED_TEXT_COUNT,
        beyond_count_text: BEYOND_COUNT_TEXT,
    };
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for number in 0..=STORED_TEXT_COUNT + 1 {
        if number == STORED_TEXT_COUNT {
            continue;
        }
        let added_length = strings(&pool, number).len() + BRACE_COUNT;
        for mut line in lines_with_room_for(added_length) {
            oracle_input.extend(block_of(&pool));
            oracle_input.extend(pool.count.to_le_bytes());
            oracle_input.extend(pool.beyond_count_text);
            oracle_input.extend(line);
            oracle_input.extend(number.to_le_bytes());
            say_braced(&mut line, &pool, number);
            ported_results.extend(line);
        }
    }
    assert_matches_original("say_braced", &oracle_input, &ported_results);
}

/// Each stored text, and the text for a number past the count, added to every line it still
/// fits. The pool holds texts of 3, 0, 5 and 20 bytes; the numbers asked for are each of
/// them and one past the count.
///
/// Left out: lines too full for the text, where the original writes past the buffer, and
/// the numbers `strings` itself cannot be compared on.
#[test]
fn say_string_matches_the_original() {
    const TERMINATOR_POSITIONS: [usize; 4] = [3, 4, 10, 31];
    const STORED_TEXT_COUNT: i16 = TERMINATOR_POSITIONS.len() as i16;
    const BEYOND_COUNT_TEXT: [u8; BEYOND_COUNT_TEXT_BYTES] = [0xa1, 0xa2, 0, 0xa3, 0];

    let pool = TextPool {
        heap: Heap::locked_over(pool_with_terminators_at(&TERMINATOR_POSITIONS)),
        count: STORED_TEXT_COUNT,
        beyond_count_text: BEYOND_COUNT_TEXT,
    };
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for number in 0..=STORED_TEXT_COUNT + 1 {
        if number == STORED_TEXT_COUNT {
            continue;
        }
        let added_length = strings(&pool, number).len();
        for mut line in lines_with_room_for(added_length) {
            oracle_input.extend(block_of(&pool));
            oracle_input.extend(pool.count.to_le_bytes());
            oracle_input.extend(pool.beyond_count_text);
            oracle_input.extend(line);
            oracle_input.extend(number.to_le_bytes());
            say_string(&mut line, &pool, number);
            ported_results.extend(line);
        }
    }
    assert_matches_original("say_string", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "say_string would write byte 24")]
fn a_stored_text_that_does_not_fit_the_line_is_refused() {
    let mut line = line_holding(LINE_BYTES - 3, AfterText::Zeros);
    say_string(&mut line, &pool_of_two_texts(2), 0);
}

/// `text_close` takes nothing and changes nothing, so the comparison can only show that both
/// return: each side answers a case's one byte after its call.
#[test]
fn text_close_matches_the_original() {
    let markers = [0x5a, 0xa5];
    let mut ported_results = Vec::new();
    for marker in markers {
        text_close();
        ported_results.push(marker);
    }
    assert_matches_original("text_close", &markers, &ported_results);
}

fn pool_of_two_texts(count: i16) -> TextPool {
    TextPool {
        heap: Heap::locked_over(pool_with_terminators_at(&[3, 9])),
        count,
        beyond_count_text: [0; BEYOND_COUNT_TEXT_BYTES],
    }
}

#[test]
#[should_panic(expected = "strings finds no end")]
fn strings_refuses_to_read_past_the_pool() {
    strings(&pool_of_two_texts(2), 2);
}

#[test]
#[should_panic(expected = "strings finds no end")]
fn strings_refuses_a_negative_number_not_above_the_count() {
    strings(&pool_of_two_texts(-1), -1);
}

#[test]
#[should_panic(expected = "strings finds no end")]
fn strings_refuses_a_beyond_count_text_without_a_terminator() {
    let mut pool = pool_of_two_texts(2);
    pool.beyond_count_text = [1; BEYOND_COUNT_TEXT_BYTES];
    strings(&pool, 3);
}

#[test]
#[should_panic(expected = "comma_string would write byte 24")]
fn a_piece_that_does_not_fit_the_line_is_refused() {
    let mut line = line_holding(LINE_BYTES - 2, AfterText::DistinctBytes);
    comma_string(&mut line);
}

#[test]
#[should_panic(expected = "say_number would write byte 24")]
fn a_number_that_does_not_fit_the_line_is_refused() {
    let mut line = line_holding(LINE_BYTES - 3, AfterText::Zeros);
    say_number(&mut line, 100);
}

#[test]
#[should_panic(expected = "space_string finds no end")]
fn a_line_without_a_terminator_is_refused() {
    let mut line = [1; LINE_BYTES];
    space_string(&mut line);
}

/// The size of the block the oracle's `strings_store` runner keeps the pool in.
const STORE_BLOCK_BYTES: usize = 64;
const STORED_TEXT_BYTES: usize = 16;
const POOL_COUNTS: [i16; 4] = [0, 5, -1, i16::MAX];

fn pool_state_bytes(pool: &TextPool) -> Vec<u8> {
    let mut bytes = vec![
        u8::from(pool.heap.owns_memory),
        u8::from(pool.heap.memory.is_some()),
        u8::from(pool.heap.is_locked),
        pool.heap.kind,
    ];
    bytes.extend(pool.heap.used.to_le_bytes());
    bytes.extend(pool.heap.size.to_le_bytes());
    bytes.extend(pool.heap.avail.to_le_bytes());
    bytes.extend(pool.count.to_le_bytes());
    bytes
}

/// A pool of each kind of heap: owning its block or not, with a block or none, locked or
/// not, with some of the block handed out, and each count of stored texts.
fn every_pool_state() -> Vec<TextPool> {
    let mut pools = Vec::new();
    for owns_memory in [false, true] {
        for has_block in [false, true] {
            for is_locked in [false, true] {
                for count in POOL_COUNTS {
                    pools.push(TextPool {
                        heap: Heap {
                            kind: 9,
                            owns_memory,
                            memory: has_block.then(|| vec![0xee; STORE_BLOCK_BYTES]),
                            is_locked,
                            used: 10,
                            size: STORE_BLOCK_BYTES as u16,
                            avail: 54,
                        },
                        count,
                        beyond_count_text: [0; BEYOND_COUNT_TEXT_BYTES],
                    });
                }
            }
        }
    }
    pools
}

#[test]
fn strings_init_matches_the_original() {
    const SIZES: [u16; 4] = [0, 1, 0x1af4, 0xffff];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for pool in every_pool_state() {
        for size in SIZES {
            let mut pool = pool.clone();
            oracle_input.extend(pool_state_bytes(&pool));
            oracle_input.extend(size.to_le_bytes());
            strings_init(&mut pool, size);
            ported_results.extend(pool_state_bytes(&pool));
        }
    }
    assert_matches_original("strings_init", &oracle_input, &ported_results);
}

/// The original keeps the block's handle after giving the block up, so whether the pool
/// has a block is left out of the comparison.
#[test]
fn strings_shutdown_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut pool in every_pool_state() {
        oracle_input.extend(pool_state_bytes(&pool));
        strings_shutdown(&mut pool);
        ported_results.push(u8::from(pool.heap.is_locked));
        ported_results.extend(pool.heap.used.to_le_bytes());
        ported_results.extend(pool.heap.size.to_le_bytes());
        ported_results.extend(pool.heap.avail.to_le_bytes());
        ported_results.extend(pool.count.to_le_bytes());
    }
    assert_matches_original("strings_shutdown", &oracle_input, &ported_results);
}

/// Each pool, with every plane of the map and the seam block held, as when a game ends.
#[test]
fn clean_up_matches_the_original() {
    const PLANE_BYTES: usize = 8;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for pool in every_pool_state() {
        oracle_input.extend(pool_state_bytes(&pool));
        let mut game = Game::blank();
        game.map = MapPlanes::with_byte_count(PLANE_BYTES);
        game.seam_block = Some(vec![0; PLANE_BYTES]);
        game.text_pool = pool;
        clean_up(&mut game);
        let map = &game.map;
        for plane in [&map.terrain, &map.features, &map.continents, &map.sites] {
            ported_results.push(u8::from(!plane.is_empty()));
        }
        ported_results.push(u8::from(game.seam_block.is_some()));
        let pool = &game.text_pool;
        ported_results.push(u8::from(pool.heap.is_locked));
        ported_results.extend(pool.heap.used.to_le_bytes());
        ported_results.extend(pool.heap.size.to_le_bytes());
        ported_results.extend(pool.heap.avail.to_le_bytes());
        ported_results.extend(pool.count.to_le_bytes());
    }
    assert_matches_original("clean_up", &oracle_input, &ported_results);
}

/// Texts of several lengths stored at the start of the block, further in and against its
/// end, in a pool that says it has room, exactly enough, one byte too little and none,
/// locked or not, with each count of stored texts.
///
/// Left out: a text that would be written past the end of the block, which the port
/// refuses.
#[test]
fn strings_store_matches_the_original() {
    const TEXT_LENGTHS: [usize; 4] = [0, 1, 5, STORED_TEXT_BYTES - 1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text_length in TEXT_LENGTHS {
        let stored_length = text_length + 1;
        let mut text = [0x77; STORED_TEXT_BYTES];
        for (position, character) in text[..text_length].iter_mut().enumerate() {
            *character = b'a' + position as u8;
        }
        text[text_length] = 0;
        let last_start_that_fits = STORE_BLOCK_BYTES - stored_length;
        for used in [0, 1, 40, last_start_that_fits] {
            for avail in [0, text_length, stored_length, STORE_BLOCK_BYTES] {
                for is_locked in [false, true] {
                    for count in POOL_COUNTS {
                        let block: Vec<u8> = (0..STORE_BLOCK_BYTES)
                            .map(|position| 0x80 | position as u8)
                            .collect();
                        let mut pool = TextPool {
                            heap: Heap {
                                kind: 2,
                                owns_memory: true,
                                memory: Some(block),
                                is_locked,
                                used: used as u16,
                                size: STORE_BLOCK_BYTES as u16,
                                avail: avail as u16,
                            },
                            count,
                            beyond_count_text: [0; BEYOND_COUNT_TEXT_BYTES],
                        };
                        oracle_input.extend(pool_state_bytes(&pool));
                        oracle_input.extend(block_of(&pool));
                        oracle_input.extend(text);

                        ported_results.extend(strings_store(&mut pool, &text).to_le_bytes());
                        ported_results.extend(pool_state_bytes(&pool));
                        ported_results.extend(block_of(&pool));
                    }
                }
            }
        }
    }
    assert_matches_original("strings_store", &oracle_input, &ported_results);
}

#[test]
fn a_stored_text_is_fetched_by_the_number_given_for_it() {
    let mut pool = TextPool::empty();
    strings_init(&mut pool, 32);
    let first = strings_store(&mut pool, b"first\0");
    let second = strings_store(&mut pool, b"second\0");
    assert_eq!(strings(&pool, first), b"first");
    assert_eq!(strings(&pool, second), b"second");
}

#[test]
#[should_panic(expected = "strings_store would write byte 5 of a pool of 4 bytes")]
fn strings_store_refuses_a_text_past_the_end_of_the_block() {
    let mut pool = TextPool::empty();
    strings_init(&mut pool, 4);
    strings_store(&mut pool, b"full\0");
}
