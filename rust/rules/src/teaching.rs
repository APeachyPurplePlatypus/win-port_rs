//! How far each colonist of the current colony has got in being taught a speciality.
//!
//! The colony keeps a number from 0 to 15 for each colonist, two to a byte: an even
//! colonist's in the low half, an odd colonist's in the high half.

use crate::arithmetic::min_int_1018_b329;
use crate::colony::{Colony, TEACHING_PROGRESS_OFFSET};
use crate::game::Game;
use crate::record::{field_position, table_byte, table_byte_mut};

const MOST_PROGRESS: i16 = 15;
const HALF_BYTE_BITS: u32 = 4;
const LOW_HALF: u8 = 0x0f;
const HIGH_HALF: u8 = 0xf0;

fn is_colonist_of_current_colony(game: &Game, colonist: i16) -> bool {
    let population = game.colonies[game.current.colony_record].population();
    i16::from(population) > colonist
}

/// Where the byte shared by `colonist` and its neighbour lies in the colony table. The
/// original does not check for a negative colonist, which reads before the progress bytes.
fn shared_byte_position(game: &Game, colonist: i16) -> i32 {
    let current_colony = game.current.colony_record as i16;
    field_position::<Colony>(current_colony, TEACHING_PROGRESS_OFFSET) + i32::from(colonist >> 1)
}

fn is_kept_in_high_half(colonist: i16) -> bool {
    colonist & 1 != 0
}

/// The original's `get_progress`: how far a colonist of the current colony has got in being
/// taught; nothing for a number past the colony's colonists.
pub fn get_progress(game: &Game, colonist: i16) -> i16 {
    if !is_colonist_of_current_colony(game, colonist) {
        return 0;
    }
    let position = shared_byte_position(game, colonist);
    let shared_byte = table_byte(&game.colonies, position, "get_progress");
    let progress = if is_kept_in_high_half(colonist) {
        shared_byte >> HALF_BYTE_BITS
    } else {
        shared_byte & LOW_HALF
    };
    i16::from(progress)
}

/// The original's `set_progress`: records how far a colonist of the current colony has got,
/// 15 at most; a number past the colony's colonists changes nothing.
pub fn set_progress(game: &mut Game, colonist: i16, progress: i16) {
    if !is_colonist_of_current_colony(game, colonist) {
        return;
    }
    let capped_progress = min_int_1018_b329(progress, MOST_PROGRESS);
    let position = shared_byte_position(game, colonist);
    let shared_byte = table_byte_mut(&mut game.colonies, position, "set_progress");
    // The original does not keep the progress to its half of the byte: a negative one also
    // sets bits of the neighbouring colonist's half.
    if is_kept_in_high_half(colonist) {
        *shared_byte = (*shared_byte & LOW_HALF) | (capped_progress << HALF_BYTE_BITS) as u8;
    } else {
        *shared_byte = (*shared_byte & HIGH_HALF) | capped_progress as u8;
    }
}

/// The original's `spec_nibble_tier`: which quarter of the way to a speciality a colonist
/// of the current colony has got to: 0 below 4, 1 below 8, 2 below 15, 3 at 15.
pub fn spec_nibble_tier(game: &Game, colonist: i16) -> i16 {
    match get_progress(game, colonist) {
        progress if progress >= MOST_PROGRESS => 3,
        progress if progress >= 8 => 2,
        progress if progress >= 4 => 1,
        _ => 0,
    }
}
