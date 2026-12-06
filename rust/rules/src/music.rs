//! Which group of tunes the game's music plays from.

use crate::game::Game;

/// The original's `set_mood`: changes the group of tunes at once, without waiting for the
/// tune that is playing to end.
pub fn set_mood(game: &mut Game, mood: i16) {
    game.mood = mood;
}
