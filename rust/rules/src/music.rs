//! Which group of tunes the game's music plays from.

use crate::game::Game;
use crate::host::CdPlayer;
use crate::random::rand_range;

/// The original's `set_mood`: changes the group of tunes at once, without waiting for the
/// tune that is playing to end.
pub fn set_mood(game: &mut Game, mood: i16) {
    game.mood = mood;
}

/// The original's `music_set_next_group`: names the group of tunes to play from once the
/// tune that is playing ends.
pub fn music_set_next_group(game: &mut Game, group: i16) {
    game.next_mood = group;
}

const TUNE_FOR_ANY_OTHER_NUMBER: i16 = 0x25;
const FIRST_NUMBER_OF_THE_RUN: i16 = 0x0d;
const LAST_NUMBER_OF_THE_RUN: i16 = 0x16;
const RUN_SHIFT: i16 = 0x1b;

/// The original's `music_by_number`: the tune the game's files hold for a number on the
/// music menu. The numbers 13 to 22 are tunes that follow each other in the files; a number
/// the menu does not have gives the same tune as number 9.
pub fn music_by_number(number: i16) -> i16 {
    match number {
        0x01 => 0x20,
        0x02 => 0x21,
        0x03 => 0x22,
        0x04 => 0x23,
        0x05 => 0x3a,
        0x06 => 0x3b,
        0x07 => 0x38,
        0x08 => 0x24,
        0x0a => 0x26,
        0x0b => 0x27,
        0x0c => 0x39,
        FIRST_NUMBER_OF_THE_RUN..=LAST_NUMBER_OF_THE_RUN => number + RUN_SHIFT,
        0x17 => 0x33,
        0x18 => 0x32,
        0x19 => 0x35,
        0x1a => 0x36,
        _ => TUNE_FOR_ANY_OTHER_NUMBER,
    }
}

/// The original's `LoadTray`: notes that the game's own disc is in the drive.
pub fn load_tray(game: &mut Game) {
    game.is_game_disc_in_drive = true;
}

/// The original's `soundQueue`: whether the game's own disc was noted to be in the drive.
pub fn sound_queue(game: &Game) -> i16 {
    i16::from(game.is_game_disc_in_drive)
}

/// What the player answers for the tracks of a disc when it cannot say.
const NO_TRACK_COUNT: i16 = -1;
/// A disc with one track holds no music.
const DISC_WITHOUT_MUSIC: i16 = 1;
const GAME_DISC_TRACK_COUNT: i16 = 0x1b;
const FIRST_TRACK: i16 = 1;

/// The original's `PlayRandomTrack`: notes whether the disc in the drive is the game's
/// own, which has 27 tracks, and plays a track picked at random from any other disc that
/// has music. The player is given the low byte of the track's number.
pub fn play_random_track(game: &mut Game, cd: &mut impl CdPlayer) {
    let track_count = cd.cd_track_count();
    game.is_game_disc_in_drive = track_count == GAME_DISC_TRACK_COUNT;
    if matches!(
        track_count,
        NO_TRACK_COUNT | DISC_WITHOUT_MUSIC | GAME_DISC_TRACK_COUNT
    ) {
        return;
    }
    let track = rand_range(&mut game.random, FIRST_TRACK, track_count);
    cd.play_cd_track(track as u8);
    game.is_other_disc_in_drive = true;
}
