//! Pressing a dialog's controls from the keyboard, by the key marked in their titles.

use crate::button_setup::BUTTON_KIND;
use crate::control::{
    ctl_hwnd_1060_ac4a, ctl_kind_1060_ac19, get_button_enabled_1060_ac31,
    get_check_enabled_1060_ac63, get_items_1060_ac7c, radio_count_1060_ac99, Button, CheckBox,
    Control, RadioSet,
};
use crate::control_chain::Controls;
use crate::control_setups::{CHECK_BOX_KIND, RADIO_SET_KIND};
use crate::far_pointer::FarPointer;
use crate::host::SystemControls;
use crate::window_object::DialogWindow;

const PRESSED: i16 = 1;
const NOTHING_PRESSED: i16 = 0;

/// What the controls of a dialog keep after the part every kind of control starts with,
/// each found by where the original keeps the control.
pub trait ControlParts {
    fn button(&self, address: FarPointer) -> &Button;
    fn check_box(&self, address: FarPointer) -> &CheckBox;
    fn radio_set(&self, address: FarPointer) -> &RadioSet;
}

/// The original's `dialog_mnemonic`: presses the first of the window's controls that `key`
/// presses, in either case of its letter, and gives whether one was pressed. A push button
/// or check box is pressed by its own key while it can be pressed; a set of radio buttons,
/// which has no key of its own, picks the first of its buttons whose key it is.
pub fn dialog_mnemonic(
    system: &mut impl SystemControls,
    controls: &Controls,
    parts: &impl ControlParts,
    window: &DialogWindow,
    key: i8,
) -> i16 {
    let key = lower_case(key);
    let mut address = window.first_control;
    while address != FarPointer::NONE {
        let control = controls.at(address, "dialog_mnemonic");
        if press_by_key(system, parts, address, control, key) {
            return PRESSED;
        }
        address = control.next;
    }
    NOTHING_PRESSED
}

/// Lower-cases `key` as the original's run-time library does: only the letters A to Z.
fn lower_case(key: i8) -> i8 {
    (key as u8).to_ascii_lowercase() as i8
}

fn press_by_key(
    system: &mut impl SystemControls,
    parts: &impl ControlParts,
    address: FarPointer,
    control: &Control,
    key: i8,
) -> bool {
    let has_own_key = control.hotkey_position >= 0;
    if !has_own_key {
        return ctl_kind_1060_ac19(control) == RADIO_SET_KIND
            && pick_radio_button_by_key(system, parts.radio_set(address), key);
    }
    if control.hotkey != key {
        return false;
    }
    let kind = ctl_kind_1060_ac19(control);
    if kind == BUTTON_KIND && get_button_enabled_1060_ac31(parts.button(address)) != 0 {
        system.push_button(ctl_hwnd_1060_ac4a(control));
        return true;
    }
    if kind == CHECK_BOX_KIND && get_check_enabled_1060_ac63(parts.check_box(address)) != 0 {
        system.click_check_box(ctl_hwnd_1060_ac4a(control));
        return true;
    }
    false
}

fn pick_radio_button_by_key(system: &mut impl SystemControls, radios: &RadioSet, key: i8) -> bool {
    let buttons = get_items_1060_ac7c(radios);
    let picked = (0..radio_count_1060_ac99(radios)).find(|&place| {
        let hotkey = system.radio_button_hotkey(buttons, place);
        hotkey.position >= 0 && hotkey.key == key
    });
    let Some(place) = picked else {
        return false;
    };
    let button_window = system.radio_button_window(buttons, place);
    system.click_radio_button(button_window);
    true
}
