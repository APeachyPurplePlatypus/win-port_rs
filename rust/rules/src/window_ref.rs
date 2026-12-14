//! Which window the game is attending to.
//!
//! The original keeps far pointers to its window objects. The port keeps the 32 bits of such
//! a pointer as a number that stands for the window, and nought for no window.

use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::game::Game;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowRef(pub u32);

impl WindowRef {
    pub const NONE: WindowRef = WindowRef(0);
    /// Where the port keeps a window object that the original keeps on the stack of the
    /// routine that shows it: a segment far above those of the original's own data.
    pub const ON_THE_STACK: WindowRef = WindowRef(0x8200_0000);
}

/// The part of every window object that says which window of the system it draws in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    /// The style the system's window was made with.
    pub style: i16,
    pub window: WindowRef,
    /// The colours the window object draws with.
    pub color_table: FarPointer,
    /// Not nought while the window takes no input.
    pub disabled: i8,
    /// A word the game clears when it makes the object and never reads.
    pub unread_word: i16,
}

/// The colours a window object draws with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorTable {
    /// The handle of the system's palette of these colours.
    pub palette: u16,
    /// A random number the table is made with, never nought.
    pub seed: i16,
}

/// The part of a window object that takes events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventWindow {
    /// Not nought while the window's modal loop runs.
    pub running: i16,
    pub min_track_width: i16,
    pub min_track_height: i16,
    pub max_track_width: i16,
    pub max_track_height: i16,
    /// How far a click beside the thumb of the window's horizontal scroll bar scrolls.
    pub horizontal_page: i16,
    /// How far a click beside the thumb of the window's vertical scroll bar scrolls.
    pub vertical_page: i16,
    /// The routine the window calls for a command of its controls.
    pub command_handler: Handler,
    /// Where the window's menu object is, nought for none.
    pub menu: FarPointer,
    /// The routine the window calls for a command of its menu.
    pub menu_handler: Handler,
    /// Two words the game clears when it makes the object and never reads.
    pub left_button_word: i16,
    pub right_button_word: i16,
}

impl EventWindow {
    pub const NOT_RUNNING: EventWindow = EventWindow {
        running: 0,
        min_track_width: 0,
        min_track_height: 0,
        max_track_width: 0,
        max_track_height: 0,
        horizontal_page: 0,
        vertical_page: 0,
        menu: FarPointer::NONE,
        command_handler: Handler::NONE,
        menu_handler: Handler::NONE,
        left_button_word: 0,
        right_button_word: 0,
    };
}

/// The original's `GetEventWindow`: the window whose event is being handled.
pub fn get_event_window(game: &Game) -> WindowRef {
    game.event_window
}

/// The original's `SetEventWindow`: names the window whose event is being handled, and
/// gives the one named before.
pub fn set_event_window(game: &mut Game, window: WindowRef) -> WindowRef {
    std::mem::replace(&mut game.event_window, window)
}

/// The original's `IsBackdrop`: the window that covers the desktop behind the game's
/// opening screens, or none.
pub fn is_backdrop(game: &Game) -> WindowRef {
    game.backdrop_window
}

/// Where the original keeps the main window's window object, as `import/addresses.json`
/// records it: the number of its segment above its place in that segment.
pub const MAIN_WINDOW_OBJECT: WindowRef = WindowRef((20 << 16) | 1482);

/// Where the original keeps the dialog part of the report window, as
/// `import/addresses.json` records it.
pub const REPORT_WINDOW_DIALOG: WindowRef = WindowRef((20 << 16) | 7468);

/// Where the original keeps the dialog part of the Europe screen's window, as
/// `import/addresses.json` records it.
pub const EUROPE_WINDOW_DIALOG: WindowRef = WindowRef((20 << 16) | 12280);

/// Where the original keeps the dialog part of the small map's window, as
/// `import/addresses.json` records it.
pub const MINI_WINDOW_DIALOG: WindowRef = WindowRef((20 << 16) | 3590);

/// The original's `SetPopupParent`: names the window that popups open over.
pub fn set_popup_parent(game: &mut Game, parent: WindowRef) {
    game.popup_parent = parent;
}

/// The original's `popup_owner_get`: the window that popups open over.
pub fn popup_owner_get(game: &Game) -> WindowRef {
    game.popup_parent
}

/// The original's `EventWin_EndModal`: ends a window's modal loop, and leaves the game
/// with no modal window whichever window that was.
pub fn event_win_end_modal(game: &mut Game, window: &mut EventWindow) {
    game.modal_window = WindowRef::NONE;
    window.running = 0;
}

/// The original's `get_win_1008_e4e5`: the system's window a window object draws in.
pub fn get_win_1008_e4e5(screen: &Screen) -> WindowRef {
    screen.window
}

/// The original's `get_win_1030_ed1f`: the system's window a window object draws in.
pub fn get_win_1030_ed1f(screen: &Screen) -> WindowRef {
    screen.window
}

/// The original's `get_win_1038_e372`: the system's window a window object draws in.
pub fn get_win_1038_e372(screen: &Screen) -> WindowRef {
    screen.window
}

/// The original's `get_win_1040_aee6`: the system's window a window object draws in.
pub fn get_win_1040_aee6(screen: &Screen) -> WindowRef {
    screen.window
}

/// The original's `get_win_1048_e6d0`: the system's window a window object draws in.
pub fn get_win_1048_e6d0(screen: &Screen) -> WindowRef {
    screen.window
}

/// The original's `get_win_1050_94fb`: the system's window a window object draws in.
pub fn get_win_1050_94fb(screen: &Screen) -> WindowRef {
    screen.window
}

/// The original's `get_win_1060_ab6e`: the system's window a window object draws in.
pub fn get_win_1060_ab6e(screen: &Screen) -> WindowRef {
    screen.window
}
