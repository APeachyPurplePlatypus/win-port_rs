//! The game's year.

use crate::game::Game;

const SECOND_CENTURY_FIRST_YEAR: i16 = 1600;
const THIRD_CENTURY_FIRST_YEAR: i16 = 1700;

/// The original's `Century`: which century of the game the year is in, counted from zero:
/// before 1600, the 1600s, and 1700 onwards.
pub fn century(game: &Game) -> i16 {
    let year = game.header.year();
    if year >= THIRD_CENTURY_FIRST_YEAR {
        2
    } else if year >= SECOND_CENTURY_FIRST_YEAR {
        1
    } else {
        0
    }
}
