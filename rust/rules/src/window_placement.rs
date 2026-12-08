//! Where the player left each of the game's windows, as the preferences keep it.

use crate::screen_area::Rect;

pub const MOST_PLACEMENTS: usize = 0x20;

/// Where one window was left and in what state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub window: i16,
    pub area: Rect,
    pub state: i16,
}

/// The placements the preferences hold, the first `count` of them in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GamePrefs {
    pub count: i16,
    pub placements: [Placement; MOST_PLACEMENTS],
}

/// The original's `GamePrefs_GetWindow`: which placement is the given window's, the first
/// if several are, or none.
///
/// Panics when the search goes past the last placement the preferences have room for,
/// which a count above that room lets it do.
pub fn game_prefs_get_window(prefs: &GamePrefs, window: i16) -> Option<usize> {
    let in_use = usize::try_from(prefs.count).unwrap_or(0);
    let found = prefs
        .placements
        .iter()
        .take(in_use)
        .position(|placement| placement.window == window);
    assert!(
        found.is_some() || in_use <= MOST_PLACEMENTS,
        "GamePrefs_GetWindow reads placement {MOST_PLACEMENTS} of {MOST_PLACEMENTS}"
    );
    found
}

/// The original's `GamePrefs_RegisterWindow`: adds a window's placement after those in
/// use. Nothing is added once every placement is in use.
///
/// Panics for a count below nought, where the original writes before its placements.
pub fn game_prefs_register_window(prefs: &mut GamePrefs, window: i16, area: &Rect, state: i16) {
    if prefs.count >= MOST_PLACEMENTS as i16 {
        return;
    }
    let entry = usize::try_from(prefs.count).unwrap_or_else(|_| {
        panic!(
            "GamePrefs_RegisterWindow would write placement {} of {MOST_PLACEMENTS}",
            prefs.count
        )
    });
    prefs.placements[entry] = Placement {
        window,
        area: *area,
        state,
    };
    prefs.count += 1;
}
