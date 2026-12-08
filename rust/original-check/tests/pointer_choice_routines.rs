//! The routines that choose one of two numbers by where it is kept give the same results
//! as the original ones.
//!
//! Comparing two numbers gives the same answer at the original's 16 bits and at the
//! oracle's 32, so nothing is left out for the width. The pairs are a sample: all of them
//! would be four thousand million.

use colonization_rules::arithmetic::{
    max_ptr_1018_b55a, max_ptr_1020_e7e6, max_ptr_1028_e5ff, max_ptr_1030_f4a6, max_ptr_1038_8d92,
    max_ptr_1040_b582, max_ptr_1048_efef, max_ptr_1050_97d1, min_char_ptr_1020_b2f3,
    min_char_ptr_1030_f50a, min_char_ptr_1048_efbd, min_ptr_1010_f2b7, min_ptr_1020_b325,
    min_ptr_1020_e818, min_ptr_1028_e5cd, min_ptr_1030_f474, min_ptr_1038_8dc4, min_ptr_1048_f021,
    min_ptr_1050_979f,
};
use original_check::assert_matches_original;

const NUMBERS_NEAR_ZERO: std::ops::RangeInclusive<i16> = -40..=40;
const NUMBERS_AT_THE_EDGES: [i16; 8] = [
    i16::MIN,
    i16::MIN + 1,
    -257,
    -256,
    255,
    256,
    i16::MAX - 1,
    i16::MAX,
];

type Choice = for<'number> fn(&'number i16, &'number i16) -> &'number i16;

/// Every pair of the numbers near zero and at the edges of 16 bits, equal pairs among
/// them. Each number of a pair is kept in a place of its own, so that for an equal pair the
/// place chosen shows.
fn assert_choice_matches(routine: &str, choose: Choice) {
    let numbers: Vec<i16> = NUMBERS_NEAR_ZERO.chain(NUMBERS_AT_THE_EDGES).collect();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first in &numbers {
        for second in &numbers {
            let (first, second) = (*first, *second);
            oracle_input.extend(first.to_le_bytes());
            oracle_input.extend(second.to_le_bytes());
            let is_second_chosen = std::ptr::eq(choose(&first, &second), &second);
            ported_results.push(u8::from(is_second_chosen));
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

macro_rules! choice_tests {
    ($($test_name:ident: $routine:ident;)*) => {$(
        #[test]
        fn $test_name() {
            assert_choice_matches(stringify!($routine), $routine);
        }
    )*};
}

choice_tests! {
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

type SmallChoice = for<'number> fn(&'number i8, &'number i8) -> &'number i8;

/// Every pair of numbers a signed byte holds.
fn assert_small_choice_matches(routine: &str, choose: SmallChoice) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first in i8::MIN..=i8::MAX {
        for second in i8::MIN..=i8::MAX {
            oracle_input.extend(first.to_le_bytes());
            oracle_input.extend(second.to_le_bytes());
            let is_second_chosen = std::ptr::eq(choose(&first, &second), &second);
            ported_results.push(u8::from(is_second_chosen));
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn min_char_ptr_1020_b2f3_matches_the_original() {
    assert_small_choice_matches("min_char_ptr_1020_b2f3", min_char_ptr_1020_b2f3);
}

#[test]
fn min_char_ptr_1030_f50a_matches_the_original() {
    assert_small_choice_matches("min_char_ptr_1030_f50a", min_char_ptr_1030_f50a);
}

#[test]
fn min_char_ptr_1048_efbd_matches_the_original() {
    assert_small_choice_matches("min_char_ptr_1048_efbd", min_char_ptr_1048_efbd);
}
