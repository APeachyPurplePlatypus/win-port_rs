//! Making the controls of a dialog window: what each kind holds before it is set up.

use crate::control::{Button, Control, EditBox, ImageButton, ListBox, RadioSet, ScrollBar};
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::port_making::grport_ctor;
use crate::screen_area::Rect;
use crate::window_ref::WindowRef;

const NO_HOTKEY: i8 = 0;
const NO_HOTKEY_POSITION: i16 = -1;
const NO_COLOR: i16 = -1;
const SCROLL_PAGE: i16 = 1;

/// The original's `DlgControl_ctor_1008_ec05`: a control in no window, with no place, no
/// window of its own, no key and nothing after it. Its kind is left as it was.
pub fn dlg_control_ctor_1008_ec05(control: &mut Control) {
    *control = Control {
        kind: control.kind,
        id: 0,
        window: WindowRef::NONE,
        area: Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        system_window: 0,
        next: FarPointer::NONE,
        initial_focus: 0,
        hotkey: NO_HOTKEY,
        hotkey_position: NO_HOTKEY_POSITION,
    };
}

/// The original's `SButton_ctor_1008_e799`: a push button with no key and no colour of its
/// own.
pub fn sbutton_ctor_1008_e799(control: &mut Control, button: &mut Button) {
    dlg_control_ctor_1008_ec05(control);
    // The handle of the button's window is one number in the original, kept in both parts.
    button.system_window = control.system_window;
    control.hotkey = NO_HOTKEY;
    button.color = NO_COLOR;
}

/// The original's `SCheckBox_ctor`: a check box that keeps what it held, apart from the
/// control it starts with.
pub fn scheck_box_ctor(control: &mut Control) {
    dlg_control_ctor_1008_ec05(control);
}

/// The original's `SEditBox_ctor_1050_89e7`: a box of one line for typing in, calling no
/// routine when its text changes and refusing no key.
pub fn sedit_box_ctor_1050_89e7(control: &mut Control, edit_box: &mut EditBox) {
    dlg_control_ctor_1008_ec05(control);
    *edit_box = EditBox {
        on_change: Handler::NONE,
        key_filter: Handler::NONE,
        multiline: 0,
        unread_long: 0,
    };
}

/// The original's `SListBox_ctor`: a list whose count is left as it was.
pub fn slist_box_ctor(control: &mut Control, list_box: &mut ListBox) {
    dlg_control_ctor_1008_ec05(control);
    list_box.unread_long = 0;
}

/// The original's `SRadioSet_ctor_1050_87d1`: a set of radio buttons with no memory kept
/// for its buttons.
pub fn sradio_set_ctor_1050_87d1(control: &mut Control, radio_set: &mut RadioSet) {
    dlg_control_ctor_1008_ec05(control);
    radio_set.items_handle = 0;
}

/// The original's `SRegion_ctor_1008_e757`: a region that keeps the routines it named,
/// apart from the control it starts with.
pub fn sregion_ctor_1008_e757(control: &mut Control) {
    dlg_control_ctor_1008_ec05(control);
}

/// The original's `SScrollBar_ctor`: a scroll bar calling no routine when moved, whose
/// page is one.
pub fn sscroll_bar_ctor(control: &mut Control, scroll_bar: &mut ScrollBar) {
    dlg_control_ctor_1008_ec05(control);
    scroll_bar.page = SCROLL_PAGE;
    scroll_bar.on_change = Handler::NONE;
    scroll_bar.on_track = Handler::NONE;
}

/// The original's `SImageButton_ctor_1008_e6e9`: a button that shows pictures, whose
/// pictures are of no size yet and are not to be made again.
pub fn simage_button_ctor_1008_e6e9(control: &mut Control, button: &mut ImageButton) {
    dlg_control_ctor_1008_ec05(control);
    grport_ctor(&mut button.released_face);
    grport_ctor(&mut button.pressed_face);
    button.remakes_faces = false;
}
