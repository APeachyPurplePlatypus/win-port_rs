//! The small numeric helpers give the same results as the original ones.
//!
//! The original was compiled with a 16-bit `int` and the comparison program with a 32-bit
//! one. Each test says which inputs that difference rules out.

use colonization_rules::arithmetic::{
    max_abs, max_int_1008_ce9c, max_int_1010_e632, max_int_1018_b34f, max_int_1020_a887,
    max_int_1028_e350, max_int_1030_ead6, max_int_1038_86a6, max_int_1038_e46c, max_int_1040_445d,
    max_int_1040_aab7, max_int_1048_dd61, max_int_1050_836b, max_int_1058_c226, max_int_1060_63f4,
    min_int_1008_ce76, min_int_1010_e5d0, min_int_1018_b329, min_int_1020_a8ad, min_int_1020_e715,
    min_int_1028_e376, min_int_1030_eb20, min_int_1038_8680, min_int_1038_e446, min_int_1040_4483,
    min_int_1040_aadd, min_int_1048_db44, min_int_1050_91c4, min_int_1058_be68, min_int_1060_641a,
    minimax, plus, sort_16x16, swap_word_identity, xy_dist,
};
use colonization_rules::directions::bearing_adjacent;
use original_check::assert_matches_original;

/// Every number near zero, where the sign and the halving of `xy_dist` change.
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

fn every_pair_of(numbers: &[i16]) -> Vec<(i16, i16)> {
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
    min_int_1018_b329_matches_the_original: min_int_1018_b329;
    min_int_1010_e5d0_matches_the_original: min_int_1010_e5d0;
    min_int_1048_db44_matches_the_original: min_int_1048_db44;
    min_int_1038_8680_matches_the_original: min_int_1038_8680;
    min_int_1030_eb20_matches_the_original: min_int_1030_eb20;
    min_int_1020_a8ad_matches_the_original: min_int_1020_a8ad;
    max_int_1030_ead6_matches_the_original: max_int_1030_ead6;
    max_int_1018_b34f_matches_the_original: max_int_1018_b34f;
    max_int_1038_86a6_matches_the_original: max_int_1038_86a6;
    max_int_1020_a887_matches_the_original: max_int_1020_a887;
    max_int_1028_e350_matches_the_original: max_int_1028_e350;
    max_int_1048_dd61_matches_the_original: max_int_1048_dd61;
    min_int_1028_e376_matches_the_original: min_int_1028_e376;
    min_int_1040_4483_matches_the_original: min_int_1040_4483;
    min_int_1058_be68_matches_the_original: min_int_1058_be68;
    min_int_1038_e446_matches_the_original: min_int_1038_e446;
    max_int_1010_e632_matches_the_original: max_int_1010_e632;
    max_int_1040_445d_matches_the_original: max_int_1040_445d;
    max_int_1060_63f4_matches_the_original: max_int_1060_63f4;
    max_int_1050_836b_matches_the_original: max_int_1050_836b;
    min_int_1020_e715_matches_the_original: min_int_1020_e715;
    min_int_1040_aadd_matches_the_original: min_int_1040_aadd;
    min_int_1050_91c4_matches_the_original: min_int_1050_91c4;
    max_int_1008_ce9c_matches_the_original: max_int_1008_ce9c;
    max_int_1038_e46c_matches_the_original: max_int_1038_e46c;
    max_int_1040_aab7_matches_the_original: max_int_1040_aab7;
    max_int_1058_c226_matches_the_original: max_int_1058_c226;
    min_int_1008_ce76_matches_the_original: min_int_1008_ce76;
    min_int_1060_641a_matches_the_original: min_int_1060_641a;
}

#[test]
fn swap_word_identity_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for word in i16::MIN..=i16::MAX {
        oracle_input.extend(word.to_le_bytes());
        ported_results.extend(swap_word_identity(word).to_le_bytes());
    }
    assert_matches_original("swap_word_identity", &oracle_input, &ported_results);
}

/// An offset of -32768 is left out: negating it gives -32768 again in 16 bits and +32768 in
/// the comparison program's 32, so the two then disagree about which offset is the longer.
/// Sums past 32767 are kept: the addition is the last step, and the comparison program's
/// answer is cut to 16 bits, which is the same wrap.
#[test]
fn xy_dist_matches_the_original() {
    let offsets: Vec<i16> = telling_numbers()
        .into_iter()
        .filter(|offset| *offset != i16::MIN)
        .collect();
    assert_two_number_routine_matches("xy_dist", &every_pair_of(&offsets), xy_dist);
}

#[test]
fn xy_dist_keeps_the_lowest_offset_negative() {
    const HALF_OF_LOWEST: i16 = i16::MIN / 2;

    assert_eq!(xy_dist(i16::MIN, 0), HALF_OF_LOWEST);
    assert_eq!(xy_dist(i16::MIN, 5), HALF_OF_LOWEST + 5);
    assert_eq!(xy_dist(-3, i16::MIN), HALF_OF_LOWEST + 3);
    assert_eq!(
        xy_dist(i16::MIN, i16::MIN),
        HALF_OF_LOWEST.wrapping_add(i16::MIN)
    );
}

/// How many entries each list of a sorting case has; the oracle reads this many.
const SORT_CAPACITY: usize = 8;
/// Distinct payloads, so that a payload moved with the wrong key, or equal keys changing
/// places, shows.
const PAYLOADS: [i16; SORT_CAPACITY] = [100, -200, 300, -400, 500, -600, 700, -800];

struct SortCase {
    count: i16,
    keys: [i16; SORT_CAPACITY],
}

impl SortCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        input.extend(self.count.to_le_bytes());
        extend_with_i16s(&mut input, &PAYLOADS);
        extend_with_i16s(&mut input, &self.keys);
        input
    }

    fn ported_result(&self) -> Vec<u8> {
        let mut payloads = PAYLOADS;
        let mut keys = self.keys;
        sort_16x16(self.count, &mut payloads, &mut keys);

        let mut result = Vec::new();
        extend_with_i16s(&mut result, &payloads);
        extend_with_i16s(&mut result, &keys);
        result
    }
}

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

/// Every arrangement of `KEY_CHOICES` over the first `ARRANGED_ENTRY_COUNT` entries: every
/// order, with and without equal keys, that many entries can be in.
fn every_short_arrangement() -> Vec<[i16; SORT_CAPACITY]> {
    const KEY_CHOICES: [i16; 4] = [-2, 0, 1, 7];
    const ARRANGED_ENTRY_COUNT: u32 = 6;
    /// Larger than every choice, so untouched entries past the arranged ones are in order.
    const KEY_OF_OTHER_ENTRIES: i16 = 9;

    let choice_count = KEY_CHOICES.len();
    (0..choice_count.pow(ARRANGED_ENTRY_COUNT))
        .map(|arrangement| {
            let mut keys = [KEY_OF_OTHER_ENTRIES; SORT_CAPACITY];
            let mut remaining = arrangement;
            for key in keys.iter_mut().take(ARRANGED_ENTRY_COUNT as usize) {
                *key = KEY_CHOICES[remaining % choice_count];
                remaining /= choice_count;
            }
            keys
        })
        .collect()
}

/// Keys at the ends of the 16-bit range and of its bytes, falling, rising and mixed.
const KEYS_AT_THE_EDGES: [[i16; SORT_CAPACITY]; 4] = [
    [i16::MAX, 256, 255, 1, 0, -1, -256, i16::MIN],
    [i16::MIN, -256, -1, 0, 1, 255, 256, i16::MAX],
    [0, i16::MIN, i16::MAX, -1, 255, -256, 256, 1],
    [-1, -1, i16::MAX, i16::MIN, i16::MIN, 0, i16::MAX, 0],
];
/// Every count from none to the whole list, and counts below none, which sort nothing.
const COUNTS: [i16; 12] = [-300, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8];

/// Counts past `SORT_CAPACITY` are left out: the original would sort what lies beside the
/// lists, and the port refuses. A count of -32768 is left out as well: in 16 bits one less
/// than it is 32767, so the original would go through 32768 entries, while the comparison
/// program's 32 bits make it sort nothing.
#[test]
fn sort_16x16_matches_the_original() {
    let key_lists = every_short_arrangement()
        .into_iter()
        .chain(KEYS_AT_THE_EDGES);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for keys in key_lists {
        for count in COUNTS {
            let case = SortCase { count, keys };
            oracle_input.extend(case.oracle_input());
            ported_results.extend(case.ported_result());
        }
    }
    assert_matches_original("sort_16x16", &oracle_input, &ported_results);
}

/// The last pair of the 32768 entries is the only one out of order, so sorting it shows the
/// original's 16-bit `count - 1` was followed. This is the port alone: see the test above.
#[test]
fn sort_16x16_treats_the_lowest_count_as_the_highest() {
    const ENTRIES_GONE_THROUGH: usize = 32768;
    const LAST_PAIR: usize = ENTRIES_GONE_THROUGH - 2;

    let rising_keys: Vec<i16> = (0..ENTRIES_GONE_THROUGH)
        .map(|entry| entry as i16)
        .collect();
    let mut keys = rising_keys.clone();
    keys.swap(LAST_PAIR, LAST_PAIR + 1);
    let mut payloads = keys.clone();

    sort_16x16(i16::MIN, &mut payloads, &mut keys);

    assert_eq!(keys, rising_keys);
    assert_eq!(payloads, rising_keys);
}

#[test]
#[should_panic(expected = "sort_16x16 compares 9 entries of a key list that holds 8")]
fn sort_16x16_refuses_a_count_past_its_lists() {
    let mut payloads = PAYLOADS;
    let mut keys = [0; SORT_CAPACITY];
    sort_16x16(9, &mut payloads, &mut keys);
}

/// Left out: the lowest number, which has no magnitude in 16 bits and has one in the
/// oracle's wider `int`.
#[test]
fn max_abs_matches_the_original() {
    let numbers: Vec<i16> = telling_numbers()
        .into_iter()
        .filter(|number| *number != i16::MIN)
        .collect();
    assert_two_number_routine_matches("max_abs", &every_pair_of(&numbers), max_abs);
}

/// Every pair of directions, the numbers around them, and the ends of what 16 bits hold.
///
/// Left out: the highest and the lowest number as the second direction, whose neighbours
/// wrap in 16 bits and do not in the oracle's wider `int`, though the same three low bits
/// are compared either way.
#[test]
fn bearing_adjacent_matches_the_original() {
    let directions: Vec<i16> = (-9..=17).chain([-32_767, 32_766]).collect();
    assert_two_number_routine_matches(
        "bearing_adjacent",
        &every_pair_of(&directions),
        |direction, other_direction| i16::from(bearing_adjacent(direction, other_direction)),
    );
}

/// Numbers below, on, between and above bounds that lie the right way round, meet and
/// cross, at the ends of what 16 bits hold as well.
#[test]
fn minimax_matches_the_original() {
    let numbers = [i16::MIN, -32_767, -9, -2, -1, 0, 1, 2, 9, 32_766, i16::MAX];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for number in &numbers {
        for lowest in &numbers {
            for highest in &numbers {
                for argument in [number, lowest, highest] {
                    oracle_input.extend(argument.to_le_bytes());
                }
                ported_results.extend(minimax(*number, *lowest, *highest).to_le_bytes());
            }
        }
    }
    assert_matches_original("minimax", &oracle_input, &ported_results);
}

/// Every byte with sums that stay below, reach and pass 255, and that fall below nought.
///
/// Left out: numbers added above 32512, whose sum with a byte the oracle's wider `int`
/// would not wrap as the original's does.
#[test]
fn plus_matches_the_original() {
    const ADDED: [i16; 15] = [
        i16::MIN,
        -32_767,
        -300,
        -256,
        -255,
        -1,
        0,
        1,
        2,
        100,
        254,
        255,
        256,
        300,
        32_512,
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in 0..=u8::MAX {
        for added in ADDED {
            oracle_input.extend([byte, 0]);
            oracle_input.extend(added.to_le_bytes());
            let mut sum = byte;
            plus(&mut sum, added);
            ported_results.push(sum);
        }
    }
    assert_matches_original("plus", &oracle_input, &ported_results);
}
