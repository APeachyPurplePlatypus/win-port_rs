//! What a popup keeps: a box over the game that shows text and takes an answer.

use crate::event_table::Handler;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Popup {
    pub min_height: i16,
    pub columns: i16,
    pub flags: i16,
    pub result: i16,
    pub width: i16,
    pub on_click: Handler,
    pub draw_sprite: Handler,
}

/// Set in a popup's flags for one that offers help.
const HELP_FLAG: i16 = 0x80;

/// The original's `Popup_help_me`: whether a popup offers help.
pub fn popup_help_me(popup: &Popup) -> i16 {
    i16::from(popup.flags & HELP_FLAG != 0)
}

/// The original's `Popup_set_columns`: sets how many columns a popup's list has.
pub fn popup_set_columns(popup: &mut Popup, columns: i16) {
    popup.columns = columns;
}

/// The original's `Popup_set_draw_sprite`: names the routine a popup calls to draw one of
/// its pictures.
pub fn popup_set_draw_sprite(popup: &mut Popup, handler: Handler) {
    popup.draw_sprite = handler;
}

/// The original's `Popup_set_on_click`: names the routine a popup calls when it is clicked.
pub fn popup_set_on_click(popup: &mut Popup, handler: Handler) {
    popup.on_click = handler;
}

/// The original's `Popup_set_result`: sets the answer a popup gives.
pub fn popup_set_result(popup: &mut Popup, result: i16) {
    popup.result = result;
}

/// The original's `Popup_set_width`: sets how wide a popup is.
pub fn popup_set_width(popup: &mut Popup, width: i16) {
    popup.width = width;
}

/// The original's `Popup_set_height`: sets the least height a popup may have.
pub fn popup_set_height(popup: &mut Popup, height: i16) {
    popup.min_height = height;
}
