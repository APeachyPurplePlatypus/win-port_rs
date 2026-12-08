//! Routines of the original whose answer does not depend on the game: a fixed number, or
//! one of the numbers they were given. Something was compiled out of each and left its
//! shape behind.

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
