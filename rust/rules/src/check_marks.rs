//! The sixteen numbered marks a list of choices keeps, one bit of a 16-bit number each.

use crate::game::Game;

/// The mark with the given number as its bit. The original shifts by the number's low five
/// bits and keeps the low 16 bits of the result, so the numbers 16 to 31 name no mark and
/// every other number names the mark of its low five bits.
fn bit_of_mark(mark: i16) -> i16 {
    1u32.wrapping_shl(mark as u32) as i16
}

/// The original's `check_mask_reset`: clears every mark.
pub fn check_mask_reset(game: &mut Game) {
    game.check_mask = 0;
}

/// The original's `test_check_mask`: the mark's bit when the mark is set, and 0 when it is
/// not.
pub fn test_check_mask(game: &Game, mark: i16) -> i16 {
    bit_of_mark(mark) & game.check_mask
}

/// The original's `set_flag_bit`: sets a mark, or clears it when `set_or_clear` is 0.
pub fn set_flag_bit(game: &mut Game, mark: i16, set_or_clear: i16) {
    if set_or_clear != 0 {
        game.check_mask |= bit_of_mark(mark);
    } else {
        game.check_mask &= !bit_of_mark(mark);
    }
}
