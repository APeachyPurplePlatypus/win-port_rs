//! What a popup keeps: a box over the game that shows text and takes an answer.

use crate::arithmetic::{max_int_1050_836b, min_ptr_1050_979f};
use crate::control::{ctl_get_text, Button, CheckBox, EditBox, ListBox, RadioSet, Region};
use crate::control_chain::{Controls, MadeControl, MadeControls};
use crate::drawing::{Font, Port, Sprite};
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::heap::Heap;
use crate::host::WindowSystem;
use crate::window_making::GameWindowParts;
use crate::window_ref::{event_win_end_modal, WindowRef};
use crate::window_system::{msget_line_height_1050_834b, msget_text_length_1050_8391};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Popup {
    pub min_height: i16,
    pub line_count: i16,
    pub edit_count: i16,
    pub item_count: i16,
    /// How many buttons the popup has besides its own.
    pub extra_button_count: i16,
    /// How many of its own buttons the popup has, and what each does.
    pub button_count: i16,
    pub buttons: [ButtonSlot; BUTTON_SLOTS],
    /// Which of the buttons besides its own was pressed, counted from 1.
    pub extra_button_chosen: i16,
    /// The controls the popup's items are shown with, once it is shown: a list box, a
    /// check box for each, or buttons of which one is picked.
    pub list_box: Option<MadeControl<ListBox>>,
    pub check_boxes: Option<MadeControls<CheckBox>>,
    pub radios: Option<MadeControl<RadioSet>>,
    /// The boxes the popup's text is typed into, once it is shown.
    pub edit_boxes: Option<MadeControls<EditBox>>,
    /// The push buttons the popup is answered with, once it is shown: its own, then the
    /// others it was given.
    pub button_controls: Option<MadeControls<Button>>,
    pub columns: i16,
    pub flags: i16,
    pub list_width: i16,
    pub list_height: i16,
    pub list_rows: i16,
    /// The room added to the width of each item's text.
    pub item_margin: i16,
    /// The room above and below the text of a popup's buttons.
    pub vertical_padding: i16,
    /// The room inside the popup's box to the left and right of what it holds.
    pub horizontal_padding: i16,
    /// The room between a popup's buttons.
    pub horizontal_gap: i16,
    /// The room between the parts of a popup, one above another.
    pub vertical_gap: i16,
    /// The colour the popup's text is drawn in.
    pub text_color: i16,
    /// The colour drawn in instead of the text's when one is asked for.
    pub alternate_color: i16,
    pub highlight_color: i16,
    pub result: i16,
    /// How wide the widest label of a box for typing in is.
    pub label_width: i16,
    /// How wide the widest item is.
    pub item_width: i16,
    pub width: i16,
    /// Where the popup's text starts: across, then down.
    pub text_left: i16,
    pub text_top: i16,
    /// Where the popup's list of items starts: across, then down.
    pub item_left: i16,
    pub item_top: i16,
    /// Where the popup's boxes for typing in start: across, then down.
    pub edit_left: i16,
    pub edit_top: i16,
    /// Where the popup's pictures start: across, then down.
    pub picture_left: i16,
    pub picture_top: i16,
    /// How far down the popup's buttons are, and how wide each of them is.
    pub button_top: i16,
    pub button_width: i16,
    /// How often the row of the pictures after the first wraps, and how tall that row is.
    pub picture_row_wraps: i16,
    pub picture_row_height: i16,
    /// The lines the popup's text is laid out into, as they are shown.
    pub poured_lines: PouredLines,
    /// How wide the widest box for typing in is, with its label.
    pub edit_width: i16,
    /// The font the popup writes with, and where the original keeps it.
    pub font: Font,
    pub font_at: FarPointer,
    /// How tall each item of the popup's list is.
    pub row_height: i16,
    /// Where in the popup's block its title is, as the places below are.
    pub title: Option<usize>,
    pub chosen_item: Option<usize>,
    pub first_item: Option<usize>,
    pub last_item: Option<usize>,
    pub first_line: Option<usize>,
    pub first_edit: Option<usize>,
    /// The first of the popup's pictures, whose previous is the last, and the chosen one.
    pub first_picture: Option<usize>,
    pub chosen_picture: Option<usize>,
    /// The picture the highlight is on.
    pub current_picture: Option<usize>,
    pub picture_count: i16,
    /// How wide the widest picture is, with its text.
    pub picture_width: i16,
    pub on_click: Handler,
    pub draw_sprite: Handler,
    /// Where the popup's window object is, once the popup has made it.
    pub window_object: Option<WindowRef>,
    pub window: PopupWindow,
    /// How wide the popup's window is.
    pub window_width: i16,
    /// Where the popup's window is on the desktop, across then down, and how tall it is.
    pub window_left: i16,
    pub window_top: i16,
    pub window_height: i16,
    /// Where the popup's box is placed on the desktop, across then down.
    pub position_left: i16,
    pub position_top: i16,
    /// Where it was asked to be shown, across then down; -1 where it was not.
    pub requested_left: i16,
    pub requested_top: i16,
    /// The corner of the area the popup was given to be shown in.
    pub origin_left: i16,
    pub origin_top: i16,
    /// Where in the window the popup's box of text starts, and how wide it is.
    pub box_left: i16,
    pub box_top: i16,
    pub box_width: i16,
    pub box_height: i16,
    /// Not nought for a popup drawn as a box over a tiled window, rather than filling its
    /// window.
    pub framed: i16,
    /// The picture a framed popup's window is tiled with.
    pub tile: Sprite,
    /// The picture of whoever the popup speaks for.
    pub portrait: Sprite,
    /// Where the popup keeps parts of its window, such as what lies under the highlight.
    pub saved: Port,
    /// The regions that take clicks on the popup's pictures, in the pictures' order.
    pub regions: Option<MadeControls<Region>>,
    /// The block the popup keeps its texts and lists in.
    pub arena: Heap,
    pub extra_button_labels: [Option<usize>; EXTRA_BUTTON_LIMIT],
}

/// The window object a popup is shown in: the port it draws on, the system's window it
/// shows on, its events and its modal loop.
pub type PopupWindow = GameWindowParts;

/// One line of a popup's text as it is shown: where in the popup's block its letters
/// start, how many there are, and where it is shown, across then down. No text marks the
/// slot after the last line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PouredLine {
    pub text: Option<usize>,
    pub length: i16,
    pub x: i16,
    pub y: i16,
}

/// How many lines of its text a popup has room for, as they are shown.
pub const POURED_LINE_SLOTS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PouredLines(pub [PouredLine; POURED_LINE_SLOTS]);

impl Default for PouredLines {
    fn default() -> PouredLines {
        PouredLines([PouredLine::default(); POURED_LINE_SLOTS])
    }
}

/// One of a popup's own buttons: what it does, and where it is across.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonSlot {
    pub command: i16,
    pub x: i16,
}

/// How many of its own buttons a popup has room for.
pub const BUTTON_SLOTS: usize = 6;

/// How many buttons a popup may have besides its own.
pub const EXTRA_BUTTON_LIMIT: usize = 3;

/// Set in a popup's flags for one that offers help.
pub(crate) const HELP_FLAG: i16 = 0x80;
/// Set in a popup's flags once it has its answer, which ends its wait for one.
pub const ANSWERED_FLAG: i16 = 0x400;

/// The original's `Popup_help_me`: whether a popup offers help.
pub fn popup_help_me(popup: &Popup) -> i16 {
    i16::from(popup.flags & HELP_FLAG != 0)
}

const ITEM_WIDTH: i16 = 0x20;
const ROOM_AROUND_EDITED_TEXT: i16 = 8;
const ROOM_AROUND_BUTTON_PADDING: i16 = 2;
const FIRST_EDIT_BOX: i16 = 0;

/// The original's `Popup_item_x_size`: how wide an item of a popup's list is, the same for
/// every popup.
pub fn popup_item_x_size(_popup: &Popup) -> i16 {
    ITEM_WIDTH
}

/// The original's `Popup_edit_y_size`: how tall a box for typing in is, in the font the
/// popup writes with. The original reads the font through the popup.
pub fn popup_edit_y_size(system: &mut impl WindowSystem, font: &Font) -> i16 {
    msget_line_height_1050_834b(system, font).wrapping_add(ROOM_AROUND_EDITED_TEXT)
}

/// The original's `Popup_button_y_size`: how tall a popup's buttons are, in the font the
/// popup writes with. The original reads the font through the popup.
pub fn popup_button_y_size(system: &mut impl WindowSystem, popup: &Popup, font: &Font) -> i16 {
    let padding_above_and_below = popup
        .vertical_padding
        .wrapping_add(ROOM_AROUND_BUTTON_PADDING)
        .wrapping_shl(1);
    msget_line_height_1050_834b(system, font).wrapping_add(padding_above_and_below)
}

/// The original's `Popup_item_y_size`: how tall an item of a popup's list is: a line and
/// a quarter of the font the popup writes with, at most the item's width and at least
/// one line. The original reads the font through the popup.
pub fn popup_item_y_size(system: &mut impl WindowSystem, popup: &Popup, font: &Font) -> i16 {
    let width = popup_item_x_size(popup);
    let line_and_a_quarter = msget_line_height_1050_834b(system, font).wrapping_mul(5) >> 2;
    let height = *min_ptr_1050_979f(&width, &line_and_a_quarter);
    max_int_1050_836b(height, msget_line_height_1050_834b(system, font))
}

/// The original's `Popup_set_font`: makes a popup write with a font, and sizes the items of
/// its list for it.
pub fn popup_set_font(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    font_at: FarPointer,
    font: Font,
) {
    popup.font = font;
    popup.font_at = font_at;
    popup.row_height = popup_item_y_size(system, popup, &font);
}

/// The original's `Popup_button_x_size`: how wide a button with the given text is, in
/// the font the popup writes with. The original reads the font through the popup.
pub fn popup_button_x_size(
    system: &mut impl WindowSystem,
    popup: &Popup,
    font: &Font,
    text: &[u8],
) -> i16 {
    let room_around_text = popup
        .horizontal_gap
        .wrapping_mul(2)
        .wrapping_add(2)
        .wrapping_shl(1);
    msget_text_length_1050_8391(system, font, text).wrapping_add(room_around_text)
}

/// The original's `popup_get_edit_text`: copies the text typed into one of the popup's
/// boxes into `text`, ended by a zero byte.
///
/// Panics for a box the popup does not have, where the original reads past its boxes.
pub fn popup_get_edit_text(
    system: &mut impl WindowSystem,
    controls: &Controls,
    popup: &Popup,
    edit_box: i16,
    text: &mut [u8],
) {
    const ROUTINE: &str = "popup_get_edit_text";

    let boxes = popup.edit_boxes.as_ref();
    let address = boxes
        .and_then(|boxes| boxes.address_at(edit_box))
        .unwrap_or_else(|| {
            let count = boxes.map_or(0, |boxes| boxes.parts.len());
            panic!("{ROUTINE} asks for box {edit_box} of the {count} the popup has")
        });
    ctl_get_text(system, controls.at(address, ROUTINE), text);
}

/// The original's `popup_get_first_edit_text`: copies the text typed into the popup's first
/// box into `text`, ended by a zero byte.
pub fn popup_get_first_edit_text(
    system: &mut impl WindowSystem,
    controls: &Controls,
    popup: &Popup,
    text: &mut [u8],
) {
    popup_get_edit_text(system, controls, popup, FIRST_EDIT_BOX, text);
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

/// The original's `popup_done`: marks the current popup as answered and ends the modal loop
/// of its window.
pub fn popup_done(game: &mut Game, popup: &mut Popup) {
    popup.flags |= ANSWERED_FLAG;
    event_win_end_modal(game, &mut popup.window.events);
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
