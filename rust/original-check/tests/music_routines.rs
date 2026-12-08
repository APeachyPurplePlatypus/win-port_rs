//! The routines that choose what music plays give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::music::{
    load_tray, music_by_number, music_set_next_group, set_mood, sound_queue,
};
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

/// Every 16-bit group, named over a group that differs from it.
#[test]
fn music_set_next_group_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for group in i16::MIN..=i16::MAX {
        let group_beforehand = !group;
        oracle_input.extend(group_beforehand.to_le_bytes());
        oracle_input.extend(group.to_le_bytes());

        let mut game = Game::blank();
        game.next_mood = group_beforehand;
        music_set_next_group(&mut game, group);
        ported_results.extend(game.next_mood.to_le_bytes());
    }
    assert_matches_original("music_set_next_group", &oracle_input, &ported_results);
}

/// Every 16-bit number.
#[test]
fn music_by_number_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for number in i16::MIN..=i16::MAX {
        oracle_input.extend(number.to_le_bytes());
        ported_results.extend(music_by_number(number).to_le_bytes());
    }
    assert_matches_original("music_by_number", &oracle_input, &ported_results);
}

/// The note of the game's disc down and up beforehand. One runner of the oracle answers
/// for both routines, so each is compared under its own name with the same cases.
fn assert_game_disc_routines_match(routine: &str) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for was_noted in [false, true] {
        oracle_input.extend(i16::from(was_noted).to_le_bytes());
        let mut game = Game::blank();
        game.is_game_disc_in_drive = was_noted;
        let given_beforehand = sound_queue(&game);
        load_tray(&mut game);
        ported_results.extend(i16::from(game.is_game_disc_in_drive).to_le_bytes());
        ported_results.extend(given_beforehand.to_le_bytes());
        ported_results.extend(sound_queue(&game).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn load_tray_matches_the_original() {
    assert_game_disc_routines_match("LoadTray");
}

#[test]
fn sound_queue_matches_the_original() {
    assert_game_disc_routines_match("soundQueue");
}
