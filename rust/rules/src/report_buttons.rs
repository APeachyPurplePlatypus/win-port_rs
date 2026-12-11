//! The buttons a report window makes for itself as it shows a report.

use crate::button_setup::{sbutton_init_1058_c11b, ButtonPlace, ButtonSetup};
use crate::control::set_button_action_1058_c17f;
use crate::control_chain::Controls;
use crate::control_copies::sbutton_ctor;
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::host::SystemControls;
use crate::window_object::DialogWindow;

/// Makes a push button for the report window's dialog part, as the original's `new SButton`
/// does, sets it up there and has its click call `action`. Gives where it is kept.
pub fn make_report_button(
    controls: &mut Controls,
    system: &mut impl SystemControls,
    dialog: &mut DialogWindow,
    setup: &ButtonSetup,
    action: Handler,
) -> FarPointer {
    let address = controls.make_button(sbutton_ctor);
    let mut button = controls.new_button(address, "make_report_button");
    let place = ButtonPlace {
        address,
        button: &mut button,
    };
    sbutton_init_1058_c11b(controls, system, place, dialog, setup);
    set_button_action_1058_c17f(&mut button, action);
    controls.keep_new_button(address, button);
    address
}
