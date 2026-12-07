//! The routines that keep the sixteen numbered marks of a list of choices give the same
//! results as the original ones.
//!
//! The original keeps the marks in a 16-bit int and shifts a 16-bit one by the mark's
//! number. The oracle's int is wider, so its low 16 bits are compared: for the numbers 0 to
//! 31 they are what the 16-bit program has. Numbers outside that range are left out, because
//! C leaves a shift by them undefined; the port takes their low five bits, as the 1995
//! program's shift instruction does, which a test at the end shows.

use colonization_rules::check_marks::{check_mask_reset, set_flag_bit, test_check_mask};
use colonization_rules::game::Game;
use original_check::assert_matches_original;

const MARKS_COMPARED: std::ops::Range<i16> = 0..32;

/// No marks, all of them, each alone and each missing.
fn sets_of_marks() -> Vec<i16> {
    let mut sets = vec![0, -1];
    sets.extend((0..16).flat_map(|mark| [(1u16 << mark) as i16, !(1u16 << mark) as i16]));
    sets
}

fn game_with_marks(marks: i16) -> Game {
    let mut game = Game::blank();
    game.check_mask = marks;
    game
}

/// Every 16-bit set of marks.
#[test]
fn check_mask_reset_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for marks in i16::MIN..=i16::MAX {
        oracle_input.extend(marks.to_le_bytes());
        let mut game = game_with_marks(marks);
        check_mask_reset(&mut game);
        ported_results.extend(game.check_mask.to_le_bytes());
    }
    assert_matches_original("check_mask_reset", &oracle_input, &ported_results);
}

#[test]
fn test_check_mask_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for marks in sets_of_marks() {
        for mark in MARKS_COMPARED {
            oracle_input.extend(marks.to_le_bytes());
            oracle_input.extend(mark.to_le_bytes());
            ported_results.extend(test_check_mask(&game_with_marks(marks), mark).to_le_bytes());
        }
    }
    assert_matches_original("test_check_mask", &oracle_input, &ported_results);
}

/// Each mark set and cleared in each set of marks, with zero, one and other numbers that are
/// not zero as the word to set it.
#[test]
fn set_flag_bit_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for marks in sets_of_marks() {
        for mark in MARKS_COMPARED {
            for set_or_clear in [0, 1, -1, 0x100] {
                for value in [marks, mark, set_or_clear] {
                    oracle_input.extend(value.to_le_bytes());
                }
                let mut game = game_with_marks(marks);
                set_flag_bit(&mut game, mark, set_or_clear);
                ported_results.extend(game.check_mask.to_le_bytes());
            }
        }
    }
    assert_matches_original("set_flag_bit", &oracle_input, &ported_results);
}

#[test]
fn a_mark_number_outside_0_to_31_names_the_mark_of_its_low_five_bits() {
    let game = game_with_marks(0b100);
    assert_eq!(test_check_mask(&game, 34), 0b100);
    assert_eq!(test_check_mask(&game, -30), 0b100);
}
