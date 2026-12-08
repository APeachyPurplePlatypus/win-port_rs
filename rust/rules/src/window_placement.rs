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
    /// Not nought while the windows are laid out as the game lays them out.
    pub use_default_layout: i16,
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

/// The original's `GamePrefs_WindowArea`: gives the area a window was left with. The area
/// stays as it was when the preferences hold no placement for the window.
pub fn game_prefs_window_area(prefs: &GamePrefs, window: i16, area: &mut Rect) {
    if let Some(entry) = game_prefs_get_window(prefs, window) {
        *area = prefs.placements[entry].area;
    }
}

pub const NO_WINDOW_STATE: i16 = -1;

/// The original's `GamePrefs_WindowState`: the state a window was left in, or
/// `NO_WINDOW_STATE` when the preferences hold no placement for it.
pub fn game_prefs_window_state(prefs: &GamePrefs, window: i16) -> i16 {
    game_prefs_get_window(prefs, window)
        .map_or(NO_WINDOW_STATE, |entry| prefs.placements[entry].state)
}

/// The original's `get_w_a`: whether the windows are laid out as the game lays them out,
/// and not as the player left them.
pub fn get_w_a(prefs: &GamePrefs) -> i16 {
    prefs.use_default_layout
}
