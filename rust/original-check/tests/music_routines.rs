//! The routines that choose what music plays give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::host::{CdPlayer, SoundPlayer};
use colonization_rules::music::{
    load_tray, music_by_number, music_set_next_group, play_random_track, set_mood, sound_queue,
};
use colonization_rules::random::RandomGenerator;
use colonization_rules::sound::sound_play;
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

/// A player that counts a given number of tracks and notes what it is asked to play.
struct NotingPlayer {
    track_count: i16,
    tracks_played: Vec<i16>,
}

impl CdPlayer for NotingPlayer {
    fn cd_time(&mut self) -> Option<(i16, i16)> {
        panic!("PlayRandomTrack does not ask how far the track is")
    }

    fn cd_track_count(&mut self) -> i16 {
        self.track_count
    }

    fn play_cd_track(&mut self, track: u8) -> i32 {
        self.tracks_played.push(i16::from(track));
        1
    }

    fn close_cd(&mut self) {
        panic!("PlayRandomTrack does not stop the disc")
    }
}

/// Every count of tracks from below none to past the game's own 27, some longer discs and
/// the longest a 16-bit number counts, whose tracks pass what the player's one byte holds; each with four states of the generator and with
/// each of the two notes down and up beforehand.
#[test]
fn play_random_track_matches_the_original() {
    const GENERATOR_STATES: [u32; 4] = [0, 1, 0x1234_5678, 0xffff_ffff];
    const LONGER_DISCS: [i16; 4] = [99, 255, 1000, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for track_count in (-3..=60).chain(LONGER_DISCS) {
        for state in GENERATOR_STATES {
            for notes in 0..4 {
                let was_game_disc = notes & 1 != 0;
                let was_other_disc = notes & 2 != 0;
                oracle_input.extend(state.to_le_bytes());
                for number in [
                    track_count,
                    i16::from(was_game_disc),
                    i16::from(was_other_disc),
                ] {
                    oracle_input.extend(number.to_le_bytes());
                }

                let mut game = Game::blank();
                game.random = RandomGenerator { state };
                game.is_game_disc_in_drive = was_game_disc;
                game.is_other_disc_in_drive = was_other_disc;
                let mut player = NotingPlayer {
                    track_count,
                    tracks_played: Vec::new(),
                };
                play_random_track(&mut game, &mut player);
                for number in [
                    i16::from(game.is_game_disc_in_drive),
                    i16::from(game.is_other_disc_in_drive),
                    player.tracks_played.len() as i16,
                    player.tracks_played.last().copied().unwrap_or(0),
                ] {
                    ported_results.extend(number.to_le_bytes());
                }
                ported_results.extend(game.random.state.to_le_bytes());
            }
        }
    }
    assert_matches_original("PlayRandomTrack", &oracle_input, &ported_results);
}

const MOST_PLAYER_CALLS: usize = 6;
const SOUND_NAME_BYTES: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
enum PlayerCall {
    CloseCd,
    CountTracks,
    PlayTrack(u8),
    PlaySound(String),
}

impl PlayerCall {
    fn bytes(&self) -> Vec<u8> {
        let (call, track, name) = match self {
            PlayerCall::CloseCd => (1u8, 0i16, ""),
            PlayerCall::CountTracks => (2, 0, ""),
            PlayerCall::PlayTrack(track) => (3, i16::from(*track), ""),
            PlayerCall::PlaySound(name) => (4, 0, name.as_str()),
        };
        assert!(
            name.len() < SOUND_NAME_BYTES,
            "the name {name} is longer than is compared"
        );
        let mut bytes = vec![call];
        bytes.extend(track.to_le_bytes());
        bytes.extend(name.bytes());
        bytes.resize(1 + 2 + SOUND_NAME_BYTES, 0);
        bytes
    }
}

/// The players of the disc and of sounds, which note what they are asked.
struct NotingPlayers {
    track_count: i16,
    play_answer: i32,
    calls: Vec<PlayerCall>,
}

impl CdPlayer for NotingPlayers {
    fn cd_time(&mut self) -> Option<(i16, i16)> {
        panic!("sound_play does not ask how far the track is")
    }

    fn cd_track_count(&mut self) -> i16 {
        self.calls.push(PlayerCall::CountTracks);
        self.track_count
    }

    fn play_cd_track(&mut self, track: u8) -> i32 {
        self.calls.push(PlayerCall::PlayTrack(track));
        self.play_answer
    }

    fn close_cd(&mut self) {
        self.calls.push(PlayerCall::CloseCd);
    }
}

impl SoundPlayer for NotingPlayers {
    fn play_sound(&mut self, file_name: &str) {
        self.calls.push(PlayerCall::PlaySound(file_name.to_owned()));
    }
}

#[derive(Clone, Copy)]
struct SoundCase {
    state: u32,
    play_answer: i32,
    number: u16,
    music: i16,
    event_music: i16,
    effects: i16,
    is_game_disc: bool,
    is_other_disc: bool,
    track_count: i16,
}

/// Every 16-bit sound number with everything switched on and with everything switched
/// off; and each number near those the game keeps a sound under with each switch on and
/// off, each note of the discs down and up, a disc of the game's 27 tracks, of other
/// counts and of none the player can count, and a player that starts the track, does not,
/// and answers a number whose low 16 bits are nought. A switch that is on holds 1, or a
/// number whose low byte is nought.
#[test]
fn sound_play_matches_the_original() {
    const PLAY_ANSWERS: [i32; 3] = [1, 0, 0x1_0000];
    const TRACK_COUNTS: [i16; 4] = [27, 5, 1, -1];
    const ON: [i16; 2] = [1, 0x100];

    let mut cases = Vec::new();
    for number in 0..=u16::MAX {
        for (switch, is_noted) in [(0i16, false), (1, true)] {
            cases.push(SoundCase {
                state: 0x1234_5678 ^ u32::from(number),
                play_answer: 1,
                number,
                music: switch,
                event_music: switch,
                effects: switch,
                is_game_disc: is_noted,
                is_other_disc: false,
                track_count: 27,
            });
        }
    }
    for number in (0..0x60).chain(0x8018..0x8028) {
        for switches in 0..8 {
            for notes in 0..4 {
                for play_answer in PLAY_ANSWERS {
                    for track_count in TRACK_COUNTS {
                        let on = ON[usize::from(number & 1)];
                        cases.push(SoundCase {
                            state: 0x0bad_cafe ^ u32::from(number) << 8,
                            play_answer,
                            number,
                            music: if switches & 1 != 0 { on } else { 0 },
                            event_music: if switches & 2 != 0 { on } else { 0 },
                            effects: if switches & 4 != 0 { on } else { 0 },
                            is_game_disc: notes & 1 != 0,
                            is_other_disc: notes & 2 != 0,
                            track_count,
                        });
                    }
                }
            }
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        oracle_input.extend(case.state.to_le_bytes());
        oracle_input.extend(case.play_answer.to_le_bytes());
        oracle_input.extend(case.number.to_le_bytes());
        for number in [
            case.music,
            case.event_music,
            case.effects,
            i16::from(case.is_game_disc),
            i16::from(case.is_other_disc),
            case.track_count,
        ] {
            oracle_input.extend(number.to_le_bytes());
        }

        let mut game = Game::blank();
        game.random = RandomGenerator { state: case.state };
        game.background_music_on = case.music;
        game.event_music_on = case.event_music;
        game.sound_effects_on = case.effects;
        game.is_game_disc_in_drive = case.is_game_disc;
        game.is_other_disc_in_drive = case.is_other_disc;
        let mut players = NotingPlayers {
            track_count: case.track_count,
            play_answer: case.play_answer,
            calls: Vec::new(),
        };
        sound_play(&mut game, &mut players, case.number);
        assert!(
            players.calls.len() <= MOST_PLAYER_CALLS,
            "sound {:#x} makes more calls than are compared",
            case.number
        );
        for number in [
            i16::from(game.is_game_disc_in_drive),
            i16::from(game.is_other_disc_in_drive),
            players.calls.len() as i16,
        ] {
            ported_results.extend(number.to_le_bytes());
        }
        let mut call_bytes: Vec<u8> = players.calls.iter().flat_map(PlayerCall::bytes).collect();
        call_bytes.resize(MOST_PLAYER_CALLS * (1 + 2 + SOUND_NAME_BYTES), 0);
        ported_results.extend(call_bytes);
        ported_results.extend(game.random.state.to_le_bytes());
    }
    assert_matches_original("sound_play", &oracle_input, &ported_results);
}
