//! Routines of the original whose answer does not depend on the game: a fixed number, or
//! one of the numbers they were given. Something was compiled out of each and left its
//! shape behind.

use crate::arithmetic::{max_int_1040_aab7, max_ptr_1040_b582};

/// The original's `return_zero_1008_b239`: always zero.
pub fn return_zero_1008_b239() -> i16 {
    0
}

/// The original's `return_zero_1040_74b9`: always zero.
pub fn return_zero_1040_74b9() -> i16 {
    0
}

/// The original's `return_zero_1040_7d05`: always zero.
pub fn return_zero_1040_7d05() -> i16 {
    0
}

/// The original's `return_zero_1040_7d19`: always zero.
pub fn return_zero_1040_7d19() -> i16 {
    0
}

/// The original's `return_zero_1040_a4b7`: always zero.
pub fn return_zero_1040_a4b7() -> i16 {
    0
}

/// The original's `return_zero_1040_a4cb`: always zero.
pub fn return_zero_1040_a4cb() -> i16 {
    0
}

/// The original's `return_one_1038_cf4b`: always one.
pub fn return_one_1038_cf4b() -> i16 {
    1
}

/// What [`save_read_blocks`] and [`save_write_blocks`] report: the blocks were not moved.
pub const BLOCKS_NOT_MOVED: i16 = 1;

/// The original's `save_read_blocks`: meant to read three blocks of the map's regions from
/// a file it never opens, so it reads nothing and always reports failure.
pub fn save_read_blocks() -> i16 {
    BLOCKS_NOT_MOVED
}

/// The original's `save_write_blocks`: meant to write three blocks of the map's regions to
/// a file it never opens, so it writes nothing and always reports failure.
pub fn save_write_blocks() -> i16 {
    BLOCKS_NOT_MOVED
}

/// The original's `ColonyWin_DoExit`: always one: the colony screen may always be left.
pub fn colony_win_do_exit() -> i16 {
    1
}

/// The original's `PediaWin_Close`: always one: the encyclopedia may always be closed.
pub fn pedia_win_close() -> i16 {
    1
}

/// The original's `return_arg2_1040_a4df`: the first of the numbers it is given, which
/// follows a pointer it does not read.
pub fn return_arg2_1040_a4df(answer: i16, _third: i16, _fourth: i16) -> i16 {
    answer
}

/// The original's `return_arg2_1040_a509`: the first of the numbers it is given, which
/// follows a pointer it does not read.
pub fn return_arg2_1040_a509(answer: i16, _third: i16, _fourth: i16) -> i16 {
    answer
}

/// The original's `return_arg2_1040_a572`: the first of the numbers it is given, which
/// follows a pointer it does not read.
pub fn return_arg2_1040_a572(answer: i16, _third: i16, _fourth: i16) -> i16 {
    answer
}

/// The original's `return_arg2_1040_a587`: the first of the numbers it is given, which
/// follows a pointer it does not read.
pub fn return_arg2_1040_a587(answer: i16, _third: i16, _fourth: i16, _fifth: i16) -> i16 {
    answer
}

/// The original's `return_arg2_1040_a59c`: the first of the numbers it is given, which
/// follows a pointer it does not read.
pub fn return_arg2_1040_a59c(answer: i16, _third: i16, _fourth: i16) -> i16 {
    answer
}

/// The original's `write_in_color`: the first of the numbers it is given, which follows a
/// pointer it does not read. The 1995 Windows program writes no coloured text here.
pub fn write_in_color(answer: i16, _third: i16, _fourth: i16) -> i16 {
    answer
}

/// Where something of a width starts when it is centred in a span, never before the
/// span's line starts. Everything the 1995 Windows program centres here has no width.
fn centered_start(x: i16, span_width: i16, centered_width: i16) -> i16 {
    (span_width >> 1)
        .wrapping_add(x)
        .wrapping_sub(centered_width >> 1)
}

/// The original's `center_and_draw`: where a coloured text centred in a span would start,
/// never left of nought. The 1995 Windows program writes no text here.
pub fn center_and_draw(x: i16, span_width: i16, y: i16, color: i16) -> i16 {
    let start = centered_start(x, span_width, return_zero_1040_a4b7());
    write_in_color(max_int_1040_aab7(0, start), y, color)
}

/// The original's `center_and_draw2`: where a text centred in a span would start, never
/// left of nought. The 1995 Windows program writes no text here.
pub fn center_and_draw2(x: i16, span_width: i16, third: i16, fourth: i16, fifth: i16) -> i16 {
    let start = centered_start(x, span_width, return_zero_1040_a4cb());
    return_arg2_1040_a587(*max_ptr_1040_b582(&0, &start), third, fourth, fifth)
}
