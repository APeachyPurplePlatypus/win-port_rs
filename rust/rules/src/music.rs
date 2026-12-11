//! Which group of tunes the game's music plays from.

use crate::game::Game;
use crate::host::{CdPlayer, SoundPlayer, TickClock};
use crate::random::{rand_range, random_activate};
use crate::sound::{sound_play, STOP_MUSIC};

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

/// A run of the numbers on the music menu.
#[derive(Clone, Copy)]
struct MenuNumbers {
    first: i16,
    count: i16,
}

const TUNES_OF_THE_COLONIES: MenuNumbers = MenuNumbers {
    first: 1,
    count: 0xc,
};
const TUNES_OF_INDEPENDENCE_AND_AFTER: MenuNumbers = MenuNumbers {
    first: 0xd,
    count: 0xb,
};
const TUNES_OF_INDEPENDENCE: MenuNumbers = MenuNumbers {
    first: 0xd,
    count: 6,
};
const EVERY_TUNE_BUT_THE_LAST_TWO: MenuNumbers = MenuNumbers {
    first: 1,
    count: 0x18,
};
/// One time in nine before independence, and one in five after it, the tune comes from
/// the other time's tunes.
const CHANCES_BEFORE_INDEPENDENCE: i16 = 8;
const CHANCES_AFTER_INDEPENDENCE: i16 = 4;

const TUNE_OF_MOOD_FIVE: i16 = 0x33;
const TUNE_OF_MOOD_SIX: i16 = 0x35;
const TUNE_OF_MOOD_SEVEN: i16 = 0x36;

/// The menu numbers of a mood's tunes; none for no mood, and for one of the last three
/// moods while its one tune is playing.
fn menu_numbers_of_mood(mood: i16, current_tune: i16) -> Option<MenuNumbers> {
    let one_tune = |first, tune| (current_tune != tune).then_some(MenuNumbers { first, count: 1 });
    match mood {
        1 => Some(MenuNumbers { first: 1, count: 7 }),
        2 => Some(MenuNumbers { first: 8, count: 5 }),
        3 => Some(MenuNumbers {
            first: 0xd,
            count: 6,
        }),
        4 => Some(MenuNumbers {
            first: 0x13,
            count: 4,
        }),
        5 => one_tune(0x17, TUNE_OF_MOOD_FIVE),
        6 => one_tune(0x19, TUNE_OF_MOOD_SIX),
        7 => one_tune(0x1a, TUNE_OF_MOOD_SEVEN),
        _ => None,
    }
}

/// The menu numbers the next tune is picked from. A number is drawn for the time of the
/// game even where the mood or the trying-out of the game then decides.
fn pick_menu_numbers(game: &mut Game) -> MenuNumbers {
    let of_the_time = if game.header.is_independence_declared() {
        if rand_range(&mut game.random, 0, CHANCES_AFTER_INDEPENDENCE) == 0 {
            TUNES_OF_THE_COLONIES
        } else {
            TUNES_OF_INDEPENDENCE
        }
    } else if rand_range(&mut game.random, 0, CHANCES_BEFORE_INDEPENDENCE) == 0 {
        TUNES_OF_INDEPENDENCE_AND_AFTER
    } else {
        TUNES_OF_THE_COLONIES
    };
    let without_a_mood = if game.debug_mode != 0 {
        EVERY_TUNE_BUT_THE_LAST_TWO
    } else {
        of_the_time
    };
    menu_numbers_of_mood(game.mood, game.current_tune).unwrap_or(without_a_mood)
}

/// The mood a number on the music menu belongs to.
fn mood_of_menu_number(number: i16) -> i16 {
    match number {
        ..=0x06 => 1,
        0x07..=0x0c => 2,
        0x0d..=0x12 => 3,
        0x13..=0x16 => 4,
        0x17..=0x18 => 5,
        0x19 => 6,
        _ => 7,
    }
}

/// Picks a tune that is not the one playing, from the tunes of the mood or, with no mood,
/// of the time of the game; the mood to come becomes the mood. The generator is restarted
/// from the clock before the pick and after it.
fn pick_next_tune(game: &mut Game, clock: &mut dyn TickClock) -> i16 {
    random_activate(&mut game.random, clock);
    let numbers = pick_menu_numbers(game);
    let (number, tune) = loop {
        let number = rand_range(&mut game.random, 0, numbers.count - 1) + numbers.first;
        let tune = music_by_number(number);
        if tune != game.current_tune {
            break (number, tune);
        }
    };
    random_activate(&mut game.random, clock);
    if game.mood == 0 {
        game.mood = mood_of_menu_number(number);
    }
    game.previous_mood = game.mood;
    game.mood = game.next_mood;
    game.next_mood = 0;
    tune
}

/// The original's `check_music`: starts the next tune, where tunes are switched on and
/// the game's disc is noted to be in the drive, or where a change of tune was asked for.
/// A disc the player cannot count, or of one track, is noted as not the game's; from any
/// other disc that is not the game's a track picked at random is played. From the game's
/// disc the tune the player asked for is played, or else one picked for the mood.
pub fn check_music(
    game: &mut Game,
    host: &mut (impl CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
) {
    let is_change_asked_for = game.music_change != 0;
    if game.background_music_on == 0 && !is_change_asked_for {
        return;
    }
    if !game.is_game_disc_in_drive && !is_change_asked_for {
        return;
    }
    game.music_change = 0;
    let track_count = host.cd_track_count();
    if track_count == NO_TRACK_COUNT || track_count == DISC_WITHOUT_MUSIC {
        game.is_game_disc_in_drive = false;
        return;
    }
    if track_count != GAME_DISC_TRACK_COUNT {
        let track = rand_range(&mut game.random, FIRST_TRACK, track_count);
        host.play_cd_track(track as u8);
        game.is_game_disc_in_drive = false;
        game.is_other_disc_in_drive = true;
        return;
    }
    let tune = if game.pending_tune >= 0 {
        let asked_for = game.pending_tune;
        game.pending_tune = -1;
        asked_for
    } else {
        pick_next_tune(game, clock)
    };
    game.current_tune = tune;
    sound_play(game, host, tune as u16);
}

/// Whether the music of events is switched on while tunes are switched off.
pub fn plays_only_event_music(game: &Game) -> bool {
    game.event_music_on != 0 && game.background_music_on == 0
}

/// With tunes switched off and the music of events on, the next check of the music is to
/// start a tune all the same.
fn ask_for_change_where_only_event_music_is_on(game: &mut Game) {
    if plays_only_event_music(game) {
        game.music_change = 1;
    }
}

/// The original's `force_mood`: changes the group of tunes and checks the music at once.
/// Where the tune that is playing was picked from another group the disc is stopped
/// first, so that the check starts a tune of the new group.
pub fn force_mood(
    game: &mut Game,
    host: &mut (impl CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
    mood: i16,
) {
    set_mood(game, mood);
    if game.previous_mood != mood {
        ask_for_change_where_only_event_music_is_on(game);
        sound_play(game, host, STOP_MUSIC);
        game.is_game_disc_in_drive = true;
    }
    check_music(game, host, clock);
}

/// The original's `force_music`: asks for a tune and checks the music at once. Where the
/// tune is not the one playing the disc is stopped first, unless the tune asked for is
/// none, a number below nought.
pub fn force_music(
    game: &mut Game,
    host: &mut (impl CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
    tune: i16,
) {
    if tune != game.current_tune {
        game.pending_tune = tune;
        ask_for_change_where_only_event_music_is_on(game);
        if tune >= 0 {
            sound_play(game, host, STOP_MUSIC);
        }
        game.is_game_disc_in_drive = true;
    }
    check_music(game, host, clock);
}

/// The original's `new_mood`: changes the group of tunes, and where only the music for
/// events is on checks the music at once, as [`force_mood`] does.
pub fn new_mood(
    game: &mut Game,
    host: &mut (impl CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
    mood: i16,
) {
    if plays_only_event_music(game) {
        force_mood(game, host, clock, mood);
    } else {
        set_mood(game, mood);
    }
}

/// The original's `sound_init`: has the player tell the game when a track ends, and
/// notes from the count of tracks what is in the drive: a disc of the game's 27 tracks
/// leaves the notes as they are, no disc or a disc of one track is not the game's, and
/// any other count is another disc.
pub fn sound_init(game: &mut Game, cd: &mut impl CdPlayer) {
    cd.call_load_tray_when_a_track_ends();
    let track_count = cd.cd_track_count();
    if track_count == GAME_DISC_TRACK_COUNT {
        return;
    }
    game.is_game_disc_in_drive = false;
    if track_count != NO_TRACK_COUNT && track_count != DISC_WITHOUT_MUSIC {
        game.is_other_disc_in_drive = true;
    }
}
