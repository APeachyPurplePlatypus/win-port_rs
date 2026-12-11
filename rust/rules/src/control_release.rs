//! Letting go of the controls of a dialog window.

use crate::control::{Control, ImageButton, RadioSet};
use crate::control_chain::{dialog_win_remove_control, Controls};
use crate::control_copies::dlg_control_dtor_1050_92a3;
use crate::far_pointer::FarPointer;
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::window_object::DialogWindow;
use crate::window_ref::WindowRef;

const NO_CONTROL_WINDOW: i16 = 0;
const NO_MEMORY: i16 = 0;

/// The original's `DlgControl_dtor_1008_ec94`: takes the control at `control` out of the
/// chain of `window`, the dialog window it is in, if it is in one; leaves it with nothing
/// after it; and closes its window.
pub fn dlg_control_dtor_1008_ec94(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    const ROUTINE: &str = "DlgControl_dtor_1008_ec94";
    let ended = control_at(controls, control, ROUTINE);
    if ended.window != WindowRef::NONE {
        dialog_win_remove_control(controls, window, ended.id);
    }
    let mut unlinked = control_at(controls, control, ROUTINE);
    unlinked.next = FarPointer::NONE;
    controls.keep_at(control, unlinked);
    system.close_control(unlinked.kind, unlinked.system_window);
}

/// The original's `SRadioSet_dtor_1050_80a3`: lets go of the set of buttons `radios`,
/// the control at `control`, and of the memory its buttons are kept in where it holds some.
pub fn sradio_set_dtor_1050_80a3(
    system: &mut (impl WindowSystem + SystemControls),
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
    radios: &RadioSet,
) {
    if radios.items_handle != NO_MEMORY {
        system.unlock_memory(radios.items_handle);
        system.dispose_radio_buttons(radios.count, radios.items_handle);
    }
    dlg_control_dtor_1050_92a3(system, controls, window, control);
}

/// The original's `SButton_dtor_1008_e9d0`: lets go of a push button.
pub fn sbutton_dtor_1008_e9d0(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    end_control_of_kind(
        system,
        controls,
        window,
        control,
        "SButton_dtor_1008_e9d0",
        |system, handle| system.dispose_button(handle),
    );
}

/// The original's `SCheckBox_dtor`: lets go of a check box.
pub fn scheck_box_dtor(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    end_control_of_kind(
        system,
        controls,
        window,
        control,
        "SCheckBox_dtor",
        |system, handle| system.dispose_check_box(handle),
    );
}

/// The original's `SRegion_dtor_1008_ea2c`: lets go of a region that takes clicks.
pub fn sregion_dtor_1008_ea2c(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    end_control_of_kind(
        system,
        controls,
        window,
        control,
        "SRegion_dtor_1008_ea2c",
        |system, handle| system.dispose_region(handle),
    );
}

/// The original's `SScrollBar_dtor`: lets go of a scroll bar.
pub fn sscroll_bar_dtor(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    end_control_of_kind(
        system,
        controls,
        window,
        control,
        "SScrollBar_dtor",
        |system, handle| system.release_scroll_bar(handle),
    );
}

/// The original's `SEditBox_dtor_1050_8171`: lets go of a box for typing in.
pub fn sedit_box_dtor_1050_8171(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    end_control_of_kind(
        system,
        controls,
        window,
        control,
        "SEditBox_dtor_1050_8171",
        |system, handle| system.release_edit_box(handle),
    );
}

/// The original's `SListBox_dtor`: lets go of a list box.
pub fn slist_box_dtor(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    end_control_of_kind(
        system,
        controls,
        window,
        control,
        "SListBox_dtor",
        |system, handle| system.release_list_box(handle),
    );
}

/// The original's `SImageButton_dtor_1008_e8ee`: lets go of a button that shows pictures,
/// and of its pictures, pressed then released.
pub fn simage_button_dtor_1008_e8ee(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
    button: &mut ImageButton,
) {
    release_control_window(
        host,
        controls,
        control,
        "SImageButton_dtor_1008_e8ee",
        |host, handle| host.release_image_button(handle),
    );
    host.dispose_port(&mut button.pressed_face);
    host.dispose_port(&mut button.released_face);
    dlg_control_dtor_1008_ec94(host, controls, window, control);
}

/// Lets go of what a control of one kind holds in the system, where it holds a window,
/// then of the control every kind starts with.
fn end_control_of_kind<System: WindowSystem>(
    system: &mut System,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
    routine: &str,
    release_kind: impl FnOnce(&mut System, i16),
) {
    release_control_window(system, controls, control, routine, release_kind);
    dlg_control_dtor_1008_ec94(system, controls, window, control);
}

/// Lets go of the window a control of one kind holds in the system, where it holds one.
fn release_control_window<System>(
    system: &mut System,
    controls: &Controls,
    control: FarPointer,
    routine: &str,
    release_kind: impl FnOnce(&mut System, i16),
) {
    let handle = control_at(controls, control, routine).system_window;
    if handle != NO_CONTROL_WINDOW {
        release_kind(system, handle);
    }
}

fn control_at(controls: &Controls, control: FarPointer, routine: &str) -> Control {
    *controls.get(control).unwrap_or_else(|| {
        panic!(
            "{routine} lets go of a control at {:#010x}, where none is",
            control.0
        )
    })
}
