//! Emptying a popup of everything it was given, ready to be filled again.

use crate::control_look::ControlLook;
use crate::drawing::Font;
use crate::event_table::Handler;
use crate::host::WindowSystem;
use crate::popup::{popup_set_font, Popup, PopupWindow};

/// Where a popup is placed or asked to be, before anyone says.
const UNPLACED: i16 = -1;
const ROOM_INSIDE_BOX: i16 = 2;
const ROOM_BETWEEN_PARTS_ABOVE_ANOTHER: i16 = 5;
const ROOM_BETWEEN_BUTTONS: i16 = 4;
const ONE_COLUMN: i16 = 1;

/// The original's `Popup_clear`: lets a popup forget its window, its texts, its lists, its
/// controls and its sizes, and gives it the game's popup font and colours and its usual
/// spacing. The original reads the font through the game's pointer to it.
pub fn popup_clear(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    popup_font: Font,
    look: &ControlLook,
) {
    popup.window_object = None;
    popup.window = PopupWindow::default();
    popup.framed = 0;
    popup_set_font(system, popup, look.popup_font, popup_font);
    forget_counts(popup);
    forget_places(popup);
    forget_sizes(popup);
    forget_contents(popup);
    popup.text_color = i16::from(look.popup_text_color);
    popup.highlight_color = i16::from(look.popup_hilite_color);
    popup.alternate_color = i16::from(look.popup_third_setting);
    popup.vertical_padding = ROOM_INSIDE_BOX;
    popup.horizontal_padding = ROOM_INSIDE_BOX;
    popup.vertical_gap = ROOM_BETWEEN_PARTS_ABOVE_ANOTHER;
    popup.horizontal_gap = ROOM_BETWEEN_BUTTONS;
    popup.item_margin = 0;
    popup.columns = ONE_COLUMN;
    popup.draw_sprite = Handler::NONE;
    popup.on_click = Handler::NONE;
    popup.result = 0;
    popup.extra_button_chosen = 0;
}

fn forget_counts(popup: &mut Popup) {
    popup.line_count = 0;
    popup.edit_count = 0;
    popup.item_count = 0;
    popup.picture_count = 0;
    popup.button_count = 0;
    popup.extra_button_count = 0;
    popup.flags = 0;
}

fn forget_places(popup: &mut Popup) {
    popup.position_left = UNPLACED;
    popup.position_top = UNPLACED;
    popup.origin_left = 0;
    popup.origin_top = 0;
    popup.window_left = 0;
    popup.window_top = 0;
    popup.box_left = 0;
    popup.box_top = 0;
    popup.requested_left = UNPLACED;
    popup.requested_top = UNPLACED;
}

fn forget_sizes(popup: &mut Popup) {
    popup.box_width = 0;
    popup.box_height = 0;
    popup.window_width = 0;
    popup.window_height = 0;
    popup.min_height = 0;
    popup.label_width = 0;
    popup.item_width = 0;
    popup.width = 0;
    popup.picture_width = 0;
    popup.edit_width = 0;
}

fn forget_contents(popup: &mut Popup) {
    popup.chosen_item = None;
    popup.chosen_picture = None;
    popup.first_item = None;
    popup.last_item = None;
    popup.first_line = None;
    popup.first_picture = None;
    popup.first_edit = None;
    popup.title = None;
    popup.list_box = None;
    popup.check_boxes = None;
    popup.radios = None;
    popup.edit_boxes = None;
    popup.button_controls = None;
    popup.regions = None;
}
