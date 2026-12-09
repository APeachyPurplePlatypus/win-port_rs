//! Setting a window's push buttons up.

use crate::control::Button;
use crate::control_chain::{
    dlg_control_init_1010_edf9, dlg_control_init_1030_ec80, dlg_control_init_1048_e633,
    dlg_control_init_1050_9418, dlg_control_init_1058_c3f6, ControlSetup, Controls,
};
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::host::SystemControls;
use crate::screen_area::Rect;
use crate::window_object::DialogWindow;
use crate::window_ref::WindowRef;

/// The kind every push button is set up as.
pub const BUTTON_KIND: i16 = 6;
const SHOWN: i16 = 1;
const ENABLED: i16 = 1;

/// What a push button is set up with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonSetup<'a> {
    /// Where the original keeps the window the button is in.
    pub window: WindowRef,
    pub id: i16,
    pub area: Rect,
    /// The button's title, without the zero byte that ends it in the original.
    pub title: &'a [u8],
}

/// The button a routine sets up: the control every kind of control starts with, which
/// the original keeps at `address`, and what a button keeps after it. The handle of the
/// button's window, one number in the original, is in both.
pub struct ButtonPlace<'a> {
    pub address: FarPointer,
    pub button: &'a mut Button,
}

type ControlSetter = fn(&mut Controls, FarPointer, &mut DialogWindow, &ControlSetup);

fn set_up_button(
    set_up_control: ControlSetter,
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ButtonPlace,
    window: &mut DialogWindow,
    setup: &ButtonSetup,
) {
    let control_setup = ControlSetup {
        window: setup.window,
        kind: BUTTON_KIND,
        id: setup.id,
        area: setup.area,
    };
    set_up_control(controls, place.address, window, &control_setup);
    place.button.action = Handler::NONE;
    let handle = host.init_button(&setup.area, place.address, setup.title, SHOWN) as i16;
    place.button.system_window = handle;
    let mut control = *controls
        .get(place.address)
        .expect("the control was set up just now");
    control.system_window = handle;
    controls.keep_at(place.address, control);
    place.button.enabled = ENABLED;
}

/// The original's `sbutton_init_1010_eeac`: sets a push button up as a control of `window` at the end of
/// its chain, without a routine to call, has the system make the button, and enables it.
pub fn sbutton_init_1010_eeac(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ButtonPlace,
    window: &mut DialogWindow,
    setup: &ButtonSetup,
) {
    set_up_button(
        dlg_control_init_1010_edf9,
        controls,
        host,
        place,
        window,
        setup,
    );
}

/// The original's `ctl_init_button_1030_e55b`: sets a push button up as a control of `window` at the end of
/// its chain, without a routine to call, has the system make the button, and enables it.
pub fn ctl_init_button_1030_e55b(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ButtonPlace,
    window: &mut DialogWindow,
    setup: &ButtonSetup,
) {
    set_up_button(
        dlg_control_init_1030_ec80,
        controls,
        host,
        place,
        window,
        setup,
    );
}

/// The original's `ctl_init_button_1048_e831`: sets a push button up as a control of `window` at the end of
/// its chain, without a routine to call, has the system make the button, and enables it.
pub fn ctl_init_button_1048_e831(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ButtonPlace,
    window: &mut DialogWindow,
    setup: &ButtonSetup,
) {
    set_up_button(
        dlg_control_init_1048_e633,
        controls,
        host,
        place,
        window,
        setup,
    );
}

/// The original's `ctl_init_button_1050_8ac8`: sets a push button up as a control of `window` at the end of
/// its chain, without a routine to call, has the system make the button, and enables it.
pub fn ctl_init_button_1050_8ac8(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ButtonPlace,
    window: &mut DialogWindow,
    setup: &ButtonSetup,
) {
    set_up_button(
        dlg_control_init_1050_9418,
        controls,
        host,
        place,
        window,
        setup,
    );
}

/// The original's `sbutton_init_1058_c11b`: sets a push button up as a control of `window` at the end of
/// its chain, without a routine to call, has the system make the button, and enables it.
pub fn sbutton_init_1058_c11b(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ButtonPlace,
    window: &mut DialogWindow,
    setup: &ButtonSetup,
) {
    set_up_button(
        dlg_control_init_1058_c3f6,
        controls,
        host,
        place,
        window,
        setup,
    );
}

/// The original's `sbutton_init_f20`: gives a push button its colour and sets it up as
/// [`sbutton_init_1010_eeac`] does.
pub fn sbutton_init_f20(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ButtonPlace,
    window: &mut DialogWindow,
    setup: &ButtonSetup,
    color: i16,
) {
    place.button.color = color;
    sbutton_init_1010_eeac(controls, host, place, window, setup);
}

/// The original's `ctl_init_button_1048_e04d`: gives a push button its colour and sets it up as
/// [`ctl_init_button_1048_e831`] does.
pub fn ctl_init_button_1048_e04d(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ButtonPlace,
    window: &mut DialogWindow,
    setup: &ButtonSetup,
    color: i16,
) {
    place.button.color = color;
    ctl_init_button_1048_e831(controls, host, place, window, setup);
}
