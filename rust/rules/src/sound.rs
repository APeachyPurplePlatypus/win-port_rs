//! What each of the game's sound numbers plays: a tune from the disc, music from a file,
//! or a sound.

use crate::game::Game;
use crate::host::{CdPlayer, SoundPlayer};
use crate::music::play_random_track;

enum Sound {
    Nothing,
    StopTheDisc,
    Tune { track: u8 },
    EventMusic { file_name: &'static str },
    Effect { file_name: &'static str },
}

/// The sound number that stops the disc.
pub const STOP_MUSIC: u16 = 0x01;
/// The sound number of the music of meeting the king.
pub const MEETING_THE_KING: u16 = 0x3e;

const FIREWORKS_SOUND: &str = "winflc.wav";

/// The original's `DoFireworks`: plays the sound of the fireworks.
pub fn do_fireworks(sounds: &mut impl SoundPlayer) {
    sounds.play_sound(FIREWORKS_SOUND);
}
const SMOKY_TUNE: u16 = 0x21;

fn sound_numbered(number: u16) -> Sound {
    let tune = |track| Sound::Tune { track };
    let event_music = |file_name| Sound::EventMusic { file_name };
    let effect = |file_name| Sound::Effect { file_name };
    match number {
        0x00 | STOP_MUSIC => Sound::StopTheDisc,
        0x20 => tune(9),
        SMOKY_TUNE => tune(6),
        0x22 => tune(13),
        0x23 => tune(10),
        0x24 => tune(22),
        0x25 => tune(3),
        0x26 => tune(25),
        0x27 => tune(19),
        0x28 => tune(7),
        // BUG(1995) B64: three tunes start track 4.
        0x29 | 0x2d | 0x38 => tune(4),
        0x2a => tune(20),
        0x2b => tune(23),
        0x2c => tune(14),
        0x2e => tune(26),
        0x2f => tune(11),
        0x30 => tune(16),
        0x31 => tune(21),
        0x32 => tune(8),
        0x33 => tune(5),
        0x34 => tune(2),
        0x35 => tune(12),
        0x36 => tune(17),
        0x37 => tune(15),
        0x39 => tune(24),
        0x3b => tune(18),
        0x3d => tune(27),
        0x3c => event_music("goldcity.wav"),
        0x3e => event_music("meetking.wav"),
        0x3f => event_music("1812.wav"),
        0x8020 => event_music("england.wav"),
        0x8021 => event_music("france.wav"),
        0x8022 => event_music("spain.wav"),
        0x8023 => event_music("dutch.wav"),
        0x8024 => event_music("amen.wav"),
        0x40 => effect("lilgun.wav"),
        0x41 => effect("biggun.wav"),
        0x42 => effect("cannon0.wav"),
        0x43 => effect("cannon1.wav"),
        0x44 => effect("blth20.wav"),
        0x45 => effect("bltdirt.wav"),
        0x48 => effect("lilexplo.wav"),
        0x49 => effect("boom2.wav"),
        0x4a => effect("boom3.wav"),
        0x4b => effect("bigexplo.wav"),
        0x4c => effect("dragoons.wav"),
        0x4d => effect("board.wav"),
        0x4e => effect("whoop.wav"),
        0x4f => effect("gunwhoop.wav"),
        0x50 => effect("whphorse.wav"),
        0x51 => effect("horgnwhp.wav"),
        0x52 => effect("wgnstop.wav"),
        0x53 => effect("fire1.wav"),
        0x54 => effect("hammers.wav"),
        0x55 => effect("arrow.wav"),
        0x56 => effect("musparty.wav"),
        0x57 => effect("shipsink.wav"),
        0x58 => effect("cockgun.wav"),
        0x5c => effect("horses.wav"),
        _ => Sound::Nothing,
    }
}

fn start_track(game: &mut Game, cd: &mut impl CdPlayer, track: u8) {
    if cd.play_cd_track(track) != 0 {
        game.is_game_disc_in_drive = false;
    }
}

fn play_tune(game: &mut Game, cd: &mut impl CdPlayer, track: u8) {
    if !game.is_game_disc_in_drive {
        cd.close_cd();
    }
    if game.is_other_disc_in_drive {
        play_random_track(game, cd);
    } else {
        start_track(game, cd, track);
    }
}

fn play_smoky_tune(game: &mut Game, cd: &mut impl CdPlayer, track: u8) {
    // BUG(1995) B63: the random track is played only when there was nothing to stop, and
    // the tune's own track is started whichever disc is in the drive.
    if !game.is_game_disc_in_drive {
        cd.close_cd();
    } else if game.is_other_disc_in_drive {
        play_random_track(game, cd);
    }
    start_track(game, cd, track);
}

fn play_event_music(game: &mut Game, host: &mut (impl CdPlayer + SoundPlayer), file_name: &str) {
    if !game.is_game_disc_in_drive {
        host.close_cd();
    }
    host.play_sound(file_name);
    game.is_game_disc_in_drive = true;
}

/// The original's `sound_play`: plays the sound or the tune the game keeps under a number,
/// where the player has that kind of sound switched on. A tune is a track of the game's
/// disc, or a track picked at random while another disc is in the drive; the music of an
/// event stops the disc first. A number the game keeps nothing under plays nothing.
pub fn sound_play(game: &mut Game, host: &mut (impl CdPlayer + SoundPlayer), number: u16) {
    match sound_numbered(number) {
        Sound::Nothing => {}
        Sound::StopTheDisc => host.close_cd(),
        Sound::Tune { track } => {
            if game.background_music_on == 0 {
                return;
            }
            if number == SMOKY_TUNE {
                play_smoky_tune(game, host, track);
            } else {
                play_tune(game, host, track);
            }
        }
        Sound::EventMusic { file_name } => {
            if game.event_music_on != 0 {
                play_event_music(game, host, file_name);
            }
        }
        Sound::Effect { file_name } => {
            if game.sound_effects_on != 0 {
                host.play_sound(file_name);
            }
        }
    }
}
