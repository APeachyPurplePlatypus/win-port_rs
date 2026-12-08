//! What the game's child windows (the map, a colony, Europe) keep besides their picture.

pub const OWN_MESSAGE_BYTES: usize = 0xa0;
const TERMINATOR: u8 = 0;
const WORD_GAP: &[u8] = b" ";

/// The line a child window shows as its own message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnMessage {
    /// The text, ended by a zero byte.
    pub text: [u8; OWN_MESSAGE_BYTES],
    pub is_active: bool,
    pub kind: u8,
}

impl OwnMessage {
    pub const BLANK: OwnMessage = OwnMessage {
        text: [0; OWN_MESSAGE_BYTES],
        is_active: false,
        kind: 0,
    };

    fn length(&self, routine: &str) -> usize {
        self.text
            .iter()
            .position(|byte| *byte == TERMINATOR)
            .unwrap_or_else(|| panic!("{routine} finds no end to the window's own message"))
    }

    fn append(&mut self, addition: &[u8], routine: &str) {
        let start = self.length(routine);
        let end = start + addition.len();
        assert!(
            end < OWN_MESSAGE_BYTES,
            "{routine} would write byte {end} of an own message that holds {OWN_MESSAGE_BYTES}"
        );
        self.text[start..end].copy_from_slice(addition);
        self.text[end] = TERMINATOR;
    }
}

/// The original's `ColChild_CancelMessage`: the window has no message of its own any more.
pub fn col_child_cancel_message(message: &mut OwnMessage, _unused: i16) {
    message.is_active = false;
    message.kind = 0;
    message.text[0] = TERMINATOR;
}

/// The original's `ColChild_ActivateMessage`: the window has a message of its own, of the
/// given kind. Only the kind's low byte is kept.
pub fn col_child_activate_message(message: &mut OwnMessage, kind: i16, _unused: i32) {
    message.is_active = true;
    message.kind = kind as u8;
}

/// The original's `ColChild_AddStringToMessage`: adds a text and a space to the window's own
/// message. `addition` is the text without its terminator.
pub fn col_child_add_string_to_message(message: &mut OwnMessage, addition: &[u8]) {
    const ROUTINE: &str = "ColChild_AddStringToMessage";
    message.append(addition, ROUTINE);
    message.append(WORD_GAP, ROUTINE);
}

/// The original's `ColChild_BackspaceMessage`: takes the last character off the window's
/// own message, if it has one.
pub fn col_child_backspace_message(message: &mut OwnMessage) {
    let length = message.length("ColChild_BackspaceMessage");
    if length != 0 {
        message.text[length - 1] = TERMINATOR;
    }
}

/// What the map window keeps about how the map is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapWindow {
    /// How far the map is zoomed: nought for squares of the size they are stored at.
    pub zoom: i16,
}

/// The original's `MapWin_GetZoom`: how far the map is zoomed.
pub fn map_win_get_zoom(window: &MapWindow) -> i16 {
    window.zoom
}

const EIGHTHS_AT_NO_ZOOM: i16 = 8;
const EIGHTHS_IN_A_WHOLE: i16 = 8;
const SQUARE_SIZE_SHIFT: u32 = 5;

/// The original's `MapWin_TileSize`: how many screen dots a map square is across at the
/// window's zoom. Each step of zoom adds an eighth of the size at no zoom.
pub fn map_win_tile_size(window: &MapWindow) -> i16 {
    let eighths = window.zoom.wrapping_add(EIGHTHS_AT_NO_ZOOM);
    eighths.wrapping_shl(SQUARE_SIZE_SHIFT) / EIGHTHS_IN_A_WHOLE
}
