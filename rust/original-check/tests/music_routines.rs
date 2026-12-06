//! The routines that choose what music plays give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::music::set_mood;
use original_check::assert_matches_original;

/// Every 16-bit mood, set over a mood that differs from it. Nothing is left out: the
/// routine stores the number and does no arithmetic on it.
#[test]
fn set_mood_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mood in i16::MIN..=i16::MAX {
        let mood_beforehand = !mood;
        oracle_input.extend(mood_beforehand.to_le_bytes());
        oracle_input.extend(mood.to_le_bytes());

        let mut game = Game::blank();
        game.mood = mood_beforehand;
        set_mood(&mut game, mood);
        ported_results.extend(game.mood.to_le_bytes());
    }
    assert_matches_original("set_mood", &oracle_input, &ported_results);
}
