//! The preferences find and add a window's placement as in the original.

use colonization_rules::screen_area::Rect;
use colonization_rules::window_placement::{
    game_prefs_get_window, game_prefs_register_window, game_prefs_window_area,
    game_prefs_window_state, GamePrefs, Placement, MOST_PLACEMENTS,
};
use original_check::{assert_matches_original, pattern_byte};

/// Matches `oracle/groups/game_prefs.c`.
const PLACEMENT_PATTERN_SALT: usize = 83;
const NO_PLACEMENT: i16 = -1;
const BYTES_OF_A_PLACEMENT: usize = 12;

const NOWHERE: Rect = Rect {
    left: 0,
    top: 0,
    right: 0,
    bottom: 0,
};

/// Placements whose windows are numbered by `window_of`.
fn prefs_with_windows(count: i16, window_of: impl Fn(usize) -> i16) -> GamePrefs {
    GamePrefs {
        count,
        use_default_layout: 0,
        placements: std::array::from_fn(|entry| Placement {
            window: window_of(entry),
            area: NOWHERE,
            state: 0,
        }),
        ..GamePrefs::EMPTY
    }
}

/// Windows numbered apart, and windows that repeat so that the first of several is told
/// from the others; no placement in use, some, all, and a count below nought; a window
/// among those in use, one only among those not in use, one that is nowhere, and one that
/// has only the low byte of a window in use.
///
/// Left out: a count above the placements there is room for, with a window not among
/// them, where the original reads past them; the test after this one shows the port
/// refuses.
#[test]
fn game_prefs_get_window_matches_the_original() {
    const COUNTS: [i16; 6] = [-1, 0, 1, 5, 31, 32];
    const WINDOWS: [i16; 9] = [100, 101, 104, 105, 130, 131, 99, -7, 0x100 + 101];
    let numbered_apart = |entry: usize| 100 + entry as i16;
    let repeating_every_three = |entry: usize| 100 + (entry % 3) as i16;
    let numberings: [&dyn Fn(usize) -> i16; 2] = [&numbered_apart, &repeating_every_three];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window_of in numberings {
        for count in COUNTS {
            for window in WINDOWS {
                let prefs = prefs_with_windows(count, window_of);
                oracle_input.extend(count.to_le_bytes());
                oracle_input.extend(window.to_le_bytes());
                for placement in prefs.placements {
                    oracle_input.extend(placement.window.to_le_bytes());
                }
                let found = game_prefs_get_window(&prefs, window)
                    .map_or(NO_PLACEMENT, |entry| entry as i16);
                ported_results.extend(found.to_le_bytes());
            }
        }
    }
    assert_matches_original("GamePrefs_GetWindow", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "GamePrefs_GetWindow reads placement 32 of 32")]
fn a_search_past_the_placements_is_refused() {
    let prefs = prefs_with_windows(33, |entry| entry as i16);
    game_prefs_get_window(&prefs, 500);
}

fn patterned_number(placement_bytes: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes([placement_bytes[offset], placement_bytes[offset + 1]])
}

/// The placements as the oracle fills them.
fn patterned_prefs(count: i16) -> GamePrefs {
    GamePrefs {
        count,
        use_default_layout: 0,
        placements: std::array::from_fn(|entry| {
            let bytes: [u8; BYTES_OF_A_PLACEMENT] = std::array::from_fn(|offset| {
                pattern_byte(
                    entry * BYTES_OF_A_PLACEMENT + offset,
                    PLACEMENT_PATTERN_SALT,
                )
            });
            Placement {
                window: patterned_number(&bytes, 0),
                area: Rect {
                    left: patterned_number(&bytes, 2),
                    top: patterned_number(&bytes, 4),
                    right: patterned_number(&bytes, 6),
                    bottom: patterned_number(&bytes, 8),
                },
                state: patterned_number(&bytes, 10),
            }
        }),
        ..GamePrefs::EMPTY
    }
}

fn extend_with_prefs(bytes: &mut Vec<u8>, prefs: &GamePrefs) {
    bytes.extend(prefs.count.to_le_bytes());
    for placement in prefs.placements {
        let area = placement.area;
        for number in [
            placement.window,
            area.left,
            area.top,
            area.right,
            area.bottom,
            placement.state,
        ] {
            bytes.extend(number.to_le_bytes());
        }
    }
}

/// No placement in use, some, all but one, all, and more than there is room for; with a
/// window, an area and a state that each fill both bytes of every number.
///
/// Left out: a count below nought, where the original writes before its placements; the
/// test after this one shows the port refuses.
#[test]
fn game_prefs_register_window_matches_the_original() {
    const COUNTS: [i16; 7] = [0, 1, 17, 31, 32, 33, i16::MAX];
    const WINDOWS: [i16; 3] = [0, 0x1234, -2];
    const AREAS: [Rect; 2] = [
        Rect {
            left: 0x0102,
            top: 0x0304,
            right: 0x0506,
            bottom: 0x0708,
        },
        Rect {
            left: -1,
            top: -300,
            right: 0,
            bottom: 0x7fff,
        },
    ];
    const STATES: [i16; 3] = [0, 0x0a0b, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for count in COUNTS {
        for window in WINDOWS {
            for area in AREAS {
                for state in STATES {
                    let numbers = [
                        count,
                        window,
                        area.left,
                        area.top,
                        area.right,
                        area.bottom,
                        state,
                    ];
                    for number in numbers {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    let mut prefs = patterned_prefs(count);
                    game_prefs_register_window(&mut prefs, window, &area, state);
                    extend_with_prefs(&mut ported_results, &prefs);
                }
            }
        }
    }
    assert_matches_original("GamePrefs_RegisterWindow", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "GamePrefs_RegisterWindow would write placement -1 of 32")]
fn a_placement_before_the_first_is_refused() {
    let mut prefs = patterned_prefs(-1);
    game_prefs_register_window(&mut prefs, 1, &NOWHERE, 0);
}

const NOT_WRITTEN: i16 = 0x5a5a;
const AREA_NOT_WRITTEN: Rect = Rect {
    left: NOT_WRITTEN,
    top: NOT_WRITTEN,
    right: NOT_WRITTEN,
    bottom: NOT_WRITTEN,
};

/// The window of every placement, and windows no placement has.
fn windows_asked_for(prefs: &GamePrefs) -> Vec<i16> {
    const WINDOWS_WITHOUT_A_PLACEMENT: [i16; 3] = [1, -1, 0x7abc];
    let mut windows: Vec<i16> = prefs.placements.iter().map(|held| held.window).collect();
    for window in WINDOWS_WITHOUT_A_PLACEMENT {
        assert!(prefs.placements.iter().all(|held| held.window != window));
        windows.push(window);
    }
    windows
}

#[test]
fn game_prefs_window_area_matches_the_original() {
    let prefs = patterned_prefs(MOST_PLACEMENTS as i16);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in windows_asked_for(&prefs) {
        oracle_input.extend(window.to_le_bytes());
        let mut area = AREA_NOT_WRITTEN;
        game_prefs_window_area(&prefs, window, &mut area);
        for number in [area.left, area.top, area.right, area.bottom] {
            ported_results.extend(number.to_le_bytes());
        }
    }
    assert_matches_original("GamePrefs_WindowArea", &oracle_input, &ported_results);
}

#[test]
fn game_prefs_window_state_matches_the_original() {
    let prefs = patterned_prefs(MOST_PLACEMENTS as i16);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in windows_asked_for(&prefs) {
        oracle_input.extend(window.to_le_bytes());
        ported_results.extend(game_prefs_window_state(&prefs, window).to_le_bytes());
    }
    assert_matches_original("GamePrefs_WindowState", &oracle_input, &ported_results);
}
