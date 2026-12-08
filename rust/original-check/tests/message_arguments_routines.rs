//! The routines that set the names and numbers a message is filled in with give the same
//! results as the original ones.
//!
//! The original name setters call a routine of the 1995 runtime library that copies a text.
//! The oracle links a stand-in for it, so those comparisons show that the port agrees with
//! the game's routines on top of that stand-in, not with the 1995 library itself.

use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::message_arguments::{
    self, MessageArguments, NAME_SLOT_BYTES, NAME_SLOT_COUNT, NUMBER_COUNT,
};
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/message_arguments.c`.
const NAME_BYTES: usize = 100;
const NAME_SLOTS_PATTERN_SALT: usize = 61;
const NUMBERS_PATTERN_SALT: usize = 67;

const NUMBER_BYTES: usize = 4;

fn patterned_arguments() -> MessageArguments {
    let mut arguments = MessageArguments::BLANK;
    for (position, byte) in arguments.names.iter_mut().enumerate() {
        *byte = pattern_byte(position, NAME_SLOTS_PATTERN_SALT);
    }
    for (index, number) in arguments.numbers.iter_mut().enumerate() {
        let first_byte = index * NUMBER_BYTES;
        *number = i32::from_le_bytes(std::array::from_fn(|offset| {
            pattern_byte(first_byte + offset, NUMBERS_PATTERN_SALT)
        }));
    }
    arguments
}

/// A name of `length` bytes that all differ from each other and from zero.
fn name_of(length: usize) -> Vec<u8> {
    (0..length).map(|position| position as u8 + 1).collect()
}

type NameSetter = fn(&mut MessageArguments, i16, &[u8]);

const NAME_SETTERS: [(&str, NameSetter); 10] = [
    ("set_name_slot", message_arguments::set_name_slot),
    (
        "set_name_slot_1008_cdca",
        message_arguments::set_name_slot_1008_cdca,
    ),
    (
        "set_name_slot_1010_e658",
        message_arguments::set_name_slot_1010_e658,
    ),
    (
        "set_name_slot_1018_b3f6",
        message_arguments::set_name_slot_1018_b3f6,
    ),
    (
        "set_name_slot_1020_a94a",
        message_arguments::set_name_slot_1020_a94a,
    ),
    (
        "set_name_slot_1028_e412",
        message_arguments::set_name_slot_1028_e412,
    ),
    (
        "set_name_slot_1038_8775",
        message_arguments::set_name_slot_1038_8775,
    ),
    (
        "set_name_slot_1048_de36",
        message_arguments::set_name_slot_1048_de36,
    ),
    (
        "set_name_slot_1050_8e3a",
        message_arguments::set_name_slot_1050_8e3a,
    ),
    (
        "set_name_slot_1058_c2a5",
        message_arguments::set_name_slot_1058_c2a5,
    ),
];

/// Every slot with an empty name, a short one, the longest that fits a slot, and names that
/// run one and several bytes into the next slot, as the original lets them.
///
/// Left out: names that would run past the last slot, and slots outside the seven, which
/// the port refuses unless 16-bit arithmetic brings them back inside; the 32-bit oracle
/// cannot show that.
#[test]
fn the_name_setters_match_the_original() {
    const NAME_LENGTHS: [usize; 7] = [0, 1, 24, 79, 80, 81, 99];
    let name_table_bytes = NAME_SLOT_COUNT * NAME_SLOT_BYTES;

    for (routine, set_name) in NAME_SETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for slot in 0..NAME_SLOT_COUNT {
            for length in NAME_LENGTHS {
                if slot * NAME_SLOT_BYTES + length >= name_table_bytes {
                    continue;
                }
                let name = name_of(length);
                oracle_input.extend((slot as i16).to_le_bytes());
                oracle_input.extend(&name);
                oracle_input.resize(oracle_input.len() + NAME_BYTES - length, 0);

                let mut arguments = patterned_arguments();
                set_name(&mut arguments, slot as i16, &name);
                ported_results.extend(arguments.names);
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Runs one number setter over `numbers` (each widened to 32 bits for the oracle, which
/// narrows it to the routine's own type) for every index, and compares all six numbers.
fn assert_number_setter_matches<Number: Copy + Into<i64>>(
    routine: &str,
    set_number: fn(&mut MessageArguments, i16, Number),
    numbers: &[Number],
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for index in 0..NUMBER_COUNT as i16 {
        for number in numbers {
            let widened: i64 = (*number).into();
            oracle_input.extend(index.to_le_bytes());
            oracle_input.extend((widened as i32).to_le_bytes());

            let mut arguments = patterned_arguments();
            set_number(&mut arguments, index, *number);
            for stored in arguments.numbers {
                ported_results.extend(stored.to_le_bytes());
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

type IntSetter = fn(&mut MessageArguments, i16, i16);
type ByteSetter = fn(&mut MessageArguments, i16, u8);
type CharSetter = fn(&mut MessageArguments, i16, i8);
type LongSetter = fn(&mut MessageArguments, i16, i32);
type UnsignedSetter = fn(&mut MessageArguments, i16, u16);

const INT_SETTERS: [(&str, IntSetter); 9] = [
    ("set_text_arg", message_arguments::set_text_arg),
    (
        "set_text_arg_i_1008_cda6",
        message_arguments::set_text_arg_i_1008_cda6,
    ),
    (
        "set_text_arg_i_1010_ebb0",
        message_arguments::set_text_arg_i_1010_ebb0,
    ),
    (
        "set_text_arg_i_1018_b472",
        message_arguments::set_text_arg_i_1018_b472,
    ),
    (
        "set_text_arg_i_1020_a926",
        message_arguments::set_text_arg_i_1020_a926,
    ),
    (
        "set_text_arg_i_1028_e3ee",
        message_arguments::set_text_arg_i_1028_e3ee,
    ),
    (
        "set_text_arg_i_1030_eb46",
        message_arguments::set_text_arg_i_1030_eb46,
    ),
    (
        "set_text_arg_i_1038_86cc",
        message_arguments::set_text_arg_i_1038_86cc,
    ),
    (
        "set_text_arg_i_1048_db6a",
        message_arguments::set_text_arg_i_1048_db6a,
    ),
];

const BYTE_SETTERS: [(&str, ByteSetter); 2] = [
    (
        "set_text_arg_b_1008_ce52",
        message_arguments::set_text_arg_b_1008_ce52,
    ),
    (
        "set_text_arg_b_1030_eb6a",
        message_arguments::set_text_arg_b_1030_eb6a,
    ),
];

const CHAR_SETTERS: [(&str, CharSetter); 2] = [
    (
        "set_text_arg_char_1020_a973",
        message_arguments::set_text_arg_char_1020_a973,
    ),
    (
        "set_text_arg_char_1048_de8f",
        message_arguments::set_text_arg_char_1048_de8f,
    ),
];

const LONG_SETTERS: [(&str, LongSetter); 3] = [
    (
        "set_text_arg_l_1020_aa27",
        message_arguments::set_text_arg_l_1020_aa27,
    ),
    (
        "set_text_arg_l_1030_ec2f",
        message_arguments::set_text_arg_l_1030_ec2f,
    ),
    (
        "set_text_arg_l_1048_db8e",
        message_arguments::set_text_arg_l_1048_db8e,
    ),
];

const UNSIGNED_SETTERS: [(&str, UnsignedSetter); 3] = [
    (
        "set_text_arg_u_1020_a9de",
        message_arguments::set_text_arg_u_1020_a9de,
    ),
    (
        "set_text_arg_u_1028_e3ca",
        message_arguments::set_text_arg_u_1028_e3ca,
    ),
    (
        "set_text_arg_u_1030_eafc",
        message_arguments::set_text_arg_u_1030_eafc,
    ),
];

/// Every index with every value of the routine's own type, so nothing is left out for
/// width: a 16-bit number reaches the 32-bit oracle as the same number.
#[test]
fn the_sixteen_bit_number_setters_match_the_original() {
    let every_number: Vec<i16> = (i16::MIN..=i16::MAX).collect();
    for (routine, set_number) in INT_SETTERS {
        assert_number_setter_matches(routine, set_number, &every_number);
    }
}

#[test]
fn the_unsigned_number_setters_match_the_original() {
    let every_number: Vec<u16> = (u16::MIN..=u16::MAX).collect();
    for (routine, set_number) in UNSIGNED_SETTERS {
        assert_number_setter_matches(routine, set_number, &every_number);
    }
}

#[test]
fn the_unsigned_byte_setters_match_the_original() {
    let every_number: Vec<u8> = (u8::MIN..=u8::MAX).collect();
    for (routine, set_number) in BYTE_SETTERS {
        assert_number_setter_matches(routine, set_number, &every_number);
    }
}

#[test]
fn the_signed_byte_setters_match_the_original() {
    let every_number: Vec<i8> = (i8::MIN..=i8::MAX).collect();
    for (routine, set_number) in CHAR_SETTERS {
        assert_number_setter_matches(routine, set_number, &every_number);
    }
}

/// The extremes, both sides of zero, and both sides of every width a shorter type has.
#[test]
fn the_thirty_two_bit_number_setters_match_the_original() {
    const NUMBERS: [i32; 15] = [
        i32::MIN,
        -65_537,
        -65_536,
        -32_769,
        -32_768,
        -129,
        -1,
        0,
        1,
        255,
        32_767,
        32_768,
        65_535,
        65_536,
        i32::MAX,
    ];
    for (routine, set_number) in LONG_SETTERS {
        assert_number_setter_matches(routine, set_number, &NUMBERS);
    }
}

#[test]
#[should_panic(expected = "set_name_slot would write byte 560")]
fn a_name_that_runs_past_the_last_slot_is_refused() {
    let last_slot = NAME_SLOT_COUNT as i16 - 1;
    let mut arguments = MessageArguments::BLANK;
    message_arguments::set_name_slot(&mut arguments, last_slot, &name_of(NAME_SLOT_BYTES));
}

#[test]
#[should_panic(expected = "set_text_arg would write number 6")]
fn a_number_past_the_last_is_refused() {
    let mut arguments = MessageArguments::BLANK;
    message_arguments::set_text_arg(&mut arguments, NUMBER_COUNT as i16, 1);
}

#[test]
#[should_panic(expected = "set_text_arg would write number -1")]
fn a_number_before_the_first_is_refused() {
    let mut arguments = MessageArguments::BLANK;
    message_arguments::set_text_arg(&mut arguments, -1, 1);
}

/// Every name slot given each stored text, the text after the last stored one, and the
/// text for a number past the count.
#[test]
fn popup_say_matches_the_original() {
    const POOL_BYTES: usize = 32;
    const STORED_TEXTS: &[u8] = b"one\0two\0\0fourth\0left over\0";
    const STORED_TEXT_COUNT: i16 = 4;
    const BEYOND_COUNT_TEXT: [u8; 5] = *b"none\0";

    let mut pool = STORED_TEXTS.to_vec();
    pool.resize(POOL_BYTES, 0);
    let mut patterned_game = Game::blank();
    patterned_game.message_arguments = patterned_arguments();
    patterned_game.text_pool.heap = Heap::locked_over(pool.clone());
    patterned_game.text_pool.count = STORED_TEXT_COUNT;
    patterned_game.text_pool.beyond_count_text = BEYOND_COUNT_TEXT;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for slot in 0..NAME_SLOT_COUNT as i16 {
        for text_number in 0..=STORED_TEXT_COUNT + 2 {
            oracle_input.extend(slot.to_le_bytes());
            oracle_input.extend(&pool);
            oracle_input.extend(STORED_TEXT_COUNT.to_le_bytes());
            oracle_input.extend(BEYOND_COUNT_TEXT);
            oracle_input.extend(text_number.to_le_bytes());
            let mut game = patterned_game.clone();
            message_arguments::popup_say(&mut game, slot, text_number);
            ported_results.extend(game.message_arguments.names);
        }
    }
    assert_matches_original("popup_say", &oracle_input, &ported_results);
}

/// The version and the date go into the first two slots, whatever the slots held.
#[test]
fn say_version_matches_the_original() {
    const NUMBER_NOT_GIVEN: i16 = 0;

    let mut arguments = patterned_arguments();
    message_arguments::say_version(&mut arguments);
    assert_matches_original(
        "say_version",
        &NUMBER_NOT_GIVEN.to_le_bytes(),
        &arguments.names,
    );
}

/// The first general word, the last and some between, each given each stored text, the
/// text after the last stored one and the text for a number past the count, while every
/// other word has another text.
#[test]
fn set_text_word_matches_the_original() {
    const POOL_BYTES: usize = 32;
    const STORED_TEXTS: &[u8] = b"one\0two\0\0fourth\0left over\0";
    const STORED_TEXT_COUNT: i16 = 4;
    const BEYOND_COUNT_TEXT: [u8; 5] = *b"none\0";
    const TEXT_OF_WORDS_NOT_ASKED_FOR: i16 = 1;
    const WORDS: [i16; 5] = [0, 1, 40, 219, 220];
    const SLOTS: [i16; 3] = [0, 3, NAME_SLOT_COUNT as i16 - 1];

    let mut pool = STORED_TEXTS.to_vec();
    pool.resize(POOL_BYTES, 0);
    let mut patterned_game = Game::blank();
    patterned_game.message_arguments = patterned_arguments();
    patterned_game.text_pool.heap = Heap::locked_over(pool.clone());
    patterned_game.text_pool.count = STORED_TEXT_COUNT;
    patterned_game.text_pool.beyond_count_text = BEYOND_COUNT_TEXT;
    patterned_game.misc_words.fill(TEXT_OF_WORDS_NOT_ASKED_FOR);

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for slot in SLOTS {
        for word in WORDS {
            for text_number in 0..=STORED_TEXT_COUNT + 2 {
                oracle_input.extend(slot.to_le_bytes());
                oracle_input.extend(&pool);
                oracle_input.extend(STORED_TEXT_COUNT.to_le_bytes());
                oracle_input.extend(BEYOND_COUNT_TEXT);
                oracle_input.extend(text_number.to_le_bytes());
                oracle_input.extend(word.to_le_bytes());
                let mut game = patterned_game.clone();
                game.misc_words[word as usize] = text_number;
                message_arguments::set_text_word(&mut game, slot, word);
                ported_results.extend(game.message_arguments.names);
            }
        }
    }
    assert_matches_original("set_text_word", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "set_text_word reads word 221 of the 221 general words")]
fn a_word_past_the_general_words_is_refused() {
    message_arguments::set_text_word(&mut Game::blank(), 0, 221);
}

/// These match the oracle's `expand_text_template` runner.
const TEMPLATE_BYTES: usize = 48;
const MESSAGE_BYTES: usize = 128;
const TEMPLATE_POOL_BYTES: usize = 64;
const HEADER_YEAR_OFFSET: usize = 10;
const HEADER_PLAYER_NATION_OFFSET: usize = 24;
/// The message's numbers: the ones `%HEX` is asked for are 0, 1, 3 and 4, which fit four
/// hexadecimal digits.
const TEMPLATE_NUMBERS: [i32; NUMBER_COUNT] = [0, 42, -7, 0xffff, 0x1234, i32::MAX];
const TEMPLATE_NAMES: [&[u8]; NAME_SLOT_COUNT] = [
    b"England",
    b"",
    b"a name with spaces",
    b"3",
    b"%STRING0",
    b"five",
    b"the last slot",
];
const COUNTRY_TEXTS: &[u8] = b"England\0France\0Spain\0Netherlands\0";

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn game_with_message_arguments(player_nation: i16, year: i16) -> Game {
    let mut game = Game::blank();
    game.message_arguments = patterned_arguments();
    for (slot, name) in TEMPLATE_NAMES.iter().enumerate() {
        message_arguments::set_name_slot(&mut game.message_arguments, slot as i16, name);
    }
    game.message_arguments.numbers = TEMPLATE_NUMBERS;
    let mut pool = COUNTRY_TEXTS.to_vec();
    pool.resize(TEMPLATE_POOL_BYTES, 0);
    game.text_pool.heap = Heap::locked_over(pool);
    game.text_pool.count = 4;
    game.nation_names = [0, 1, 2, 3];
    set_header_i16(&mut game, HEADER_PLAYER_NATION_OFFSET, player_nation);
    set_header_i16(&mut game, HEADER_YEAR_OFFSET, year);
    game
}

fn template_holding(text: &[u8]) -> [u8; TEMPLATE_BYTES] {
    let mut template: [u8; TEMPLATE_BYTES] =
        std::array::from_fn(|position| 0x80 | pattern_byte(position, text.len()));
    template[..text.len()].copy_from_slice(text);
    template[text.len()] = 0;
    template
}

/// A template without a place; each kind of place alone, at the start, in the middle and
/// at the end, in the case the original asks for and in the other; each word followed by
/// more letters; every name slot and every number; a blank before a digit; a mark before
/// nothing and before a character that names no place; and all the places in one
/// template. Each for a player of the first and the last nation, in a year and a year
/// below zero.
///
/// Left out, and refused by the port: a place whose digit is missing at the end of the
/// template, a digit that names no slot or number, and a hexadecimal number of more than
/// four digits (B62).
#[test]
fn expand_text_template_matches_the_original() {
    const TEMPLATES: [&[u8]; 44] = [
        b"",
        b"plain text",
        b"%%",
        b"100%% sure",
        b"50%",
        b"%x marks",
        b"a%",
        b"%STRING0",
        b"to %STRING0 from %STRING2.",
        b"%string3%String5%sTrInG6",
        b"%STRING1|%STRING4|",
        b"%STRINGx",
        b"%STRING 3",
        b"%STRING1 2",
        b"%STRIN0",
        b"%NUMBER0",
        b"%NUMBER1 and %NUMBER2",
        b"%NUMBER3%NUMBER4%NUMBER5",
        b"%number1",
        b"%Number1",
        b"%NUMBERS",
        b"%NUMBER+1x",
        b"%HEX0",
        b"%HEX1h",
        b"0x%HEX3, 0x%HEX4",
        b"%hex1",
        b"%HEXx",
        b"%COUNTRY",
        b"the %COUNTRY crown",
        b"%COUNTRYSIDE",
        b"%country",
        b"%COUNTR",
        b"%YEAR",
        b"in %YEAR.",
        b"%YEARS",
        b"%year",
        b"%YEA",
        b"%%STRING0",
        b"%%%STRING0",
        b"%STRING0%%",
        b"%YEAR%COUNTRY%HEX1%NUMBER1%STRING0%%",
        b"%S",
        b"% STRING0",
        b"%STRING0%",
    ];
    const PLAYERS_AND_YEARS: [(i16, i16); 3] = [(0, 1492), (3, -5), (1, 0)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for template_text in TEMPLATES {
        for (player_nation, year) in PLAYERS_AND_YEARS {
            let game = game_with_message_arguments(player_nation, year);
            let mut template = template_holding(template_text);
            let mut message: [u8; MESSAGE_BYTES] =
                std::array::from_fn(|position| 0x80 | pattern_byte(position, 5));
            oracle_input.extend(template);
            oracle_input.extend(game.message_arguments.names);
            for number in game.message_arguments.numbers {
                oracle_input.extend(number.to_le_bytes());
            }
            for name_number in game.nation_names {
                oracle_input.extend(name_number.to_le_bytes());
            }
            oracle_input.extend(player_nation.to_le_bytes());
            oracle_input.extend(year.to_le_bytes());
            oracle_input.extend(game.text_pool.count.to_le_bytes());
            oracle_input.extend(game.text_pool.heap.memory.as_ref().expect("a block"));
            oracle_input.extend(message);

            message_arguments::expand_text_template(&game, &mut template, &mut message);
            ported_results.extend(message);
            ported_results.extend(template);
        }
    }
    assert_matches_original("expand_text_template", &oracle_input, &ported_results);
}

fn expand(template_text: &[u8]) {
    let game = game_with_message_arguments(0, 1492);
    let mut template = template_holding(template_text);
    message_arguments::expand_text_template(&game, &mut template, &mut [0; MESSAGE_BYTES]);
}

#[test]
#[should_panic(expected = "steps past the end of its template")]
fn expand_text_template_refuses_a_place_without_its_digit_at_the_end() {
    expand(b"to %STRING");
}

#[test]
#[should_panic(expected = "would write tens of thousands of zeros")]
fn expand_text_template_refuses_a_long_hexadecimal_number() {
    expand(b"%HEX2");
}

#[test]
#[should_panic(expected = "would read name slot 7")]
fn expand_text_template_refuses_a_name_slot_past_the_last() {
    expand(b"%STRING7");
}

#[test]
#[should_panic(expected = "would read number 6")]
fn expand_text_template_refuses_a_number_past_the_last() {
    expand(b"%NUMBER6");
}
