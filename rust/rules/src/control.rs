//! What the controls of a window keep: its buttons, check boxes, radio sets, scroll bars and
//! the regions that take clicks.

use crate::drawing::Port;
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::host::WindowSystem;
use crate::screen_area::Rect;
use crate::window_object::DialogWindow;
use crate::window_ref::WindowRef;

/// What every control keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Control {
    pub kind: i16,
    pub id: i16,
    pub window: WindowRef,
    /// Where in its window the control is.
    pub area: Rect,
    pub system_window: i16,
    pub next: FarPointer,
    /// Not nought for the control that takes the keyboard when its window opens.
    pub initial_focus: i8,
    /// The key that presses the control.
    pub hotkey: i8,
    /// Where the key's letter is in the control's title, or negative for no key.
    pub hotkey_position: i16,
}

/// The key that presses a control, and where its letter is in the control's title:
/// negative for no key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hotkey {
    pub key: i8,
    pub position: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Button {
    /// The handle of the button's own window in the system.
    pub system_window: i16,
    pub action: Handler,
    pub enabled: i16,
    pub color: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckBox {
    pub on_change: Handler,
    pub checked: i16,
    pub enabled: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListBox {
    /// How many lines the list holds.
    pub count: i16,
    /// A number the original clears when it makes the list and never reads.
    pub unread_long: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditBox {
    pub on_change: Handler,
    /// The routine that may refuse a key typed into the box.
    pub key_filter: Handler,
    /// Not nought for a box of more than one line.
    pub multiline: i8,
    /// A number the original clears when it makes the box and never reads.
    pub unread_long: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageButton {
    pub on_click: Handler,
    pub on_right_click: Handler,
    /// The picture the button shows released, and pressed.
    pub released_face: Port,
    pub pressed_face: Port,
    /// Where the colours its pictures are drawn with are kept.
    pub colors: FarPointer,
    pub remakes_faces: bool,
}

/// How a button that shows pictures looks: where its corner is, the pictures it shows
/// pressed and released, and which of their colours it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageButtonLook {
    pub x: i16,
    pub y: i16,
    pub pressed_picture: i16,
    pub released_picture: i16,
    pub first_color: i16,
    pub color_count: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollBar {
    pub on_change: Handler,
    /// The routine called while the bar's thumb is dragged.
    pub on_track: Handler,
    /// How far a click beside the thumb moves it.
    pub page: i16,
    /// The place the bar's thumb shows.
    pub place: i16,
    /// A number the original sets to 1 when the bar is set up and never reads.
    pub unread_flag: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RadioSet {
    pub on_change: Handler,
    pub on_double_click: Handler,
    pub on_right_button_down: Handler,
    pub count: i16,
    pub columns: i16,
    pub current_item: i16,
    /// The system's handle of the memory the buttons are kept in.
    pub items_handle: i16,
    pub items: FarPointer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub on_enter: Handler,
    pub on_leave: Handler,
    pub on_click: Handler,
    pub on_press: Handler,
    pub on_double_click: Handler,
}

/// The original's `ctl_next_1060_abe3`: the control after this one in its window.
pub fn ctl_next_1060_abe3(control: &Control) -> FarPointer {
    control.next
}

/// The original's `ctl_id_1060_abca`: the control's number in its window.
pub fn ctl_id_1060_abca(control: &Control) -> i16 {
    control.id
}

/// The original's `ctl_kind_1060_ac19`: what kind of control this is.
pub fn ctl_kind_1060_ac19(control: &Control) -> i16 {
    control.kind
}

/// The original's `ctl_hwnd_1060_ac4a`: the system's window the control draws in.
pub fn ctl_hwnd_1060_ac4a(control: &Control) -> i16 {
    control.system_window
}

/// The original's `ctl_window_1060_ab51`: the window the control belongs to.
pub fn ctl_window_1060_ab51(control: &Control) -> WindowRef {
    control.window
}

/// The original's `ctl_window_1050_948e`: the window the control belongs to.
pub fn ctl_window_1050_948e(control: &Control) -> WindowRef {
    control.window
}

/// The original's `link_derived_to_ctl`: makes a control the OK button of the window it
/// belongs to, `dialog`.
pub fn link_derived_to_ctl(dialog: &mut DialogWindow, control_address: FarPointer) {
    dialog.ok_button = control_address;
}

/// The original's `get_initial_focus`: whether the control takes the keyboard when its window
/// opens.
pub fn get_initial_focus(control: &Control) -> i8 {
    control.initial_focus
}

/// The original's `set_initial_focus`: makes the control the one that takes the keyboard when
/// its window opens.
pub fn set_initial_focus(control: &mut Control) {
    control.initial_focus = 1;
}

/// The original's `set_button_action_1058_c17f`: names the routine a button calls when it is
/// pressed.
pub fn set_button_action_1058_c17f(button: &mut Button, action: Handler) {
    button.action = action;
}

/// The original's `set_button_action_1030_e5bf`: names the routine a button calls when it is
/// pressed.
pub fn set_button_action_1030_e5bf(button: &mut Button, action: Handler) {
    button.action = action;
}

/// The original's `set_button_action_1010_eaf5`: names the routine a button calls when it is
/// pressed.
pub fn set_button_action_1010_eaf5(button: &mut Button, action: Handler) {
    button.action = action;
}

/// The original's `set_button_action_1048_e087`: names the routine a button calls when it is
/// pressed.
pub fn set_button_action_1048_e087(button: &mut Button, action: Handler) {
    button.action = action;
}

/// The original's `set_button_action_1050_8b2c`: names the routine a button calls when it is
/// pressed.
pub fn set_button_action_1050_8b2c(button: &mut Button, action: Handler) {
    button.action = action;
}

/// The original's `get_button_enabled_1060_ac31`: whether a button can be pressed.
pub fn get_button_enabled_1060_ac31(button: &Button) -> i16 {
    button.enabled
}

/// The original's `get_check_enabled_1060_ac63`: whether a check box can be changed.
pub fn get_check_enabled_1060_ac63(check: &CheckBox) -> i16 {
    check.enabled
}

/// The original's `get_checked_1050_8d83`: whether a check box is checked.
pub fn get_checked_1050_8d83(check: &CheckBox) -> i16 {
    check.checked
}

/// The original's `set_checked_1050_87a2`: checks a check box or clears it.
pub fn set_checked_1050_87a2(check: &mut CheckBox, checked: i16) {
    check.checked = checked;
}

/// The original's `set_control_action_1048_d65a`: names the routine a picture button calls
/// when it is clicked.
pub fn set_control_action_1048_d65a(button: &mut ImageButton, action: Handler) {
    button.on_click = action;
}

/// The original's `set_control_action_1010_eb0f`: names the routine a picture button calls
/// when it is clicked.
pub fn set_control_action_1010_eb0f(button: &mut ImageButton, action: Handler) {
    button.on_click = action;
}

/// The original's `set_control_action_1040_aecc`: names the routine a picture button calls
/// when it is clicked.
pub fn set_control_action_1040_aecc(button: &mut ImageButton, action: Handler) {
    button.on_click = action;
}

/// The original's `set_control_action_1058_bb68`: names the routine a picture button calls
/// when it is clicked.
pub fn set_control_action_1058_bb68(button: &mut ImageButton, action: Handler) {
    button.on_click = action;
}

/// The original's `set_control_action_1060_6584`: names the routine a picture button calls
/// when it is clicked.
pub fn set_control_action_1060_6584(button: &mut ImageButton, action: Handler) {
    button.on_click = action;
}

/// The original's `set_control_action_1060_6685`: names the routine a scroll bar calls when it
/// is moved.
pub fn set_control_action_1060_6685(bar: &mut ScrollBar, action: Handler) {
    bar.on_change = action;
}

/// The original's `get_cur_item_1050_848f`: which button of a radio set is chosen.
pub fn get_cur_item_1050_848f(radios: &RadioSet) -> i16 {
    radios.current_item
}

/// The original's `set_cur_item_1050_88f0`: chooses a button of a radio set.
pub fn set_cur_item_1050_88f0(radios: &mut RadioSet, current_item: i16) {
    radios.current_item = current_item;
}

/// The original's `get_items_1060_ac7c`: where a radio set keeps its buttons.
pub fn get_items_1060_ac7c(radios: &RadioSet) -> FarPointer {
    radios.items
}

/// The original's `set_radio_dblclk_1050_88d6`: names the routine a radio set calls when a
/// button is clicked twice.
pub fn set_radio_dblclk_1050_88d6(radios: &mut RadioSet, action: Handler) {
    radios.on_double_click = action;
}

/// The original's `set_region_click_1010_e93f`: names the routine a region of a window calls
/// when it is clicked.
pub fn set_region_click_1010_e93f(region: &mut Region, action: Handler) {
    region.on_click = action;
}

/// The original's `set_region_click_1048_e033`: names the routine a region of a window calls
/// when it is clicked.
pub fn set_region_click_1048_e033(region: &mut Region, action: Handler) {
    region.on_click = action;
}

/// The original's `set_region_click_1050_89cd`: names the routine a region of a window calls
/// when it is clicked.
pub fn set_region_click_1050_89cd(region: &mut Region, action: Handler) {
    region.on_click = action;
}

/// The original's `radio_count_1060_ac99`: how many buttons a radio set has.
pub fn radio_count_1060_ac99(radios: &RadioSet) -> i16 {
    radios.count
}

/// The original's `checkbox_disable`: makes a check box one that cannot be changed.
pub fn checkbox_disable(check: &mut CheckBox) {
    check.enabled = 0;
}

/// The original's `ctl_move`: moves a control's own window, keeping its size.
pub fn ctl_move(system: &mut impl WindowSystem, control: &Control, x: i16, y: i16) {
    system.move_control(control.system_window, x, y);
}

/// The original's `MSSetSBValue`: notes the place a scroll bar's thumb shows, and has the
/// system show it there.
pub fn msset_sbvalue(
    system: &mut impl WindowSystem,
    control: &Control,
    bar: &mut ScrollBar,
    place: i16,
) {
    bar.place = place;
    system.set_scroll_bar_place(control.system_window, place);
}

/// The original's `MSSetEBLimit`: sets how many letters an edit box takes.
pub fn msset_eblimit(system: &mut impl WindowSystem, edit_box: &Control, limit: i16) {
    system.set_edit_limit(edit_box.system_window, limit);
}

/// The original's `ctl_get_text`: copies the text of a control that has a window of its
/// own into `text`, ended by a zero byte.
pub fn ctl_get_text(system: &mut impl WindowSystem, control: &Control, text: &mut [u8]) {
    system.copy_window_text(control.system_window, text);
}

/// The original's `listbox_get_text_1050_8d5d`: copies a line of a list box into `text`,
/// ended by a zero byte.
pub fn listbox_get_text_1050_8d5d(
    system: &mut impl WindowSystem,
    control: &Control,
    line: i16,
    text: &mut [u8],
) {
    system.copy_list_line(control.system_window, line, text);
}

/// The original's `ctl_sel_text`: copies the line picked in a list box into `text`,
/// ended by a zero byte.
pub fn ctl_sel_text(system: &mut impl WindowSystem, control: &Control, text: &mut [u8]) {
    system.copy_picked_list_line(control.system_window, text);
}

/// The original's `obj_forward_and_count`: adds a line to the end of a list box, and
/// counts it.
pub fn obj_forward_and_count(
    system: &mut impl WindowSystem,
    control: &Control,
    list_box: &mut ListBox,
    text: &[u8],
) {
    system.add_list_line(control.system_window, text);
    list_box.count = list_box.count.wrapping_add(1);
}

/// The original's `ctl_get_scroll_range`: the least and the greatest place of a scroll
/// bar's thumb.
pub fn ctl_get_scroll_range(system: &mut impl WindowSystem, control: &Control) -> (i16, i16) {
    system.scroll_bar_range(control.system_window)
}

/// Whether a scroll bar's range is at least as long as a page.
pub(crate) fn range_is_at_least((least, greatest): (i16, i16), page: i16) -> bool {
    greatest.wrapping_sub(least) >= page
}

/// The original's `set_bar_page`: sets how far a click beside a scroll bar's thumb moves
/// it, unless that is further than the bar's whole range.
pub fn set_bar_page(
    system: &mut impl WindowSystem,
    control: &Control,
    bar: &mut ScrollBar,
    page: i16,
) {
    if range_is_at_least(ctl_get_scroll_range(system, control), page) {
        bar.page = page;
    }
}
