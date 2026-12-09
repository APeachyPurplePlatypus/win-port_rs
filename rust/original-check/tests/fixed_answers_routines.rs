//! The routines whose answer does not depend on the game give the same answers as the
//! original ones.
//!
//! The numbers handed over fit 16 bits and none is worked on, so nothing is left out for the
//! oracle's wider `int`.

use colonization_rules::fixed_answers::{
    center_and_draw, center_and_draw2, return_arg2_1040_a4df, return_arg2_1040_a509,
    return_arg2_1040_a572, return_arg2_1040_a587, return_arg2_1040_a59c, return_one_1038_cf4b,
    return_zero_1008_b239, return_zero_1040_74b9, return_zero_1040_7d05, return_zero_1040_7d19,
    return_zero_1040_a4b7, return_zero_1040_a4cb, save_read_blocks, save_write_blocks,
    write_in_color,
};
use original_check::assert_matches_original;

const NUMBERS: [i16; 7] = [i16::MIN, -257, -1, 0, 1, 256, i16::MAX];

fn extend_with_i16s(bytes: &mut Vec<u8>, numbers: &[i16]) {
    for number in numbers {
        bytes.extend(number.to_le_bytes());
    }
}

/// Whatever numbers lie where the original's arguments would be, the answer is the same.
fn assert_fixed_answer_matches(routine: &str, ported_routine: fn() -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first in NUMBERS {
        for second in NUMBERS {
            extend_with_i16s(&mut oracle_input, &[first, second, first]);
            ported_results.extend(ported_routine().to_le_bytes());
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

type ThreeNumberRoutine = fn(i16, i16, i16) -> i16;

/// Every pairing of the answer with the numbers that are not read.
fn assert_given_number_matches(routine: &str, ported_routine: ThreeNumberRoutine) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for answer in NUMBERS {
        for third in NUMBERS {
            for fourth in NUMBERS {
                extend_with_i16s(&mut oracle_input, &[answer, third, fourth, third]);
                ported_results.extend(ported_routine(answer, third, fourth).to_le_bytes());
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn return_zero_1008_b239_matches_the_original() {
    assert_fixed_answer_matches("return_zero_1008_b239", return_zero_1008_b239);
}

#[test]
fn return_zero_1040_74b9_matches_the_original() {
    assert_fixed_answer_matches("return_zero_1040_74b9", return_zero_1040_74b9);
}

#[test]
fn return_zero_1040_7d05_matches_the_original() {
    assert_fixed_answer_matches("return_zero_1040_7d05", return_zero_1040_7d05);
}

#[test]
fn return_zero_1040_7d19_matches_the_original() {
    assert_fixed_answer_matches("return_zero_1040_7d19", return_zero_1040_7d19);
}

#[test]
fn return_zero_1040_a4b7_matches_the_original() {
    assert_fixed_answer_matches("return_zero_1040_a4b7", return_zero_1040_a4b7);
}

#[test]
fn return_zero_1040_a4cb_matches_the_original() {
    assert_fixed_answer_matches("return_zero_1040_a4cb", return_zero_1040_a4cb);
}

/// Whatever numbers lie where arguments would be, the answer is the same and no file is
/// read or written.
fn assert_blocks_are_not_moved(routine: &str, ported_routine: fn() -> i16) {
    const FILE_CALLS: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first in NUMBERS {
        for second in NUMBERS {
            extend_with_i16s(&mut oracle_input, &[first, second, first]);
            extend_with_i16s(&mut ported_results, &[ported_routine(), FILE_CALLS]);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn save_read_blocks_matches_the_original() {
    assert_blocks_are_not_moved("save_read_blocks", save_read_blocks);
}

#[test]
fn save_write_blocks_matches_the_original() {
    assert_blocks_are_not_moved("save_write_blocks", save_write_blocks);
}

#[test]
fn return_one_1038_cf4b_matches_the_original() {
    assert_fixed_answer_matches("return_one_1038_cf4b", return_one_1038_cf4b);
}

#[test]
fn return_arg2_1040_a4df_matches_the_original() {
    assert_given_number_matches("return_arg2_1040_a4df", return_arg2_1040_a4df);
}

#[test]
fn return_arg2_1040_a509_matches_the_original() {
    assert_given_number_matches("return_arg2_1040_a509", return_arg2_1040_a509);
}

#[test]
fn return_arg2_1040_a572_matches_the_original() {
    assert_given_number_matches("return_arg2_1040_a572", return_arg2_1040_a572);
}

#[test]
fn return_arg2_1040_a587_matches_the_original() {
    assert_given_number_matches("return_arg2_1040_a587", |answer, third, fourth| {
        return_arg2_1040_a587(answer, third, fourth, third)
    });
}

#[test]
fn return_arg2_1040_a59c_matches_the_original() {
    assert_given_number_matches("return_arg2_1040_a59c", return_arg2_1040_a59c);
}

#[test]
fn write_in_color_matches_the_original() {
    assert_given_number_matches("write_in_color", write_in_color);
}

type CenteringRoutine = fn(i16, i16, [i16; 3]) -> i16;

const CENTERING_ROUTINES: [(&str, CenteringRoutine); 2] = [
    ("center_and_draw", |x, span_width, [y, color, _]| {
        center_and_draw(x, span_width, y, color)
    }),
    (
        "center_and_draw2",
        |x, span_width, [third, fourth, fifth]| {
            center_and_draw2(x, span_width, third, fourth, fifth)
        },
    ),
];

/// Spans that start before, at and after the line's start, of widths even, odd and less
/// than nought, so that the centre falls before, at and after nought.
///
/// Left out: a start and half a width whose sum does not fit 16 bits, which the oracle's
/// wider `int` would not wrap as the original's does.
#[test]
fn the_centering_routines_match_the_original() {
    const STARTS: [i16; 9] = [-3000, -321, -2, -1, 0, 1, 2, 320, 3000];
    const SPAN_WIDTHS: [i16; 11] = [-6000, -640, -3, -2, -1, 0, 1, 2, 3, 640, 6000];
    const PASSED_ON: [[i16; 3]; 3] = [[0, 0, 0], [-1, 7, i16::MAX], [i16::MIN, 300, -9]];

    for (routine, ported_routine) in CENTERING_ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for x in STARTS {
            for span_width in SPAN_WIDTHS {
                for passed_on in PASSED_ON {
                    extend_with_i16s(&mut oracle_input, &[x, span_width]);
                    extend_with_i16s(&mut oracle_input, &passed_on);
                    ported_results.extend(ported_routine(x, span_width, passed_on).to_le_bytes());
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}
