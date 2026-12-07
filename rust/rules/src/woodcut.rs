//! Which of the game's full-screen pictures the player has already been shown.

use crate::game::{Game, GAME_HEADER_BYTES, WOODCUTS_SEEN_OFFSET};

const BITS_PER_BYTE_SHIFT: u32 = 3;
const BIT_IN_BYTE_MASK: i16 = 7;

/// The original's `woodcut_get`: whether the picture with the given number, counted from 1,
/// has been shown, as the picture's bit of its byte: zero when it has not. The number is not
/// checked: one outside the pictures reads a bit of another part of the game's record.
pub fn woodcut_get(game: &Game, picture_number: i16) -> i16 {
    let picture = picture_number.wrapping_sub(1);
    let offset = WOODCUTS_SEEN_OFFSET as i32 + i32::from(picture >> BITS_PER_BYTE_SHIFT);
    assert!(
        (0..GAME_HEADER_BYTES as i32).contains(&offset),
        "woodcut_get reads byte {offset} of a game record that holds {GAME_HEADER_BYTES}"
    );
    let picture_bit = 1u8 << (picture & BIT_IN_BYTE_MASK);
    i16::from(game.header.0[offset as usize] & picture_bit)
}

/// The original's `woodcut_set`: notes that the picture with the given number, counted
/// from 1, has been shown, or that it has not. The number is checked no more than
/// [`woodcut_get`] checks it.
pub fn woodcut_set(game: &mut Game, picture_number: i16, is_shown: i16) {
    let picture = picture_number.wrapping_sub(1);
    let offset = WOODCUTS_SEEN_OFFSET as i32 + i32::from(picture >> BITS_PER_BYTE_SHIFT);
    assert!(
        (0..GAME_HEADER_BYTES as i32).contains(&offset),
        "woodcut_set writes byte {offset} of a game record that holds {GAME_HEADER_BYTES}"
    );
    let picture_bit = 1u8 << (picture & BIT_IN_BYTE_MASK);
    let seen = &mut game.header.0[offset as usize];
    if is_shown != 0 {
        *seen |= picture_bit;
    } else {
        *seen &= !picture_bit;
    }
}
