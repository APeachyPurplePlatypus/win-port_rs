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
