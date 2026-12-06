//! The remaining copies of the small numeric helpers give the same results as the original
//! ones.
//!
//! The original was compiled with a 16-bit `int` and the comparison program with a 32-bit
//! one. Each test says which inputs that difference rules out.

use colonization_rules::arithmetic::{
    identity_ptr_1008_d74e, identity_ptr_1068_9625, identity_ptr_1068_9991, identity_ptr_1070_97ee,
    max_abs, max_char_ptr, max_int_1008_ce9c, max_int_1010_e632, max_int_1038_e46c,
    max_int_1040_445d, max_int_1040_aab7, max_int_1050_836b, max_int_1058_c226, max_int_1060_63f4,
    max_int_1068_98e4, max_int_1068_d81a, max_long_1018_b375, max_long_1030_ec52,
    max_long_1048_dd87, max_ptr_1018_b55a, max_ptr_1020_e7e6, max_ptr_1028_e5ff, max_ptr_1030_f4a6,
    max_ptr_1038_8d92, max_ptr_1040_b582, max_ptr_1048_efef, max_ptr_1050_97d1,
    min_char_ptr_1020_b2f3, min_char_ptr_1030_f50a, min_char_ptr_1048_efbd, min_int_1008_ce76,
    min_int_1020_e715, min_int_1028_e376, min_int_1038_e446, min_int_1040_4483, min_int_1040_aadd,
    min_int_1050_91c4, min_int_1058_be68, min_int_1060_641a, min_int_1068_9847, min_int_1068_d7f4,
    min_int_1070_ddd8, min_long_1018_b3a3, min_long_1020_a997, min_long_1028_e39c,
    min_long_1048_ddb5, min_long_1070_de2b, min_ptr_1010_f2b7, min_ptr_1020_b325,
    min_ptr_1020_e818, min_ptr_1028_e5cd, min_ptr_1030_f474, min_ptr_1038_8dc4, min_ptr_1048_f021,
    min_ptr_1050_979f, minimax, swap, swap_long, swap_word_identity_1038_e4e2,
    swap_word_identity_1068_9518,
};
use original_check::assert_matches_original;

/// Every number near zero, where the sign of a number changes.
const NUMBERS_NEAR_ZERO: std::ops::RangeInclusive<i16> = -130..=130;
/// The ends of the 16-bit range and of its bytes, where a comparison at the wrong width or
/// signedness would show.
const NUMBERS_AT_THE_EDGES: [i16; 16] = [
    i16::MIN,
    i16::MIN + 1,
    i16::MIN + 2,
    -16385,
    -16384,
    -257,
    -256,
    -255,
    255,
    256,
    257,
    16383,
    16384,
    i16::MAX - 2,
    i16::MAX - 1,
    i16::MAX,
];

fn telling_numbers() -> Vec<i16> {
    NUMBERS_NEAR_ZERO.chain(NUMBERS_AT_THE_EDGES).collect()
}

/// The edges again with only the nearest numbers to zero: few enough to take three at a time.
fn few_telling_numbers() -> Vec<i16> {
    (-3..=3).chain(NUMBERS_AT_THE_EDGES).collect()
}

fn every_pair_of<Number: Copy>(numbers: &[Number]) -> Vec<(Number, Number)> {
    numbers
        .iter()
        .flat_map(|first| numbers.iter().map(move |second| (*first, *second)))
        .collect()
}

fn assert_two_number_routine_matches(
    routine: &str,
    argument_pairs: &[(i16, i16)],
    ported_routine: fn(i16, i16) -> i16,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (first, second) in argument_pairs {
        oracle_input.extend(first.to_le_bytes());
        oracle_input.extend(second.to_le_bytes());
        ported_results.extend(ported_routine(*first, *second).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Comparing two numbers gives the same answer at 16 and at 32 bits, so nothing is left out
/// for the width; the pairs are a sample because all of them would be four thousand million.
macro_rules! two_number_routine_tests {
    ($($test_name:ident: $routine:ident;)*) => {$(
        #[test]
        fn $test_name() {
            assert_two_number_routine_matches(
                stringify!($routine),
                &every_pair_of(&telling_numbers()),
                $routine,
            );
        }
    )*};
}

two_number_routine_tests! {
    min_int_1008_ce76_matches_the_original: min_int_1008_ce76;
    min_int_1020_e715_matches_the_original: min_int_1020_e715;
    min_int_1028_e376_matches_the_original: min_int_1028_e376;
    min_int_1038_e446_matches_the_original: min_int_1038_e446;
    min_int_1040_4483_matches_the_original: min_int_1040_4483;
    min_int_1040_aadd_matches_the_original: min_int_1040_aadd;
    min_int_1050_91c4_matches_the_original: min_int_1050_91c4;
    min_int_1058_be68_matches_the_original: min_int_1058_be68;
    min_int_1060_641a_matches_the_original: min_int_1060_641a;
    min_int_1068_9847_matches_the_original: min_int_1068_9847;
    min_int_1068_d7f4_matches_the_original: min_int_1068_d7f4;
    min_int_1070_ddd8_matches_the_original: min_int_1070_ddd8;
    max_int_1008_ce9c_matches_the_original: max_int_1008_ce9c;
    max_int_1010_e632_matches_the_original: max_int_1010_e632;
    max_int_1038_e46c_matches_the_original: max_int_1038_e46c;
    max_int_1040_445d_matches_the_original: max_int_1040_445d;
    max_int_1040_aab7_matches_the_original: max_int_1040_aab7;
    max_int_1050_836b_matches_the_original: max_int_1050_836b;
    max_int_1058_c226_matches_the_original: max_int_1058_c226;
    max_int_1060_63f4_matches_the_original: max_int_1060_63f4;
    max_int_1068_98e4_matches_the_original: max_int_1068_98e4;
    max_int_1068_d81a_matches_the_original: max_int_1068_d81a;
}

/// An offset of -32768 is left out: negating it gives -32768 again in 16 bits and +32768 in
/// the comparison program's 32, so the two then disagree about which offset is the longer.
#[test]
fn max_abs_matches_the_original() {
    let offsets: Vec<i16> = telling_numbers()
        .into_iter()
        .filter(|offset| *offset != i16::MIN)
        .collect();
    assert_two_number_routine_matches("max_abs", &every_pair_of(&offsets), max_abs);
}

/// This is the port alone: see the test above.
#[test]
fn max_abs_keeps_the_lowest_offset_negative() {
    assert_eq!(max_abs(i16::MIN, 0), 0);
    assert_eq!(max_abs(i16::MIN, -5), 5);
    assert_eq!(max_abs(3, i16::MIN), 3);
    assert_eq!(max_abs(i16::MIN, i16::MIN), i16::MIN);
}

/// The values a 16-bit half of a 32-bit number changes its meaning at.
const TELLING_HALVES: [u16; 7] = [0, 1, 0x00ff, 0x7fff, 0x8000, 0xff00, 0xffff];

/// Every pairing of telling halves: numbers that differ only in the upper half, only in the
/// lower, or in both in opposite directions, where a comparison of one half alone, or of the
/// lower half as signed, would show.
fn telling_long_words() -> Vec<u32> {
    every_pair_of(&TELLING_HALVES)
        .into_iter()
        .map(|(upper_half, lower_half)| (u32::from(upper_half) << 16) | u32::from(lower_half))
        .collect()
}

fn telling_long_numbers() -> Vec<i32> {
    telling_long_words()
        .into_iter()
        .map(|long_word| long_word as i32)
        .collect()
}

fn assert_two_long_routine_matches(routine: &str, ported_routine: fn(i32, i32) -> i32) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (first, second) in every_pair_of(&telling_long_numbers()) {
        oracle_input.extend(first.to_le_bytes());
        oracle_input.extend(second.to_le_bytes());
        ported_results.extend(ported_routine(first, second).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// A `long` is 32 bits in the original and in the comparison program, so nothing is left out
/// for the width; the pairs are a sample.
macro_rules! two_long_routine_tests {
    ($($test_name:ident: $routine:ident;)*) => {$(
        #[test]
        fn $test_name() {
            assert_two_long_routine_matches(stringify!($routine), $routine);
        }
    )*};
}

two_long_routine_tests! {
    min_long_1018_b3a3_matches_the_original: min_long_1018_b3a3;
    min_long_1020_a997_matches_the_original: min_long_1020_a997;
    min_long_1028_e39c_matches_the_original: min_long_1028_e39c;
    min_long_1048_ddb5_matches_the_original: min_long_1048_ddb5;
    min_long_1070_de2b_matches_the_original: min_long_1070_de2b;
    max_long_1018_b375_matches_the_original: max_long_1018_b375;
    max_long_1030_ec52_matches_the_original: max_long_1030_ec52;
    max_long_1048_dd87_matches_the_original: max_long_1048_dd87;
}

/// What the oracle answers for the pointer a routine returned.
const CHOSE_FIRST: u8 = 0;
const CHOSE_SECOND: u8 = 1;
const CHOSE_NEITHER: u8 = 2;

fn choice_made<Number>(chosen: &Number, first: &Number, second: &Number) -> u8 {
    if std::ptr::eq(chosen, second) {
        CHOSE_SECOND
    } else if std::ptr::eq(chosen, first) {
        CHOSE_FIRST
    } else {
        CHOSE_NEITHER
    }
}

type NumberPointerRoutine = for<'a> fn(&'a i16, &'a i16) -> &'a i16;
type BytePointerRoutine = for<'a> fn(&'a i8, &'a i8) -> &'a i8;

fn assert_number_pointer_routine_matches(routine: &str, ported_routine: NumberPointerRoutine) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (first, second) in every_pair_of(&telling_numbers()) {
        oracle_input.extend(first.to_le_bytes());
        oracle_input.extend(second.to_le_bytes());
        ported_results.push(choice_made(
            ported_routine(&first, &second),
            &first,
            &second,
        ));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// What is compared is which of the two pointers comes back, equal numbers included.
/// Comparing two numbers gives the same answer at 16 and at 32 bits, so nothing is left out
/// for the width; the pairs are a sample. The same pointer passed twice is not a case: the
/// port's two references are always to different places.
macro_rules! number_pointer_routine_tests {
    ($($test_name:ident: $routine:ident;)*) => {$(
        #[test]
        fn $test_name() {
            assert_number_pointer_routine_matches(stringify!($routine), $routine);
        }
    )*};
}

number_pointer_routine_tests! {
    max_ptr_1018_b55a_matches_the_original: max_ptr_1018_b55a;
    max_ptr_1020_e7e6_matches_the_original: max_ptr_1020_e7e6;
    max_ptr_1028_e5ff_matches_the_original: max_ptr_1028_e5ff;
    max_ptr_1030_f4a6_matches_the_original: max_ptr_1030_f4a6;
    max_ptr_1038_8d92_matches_the_original: max_ptr_1038_8d92;
    max_ptr_1040_b582_matches_the_original: max_ptr_1040_b582;
    max_ptr_1048_efef_matches_the_original: max_ptr_1048_efef;
    max_ptr_1050_97d1_matches_the_original: max_ptr_1050_97d1;
    min_ptr_1010_f2b7_matches_the_original: min_ptr_1010_f2b7;
    min_ptr_1020_b325_matches_the_original: min_ptr_1020_b325;
    min_ptr_1020_e818_matches_the_original: min_ptr_1020_e818;
    min_ptr_1028_e5cd_matches_the_original: min_ptr_1028_e5cd;
    min_ptr_1030_f474_matches_the_original: min_ptr_1030_f474;
    min_ptr_1038_8dc4_matches_the_original: min_ptr_1038_8dc4;
    min_ptr_1048_f021_matches_the_original: min_ptr_1048_f021;
    min_ptr_1050_979f_matches_the_original: min_ptr_1050_979f;
}

fn assert_byte_pointer_routine_matches(routine: &str, ported_routine: BytePointerRoutine) {
    let every_byte: Vec<i8> = (i8::MIN..=i8::MAX).collect();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (first, second) in every_pair_of(&every_byte) {
        oracle_input.extend(first.to_le_bytes());
        oracle_input.extend(second.to_le_bytes());
        ported_results.push(choice_made(
            ported_routine(&first, &second),
            &first,
            &second,
        ));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Every pair of bytes. The comparison program's compiler reads a plain `char` as signed;
/// that the 1995 compiler did too is taken from its default, not shown by this test.
macro_rules! byte_pointer_routine_tests {
    ($($test_name:ident: $routine:ident;)*) => {$(
        #[test]
        fn $test_name() {
            assert_byte_pointer_routine_matches(stringify!($routine), $routine);
        }
    )*};
}

byte_pointer_routine_tests! {
    max_char_ptr_matches_the_original: max_char_ptr;
    min_char_ptr_1020_b2f3_matches_the_original: min_char_ptr_1020_b2f3;
    min_char_ptr_1030_f50a_matches_the_original: min_char_ptr_1030_f50a;
    min_char_ptr_1048_efbd_matches_the_original: min_char_ptr_1048_efbd;
}

fn assert_one_number_routine_matches(routine: &str, ported_routine: fn(i16) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for word in i16::MIN..=i16::MAX {
        oracle_input.extend(word.to_le_bytes());
        ported_results.extend(ported_routine(word).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn swap_word_identity_1038_e4e2_matches_the_original() {
    assert_one_number_routine_matches("swap_word_identity_1038_e4e2", swap_word_identity_1038_e4e2);
}

#[test]
fn swap_word_identity_1068_9518_matches_the_original() {
    assert_one_number_routine_matches("swap_word_identity_1068_9518", swap_word_identity_1068_9518);
}

/// 32-bit numbers with every value of each byte in turn, the other bytes distinct, so that a
/// byte lost or put in the wrong place shows; and the telling ones.
fn long_words_through_every_byte() -> Vec<u32> {
    const OTHER_BYTES: u32 = 0x1234_5678;
    const BYTES_IN_A_LONG_WORD: u32 = 4;

    let mut long_words = telling_long_words();
    for byte_position in 0..BYTES_IN_A_LONG_WORD {
        let shift = byte_position * 8;
        for byte in 0..=u32::from(u8::MAX) {
            long_words.push((OTHER_BYTES & !(0xff << shift)) | (byte << shift));
        }
    }
    long_words
}

fn assert_one_long_routine_matches(routine: &str, ported_routine: impl Fn(u32) -> u32) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for long_word in long_words_through_every_byte() {
        oracle_input.extend(long_word.to_le_bytes());
        ported_results.extend(ported_routine(long_word).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// A `long` is 32 bits on both sides; the numbers are a sample.
#[test]
fn identity_ptr_1008_d74e_matches_the_original() {
    assert_one_long_routine_matches("identity_ptr_1008_d74e", |long_word| {
        identity_ptr_1008_d74e(long_word as i32) as u32
    });
}

#[test]
fn identity_ptr_1068_9991_matches_the_original() {
    assert_one_long_routine_matches("identity_ptr_1068_9991", |long_word| {
        identity_ptr_1068_9991(long_word as i32) as u32
    });
}

/// A pointer is 32 bits on both sides, though the original's is a segment and an offset. The
/// port's stand-in for one here is the 32 bits themselves; neither side follows it.
#[test]
fn identity_ptr_1068_9625_matches_the_original() {
    assert_one_long_routine_matches("identity_ptr_1068_9625", identity_ptr_1068_9625::<u32>);
}

#[test]
fn identity_ptr_1070_97ee_matches_the_original() {
    assert_one_long_routine_matches("identity_ptr_1070_97ee", identity_ptr_1070_97ee::<u32>);
}

#[test]
fn swap_long_matches_the_original() {
    assert_one_long_routine_matches("swap_long", swap_long);
}

/// Comparing numbers gives the same answer at 16 and at 32 bits, so nothing is left out for
/// the width. The lowest above the highest is included. The triples are a sample.
#[test]
fn minimax_matches_the_original() {
    let numbers = few_telling_numbers();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (value, lowest) in every_pair_of(&numbers) {
        for highest in &numbers {
            oracle_input.extend(value.to_le_bytes());
            oracle_input.extend(lowest.to_le_bytes());
            oracle_input.extend(highest.to_le_bytes());
            ported_results.extend(minimax(value, lowest, *highest).to_le_bytes());
        }
    }
    assert_matches_original("minimax", &oracle_input, &ported_results);
}

/// Nothing is calculated, so nothing is left out for the width. The same pointer passed
/// twice is not a case: the port's two references are always to different places.
#[test]
fn swap_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (mut first, mut second) in every_pair_of(&telling_numbers()) {
        oracle_input.extend(first.to_le_bytes());
        oracle_input.extend(second.to_le_bytes());
        swap(&mut first, &mut second);
        ported_results.extend(first.to_le_bytes());
        ported_results.extend(second.to_le_bytes());
    }
    assert_matches_original("swap", &oracle_input, &ported_results);
}
