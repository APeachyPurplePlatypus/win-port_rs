//! The routines that choose what music plays give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::host::{CdPlayer, SoundPlayer, TickClock};
use colonization_rules::music::{
    check_music, force_mood, force_music, load_tray, music_by_number, music_set_next_group,
    new_mood, play_random_track, set_mood, sound_init, sound_queue,
};
use colonization_rules::random::RandomGenerator;
use colonization_rules::sound::{do_fireworks, sound_play};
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

    fn call_load_tray_when_a_track_ends(&mut self) {
        panic!("PlayRandomTrack does not ask to be told when a track ends")
    }

    fn pause_cd(&mut self) {
        panic!("PlayRandomTrack does not pause the disc")
    }

    fn unpause_cd(&mut self) {
        panic!("PlayRandomTrack does not go on with the disc")
    }

    fn open_cd_tray(&mut self) {
        panic!("PlayRandomTrack does not open the tray")
    }

    fn close_cd_tray(&mut self) {
        panic!("PlayRandomTrack does not close the tray")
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
    WatchTrackEnd,
}

impl PlayerCall {
    fn bytes(&self) -> Vec<u8> {
        let (call, track, name) = match self {
            PlayerCall::CloseCd => (1u8, 0i16, ""),
            PlayerCall::CountTracks => (2, 0, ""),
            PlayerCall::PlayTrack(track) => (3, i16::from(*track), ""),
            PlayerCall::PlaySound(name) => (4, 0, name.as_str()),
            PlayerCall::WatchTrackEnd => (5, 1, ""),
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

    fn call_load_tray_when_a_track_ends(&mut self) {
        self.calls.push(PlayerCall::WatchTrackEnd);
    }

    fn pause_cd(&mut self) {
        panic!("no routine checked here pauses the disc")
    }

    fn unpause_cd(&mut self) {
        panic!("no routine checked here goes on with the disc")
    }

    fn open_cd_tray(&mut self) {
        panic!("no routine checked here opens the tray")
    }

    fn close_cd_tray(&mut self) {
        panic!("no routine checked here closes the tray")
    }
}

impl SoundPlayer for NotingPlayers {
    fn play_sound(&mut self, file_name: &str) {
        self.calls.push(PlayerCall::PlaySound(file_name.to_owned()));
    }
}

fn player_call_bytes(routine: &str, players: &NotingPlayers) -> Vec<u8> {
    assert!(
        players.calls.len() <= MOST_PLAYER_CALLS,
        "a case of {routine} makes more calls than are compared"
    );
    let mut bytes = (players.calls.len() as i16).to_le_bytes().to_vec();
    for call in &players.calls {
        bytes.extend(call.bytes());
    }
    bytes.resize(2 + MOST_PLAYER_CALLS * (1 + 2 + SOUND_NAME_BYTES), 0);
    bytes
}

/// Every count of tracks from below none to past the game's 27, and the ends of what 16
/// bits hold, with each note of the two discs down and up beforehand.
///
/// Left out: notes of the discs other than 0 and 1, all the game stores in them.
#[test]
fn sound_init_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for track_count in (-3..=30).chain([i16::MIN, i16::MAX, 0x11b, 0x101]) {
        for is_game_disc in [false, true] {
            for is_other_disc in [false, true] {
                for number in [
                    track_count,
                    i16::from(is_game_disc),
                    i16::from(is_other_disc),
                ] {
                    oracle_input.extend(number.to_le_bytes());
                }
                let mut game = Game::blank();
                game.is_game_disc_in_drive = is_game_disc;
                game.is_other_disc_in_drive = is_other_disc;
                let mut players = NotingPlayers {
                    track_count,
                    play_answer: 1,
                    calls: Vec::new(),
                };
                sound_init(&mut game, &mut players);
                ported_results.extend(i16::from(game.is_game_disc_in_drive).to_le_bytes());
                ported_results.extend(i16::from(game.is_other_disc_in_drive).to_le_bytes());
                ported_results.extend(player_call_bytes("sound_init", &players));
            }
        }
    }
    assert_matches_original("sound_init", &oracle_input, &ported_results);
}

/// The routine reads nothing, so one case is all there is.
#[test]
fn do_fireworks_matches_the_original() {
    let mut players = NotingPlayers {
        track_count: 0,
        play_answer: 0,
        calls: Vec::new(),
    };
    do_fireworks(&mut players);
    assert_matches_original(
        "DoFireworks",
        &[0],
        &player_call_bytes("DoFireworks", &players),
    );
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

struct ClockReporting {
    ticks: i32,
}

impl TickClock for ClockReporting {
    fn ticks(&mut self) -> i32 {
        self.ticks
    }
}

/// What the game holds of its music before a routine that checks the music runs, and the
/// number the routine is given, where it takes one.
#[derive(Clone, Copy)]
struct MusicCase {
    state: u32,
    ticks: i32,
    flags: i16,
    music: i16,
    change: i16,
    game_disc: i16,
    is_other_disc: bool,
    track_count: i16,
    pending: i16,
    playing: i16,
    mood: i16,
    next_mood: i16,
    debug: i16,
    event_music: i16,
    mood_before: i16,
    argument: i16,
}

impl MusicCase {
    fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(self.state.to_le_bytes());
        bytes.extend(self.ticks.to_le_bytes());
        for number in [
            self.flags,
            self.music,
            self.change,
            self.game_disc,
            i16::from(self.is_other_disc),
            self.track_count,
            self.pending,
            self.playing,
            self.mood,
            self.next_mood,
            self.debug,
            self.event_music,
            self.mood_before,
            self.argument,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes
    }

    fn game(&self) -> Game {
        const HEADER_GAME_FLAGS_OFFSET: usize = 2;

        let mut game = Game::blank();
        game.random = RandomGenerator { state: self.state };
        game.header.0[HEADER_GAME_FLAGS_OFFSET..HEADER_GAME_FLAGS_OFFSET + 2]
            .copy_from_slice(&self.flags.to_le_bytes());
        game.background_music_on = self.music;
        game.event_music_on = self.event_music;
        game.sound_effects_on = 1;
        game.music_change = self.change;
        game.is_game_disc_in_drive = self.game_disc != 0;
        game.is_other_disc_in_drive = self.is_other_disc;
        game.pending_tune = self.pending;
        game.current_tune = self.playing;
        game.mood = self.mood;
        game.next_mood = self.next_mood;
        game.previous_mood = self.mood_before;
        game.debug_mode = self.debug as i8;
        game
    }
}

/// Tunes switched on and off with a change of tune asked for and not, and the game's disc
/// noted and not; a disc the player cannot count, of one track, of five, of the game's 27
/// and of more; a tune asked for, the first, one further on, and none; every mood from
/// below none to past the last, with a mood to come; before independence and after it;
/// the game tried out and not; the tune playing being none, each of the tunes the last
/// three moods play, and one from the middle of the menu; the music of events on and
/// off; a mood before that is and is not the mood. The clock, which the generator is
/// restarted from before a tune is picked, counts differently in every case, so that each
/// run of tunes is picked from, the rarer ones too, and a pick of the tune that is
/// playing is picked again. The number a routine is given is none, nought, the mood
/// before, the tune playing, and two others.
///
/// Left out: notes of the discs other than 0 and 1, all the game stores in them.
fn music_cases() -> Vec<MusicCase> {
    const SWITCHES: [[i16; 3]; 6] = [
        [1, 0, 1],
        [0, 0, 1],
        [1, 0, 0],
        [0, 1, 0],
        [0x100, 0x100, 0],
        [0x100, 0, 1],
    ];
    const TRACK_COUNTS: [i16; 7] = [27, 27, -1, 1, 5, 28, 0];
    const TUNES_ASKED_FOR: [i16; 3] = [-1, 0, 0x2b];
    const TUNES_PLAYING: [i16; 5] = [0, 0x33, 0x35, 0x36, 0x22];
    const FLAGS: [i16; 3] = [0, 1, 0x7ffe];
    const CLOCK_STEP: u32 = 0x9e37_79b9;
    const REPEATS: usize = 2;

    let mut cases = Vec::new();
    let mut case_number: u32 = 0;
    for [music, change, game_disc] in SWITCHES {
        for track_count in TRACK_COUNTS {
            for pending in TUNES_ASKED_FOR {
                for playing in TUNES_PLAYING {
                    for mood in -1..=8i16 {
                        for flags in FLAGS {
                            for debug in [0i16, 1, 0x80] {
                                for _ in 0..REPEATS {
                                    case_number += 1;
                                    let mood_before = if case_number.is_multiple_of(3) {
                                        mood
                                    } else {
                                        (case_number % 9) as i16 - 1
                                    };
                                    let argument = match case_number % 6 {
                                        0 => -1,
                                        1 => 0,
                                        2 => mood_before,
                                        3 => playing,
                                        4 => 5,
                                        _ => 0x2b,
                                    };
                                    cases.push(MusicCase {
                                        state: case_number.wrapping_mul(CLOCK_STEP),
                                        ticks: (case_number.wrapping_mul(CLOCK_STEP) >> 7) as i32,
                                        flags,
                                        music,
                                        change,
                                        game_disc,
                                        is_other_disc: case_number % 2 == 1,
                                        track_count,
                                        pending,
                                        playing,
                                        mood,
                                        next_mood: (case_number % 9) as i16,
                                        debug,
                                        event_music: [1, 0, 0x100][(case_number / 2 % 3) as usize],
                                        mood_before,
                                        argument,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    cases
}

fn assert_music_routine_matches(
    routine: &str,
    ported_routine: impl Fn(&mut Game, &mut NotingPlayers, &mut ClockReporting, i16),
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in music_cases() {
        oracle_input.extend(case.bytes());

        let mut game = case.game();
        let mut players = NotingPlayers {
            track_count: case.track_count,
            play_answer: 1,
            calls: Vec::new(),
        };
        let mut clock = ClockReporting { ticks: case.ticks };
        ported_routine(&mut game, &mut players, &mut clock, case.argument);
        assert!(
            players.calls.len() <= MOST_PLAYER_CALLS,
            "a case of {routine} makes more calls than are compared"
        );
        for number in [
            game.music_change,
            i16::from(game.is_game_disc_in_drive),
            i16::from(game.is_other_disc_in_drive),
            game.pending_tune,
            game.current_tune,
            game.mood,
            game.next_mood,
            game.previous_mood,
            players.calls.len() as i16,
        ] {
            ported_results.extend(number.to_le_bytes());
        }
        let mut call_bytes: Vec<u8> = players.calls.iter().flat_map(PlayerCall::bytes).collect();
        call_bytes.resize(MOST_PLAYER_CALLS * (1 + 2 + SOUND_NAME_BYTES), 0);
        ported_results.extend(call_bytes);
        ported_results.extend(game.random.state.to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// The cases are described at [`music_cases`].
#[test]
fn check_music_matches_the_original() {
    assert_music_routine_matches("check_music", |game, players, clock, _| {
        check_music(game, players, clock)
    });
}

#[test]
fn force_mood_matches_the_original() {
    assert_music_routine_matches("force_mood", |game, players, clock, mood| {
        force_mood(game, players, clock, mood)
    });
}

#[test]
fn new_mood_matches_the_original() {
    assert_music_routine_matches("new_mood", |game, players, clock, mood| {
        new_mood(game, players, clock, mood)
    });
}

#[test]
fn force_music_matches_the_original() {
    assert_music_routine_matches("force_music", |game, players, clock, tune| {
        force_music(game, players, clock, tune)
    });
}
