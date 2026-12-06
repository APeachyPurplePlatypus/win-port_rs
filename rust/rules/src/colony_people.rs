//! The current colony's colonists: how far each has come in learning a trade, and how many
//! of them side with the rebels.

use crate::colony::{Colony, TEACHING_PROGRESS_OFFSET};
use crate::game::Game;
use crate::nation::has_father;
use crate::record::{field_position, table_byte, table_byte_mut};

const SIMON_BOLIVAR: i16 = 18;
const REBEL_PERCENT_FROM_BOLIVAR: i16 = 20;
const HIGHEST_REBEL_PERCENT: i16 = 100;
const WHOLE_IN_PERCENT: i32 = 100;

/// The original's `colony_rebel`: the percentage of the current colony that sides with the
/// rebels: its bells against the bells it needs, more with Simon Bolivar, at most 100.
pub fn colony_rebel(game: &Game) -> i16 {
    let colony = &game.colonies[game.current.colony_record];
    let bells_needed = colony.bells_needed();
    let percent_from_bells = if bells_needed > 0 {
        colony.bells().wrapping_mul(WHOLE_IN_PERCENT) / bells_needed
    } else {
        0
    };
    let mut rebel_percent = percent_from_bells as i16;
    if has_father(&game.nations, i16::from(colony.nation()), SIMON_BOLIVAR) {
        rebel_percent = rebel_percent.wrapping_add(REBEL_PERCENT_FROM_BOLIVAR);
    }
    rebel_percent.min(HIGHEST_REBEL_PERCENT)
}

const HIGHEST_PROGRESS: i16 = 15;
const LOW_HALF: u8 = 0x0f;
const HIGH_HALF: u8 = 0xf0;
const HALF_BYTE_SHIFT: u32 = 4;

/// The original's `get_progress`: how far a colonist of the current colony has come in
/// learning, 0 to 15; nothing for a number at or past the colony's population. A negative
/// number below the population reads the bytes before the progress.
pub fn get_progress(game: &Game, colonist: i16) -> i16 {
    if !is_below_population(game, colonist) {
        return 0;
    }
    let shared_byte = table_byte(
        &game.colonies,
        progress_position(game, colonist),
        "get_progress",
    );
    let progress = if is_in_high_half(colonist) {
        shared_byte >> HALF_BYTE_SHIFT
    } else {
        shared_byte & LOW_HALF
    };
    i16::from(progress)
}

/// The original's `set_progress`: records how far a colonist of the current colony has come
/// in learning, at most 15; does nothing for a number at or past the colony's population.
pub fn set_progress(game: &mut Game, colonist: i16, progress: i16) {
    if !is_below_population(game, colonist) {
        return;
    }
    // BUG(1995) B80: the progress is capped but has no floor, so a negative progress for an
    // even-numbered colonist also sets bits of the next colonist's progress.
    let capped_progress = progress.min(HIGHEST_PROGRESS) as u8;
    let (bits_of_the_other_colonist, new_bits) = if is_in_high_half(colonist) {
        (LOW_HALF, capped_progress << HALF_BYTE_SHIFT)
    } else {
        (HIGH_HALF, capped_progress)
    };
    let position = progress_position(game, colonist);
    let shared_byte = table_byte_mut(&mut game.colonies, position, "set_progress");
    *shared_byte = (*shared_byte & bits_of_the_other_colonist) | new_bits;
}

fn is_below_population(game: &Game, colonist: i16) -> bool {
    let population = game.colonies[game.current.colony_record].population();
    i16::from(population) > colonist
}

fn is_in_high_half(colonist: i16) -> bool {
    colonist & 1 != 0
}

fn progress_position(game: &Game, colonist: i16) -> i32 {
    let current_colony = game.current.colony_record as i16;
    field_position::<Colony>(current_colony, TEACHING_PROGRESS_OFFSET) + i32::from(colonist >> 1)
}
