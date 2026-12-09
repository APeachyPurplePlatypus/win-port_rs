//! Where the player left each of the game's windows, as the preferences keep it.

use crate::host::WindowSystem;
use crate::screen_area::{rect_height_1040_aa80, rect_width_1040_a903, Rect};

pub const MOST_PLACEMENTS: usize = 0x20;
pub const SLOT_COUNT: usize = 8;
/// How many bytes the preferences take in the original, and in their file.
pub const PREFS_BYTES: usize = 0x19c;
const PLACEMENTS_AT: usize = 12;
const PLACEMENT_BYTES: usize = 12;
const SLOTS_AT: usize = PLACEMENTS_AT + MOST_PLACEMENTS * PLACEMENT_BYTES;

/// Where one window was left and in what state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub window: i16,
    pub area: Rect,
    pub state: i16,
}

impl Placement {
    pub const NONE: Placement = Placement {
        window: 0,
        area: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        state: 0,
    };
}

/// The placements the preferences hold, the first `count` of them in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GamePrefs {
    /// The number the preferences start with.
    pub leading_number: i32,
    /// The size of the desktop the placements were made on.
    pub desktop_width: i16,
    pub desktop_height: i16,
    pub count: i16,
    /// Not nought while the windows are laid out as the game lays them out.
    pub use_default_layout: i16,
    pub placements: [Placement; MOST_PLACEMENTS],
    pub slots: [i16; SLOT_COUNT],
}

impl GamePrefs {
    pub const EMPTY: GamePrefs = GamePrefs {
        leading_number: 0,
        desktop_width: 0,
        desktop_height: 0,
        count: 0,
        use_default_layout: 0,
        placements: [Placement::NONE; MOST_PLACEMENTS],
        slots: [0; SLOT_COUNT],
    };

    /// The bytes the original keeps the preferences in.
    pub fn to_bytes(&self) -> [u8; PREFS_BYTES] {
        let mut bytes = [0; PREFS_BYTES];
        let mut put_number_at = |at: usize, number: i16| {
            bytes[at..at + 2].copy_from_slice(&number.to_le_bytes());
        };
        put_number_at(4, self.desktop_width);
        put_number_at(6, self.desktop_height);
        put_number_at(8, self.count);
        put_number_at(10, self.use_default_layout);
        for (entry, placement) in self.placements.iter().enumerate() {
            let at = PLACEMENTS_AT + entry * PLACEMENT_BYTES;
            put_number_at(at, placement.window);
            put_number_at(at + 2, placement.area.left);
            put_number_at(at + 4, placement.area.top);
            put_number_at(at + 6, placement.area.right);
            put_number_at(at + 8, placement.area.bottom);
            put_number_at(at + 10, placement.state);
        }
        for (slot, number) in self.slots.iter().enumerate() {
            put_number_at(SLOTS_AT + slot * 2, *number);
        }
        bytes[..4].copy_from_slice(&self.leading_number.to_le_bytes());
        bytes
    }

    /// The preferences as the original lays them out in its bytes.
    pub fn from_bytes(bytes: &[u8; PREFS_BYTES]) -> GamePrefs {
        let number_at = |at: usize| i16::from_le_bytes([bytes[at], bytes[at + 1]]);
        GamePrefs {
            leading_number: i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            desktop_width: number_at(4),
            desktop_height: number_at(6),
            count: number_at(8),
            use_default_layout: number_at(10),
            placements: std::array::from_fn(|entry| {
                let at = PLACEMENTS_AT + entry * PLACEMENT_BYTES;
                Placement {
                    window: number_at(at),
                    area: Rect {
                        left: number_at(at + 2),
                        top: number_at(at + 4),
                        right: number_at(at + 6),
                        bottom: number_at(at + 8),
                    },
                    state: number_at(at + 10),
                }
            }),
            slots: std::array::from_fn(|slot| number_at(SLOTS_AT + slot * 2)),
        }
    }
}

const DEFAULT_LEADING_NUMBER: i32 = 7;

/// The original's `GamePrefs_Default`: preferences for the desktop as it is now, with no
/// window placed and the windows laid out as the game lays them out. The placements keep
/// what they held.
pub fn game_prefs_default(system: &mut impl WindowSystem, prefs: &mut GamePrefs) {
    let desktop = system.desktop_size();
    prefs.desktop_width = rect_width_1040_a903(&desktop);
    prefs.desktop_height = rect_height_1040_aa80(&desktop);
    prefs.leading_number = DEFAULT_LEADING_NUMBER;
    prefs.count = 0;
    prefs.use_default_layout = 1;
    prefs.slots = [0; SLOT_COUNT];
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
