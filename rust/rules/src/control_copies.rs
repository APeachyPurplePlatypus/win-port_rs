//! Each code module's own copies of the routines that make and let go of the controls of a
//! dialog window.
//!
//! The original compiled these into every module that makes or lets go of a control, each
//! from the same source, so each copy does what the first does.

use crate::control::{Button, Control, EditBox, ImageButton, RadioSet};
use crate::control_chain::Controls;
use crate::control_making::{
    dlg_control_ctor_1008_ec05, sbutton_ctor_1008_e799, sedit_box_ctor_1050_89e7,
    simage_button_ctor_1008_e6e9, sradio_set_ctor_1050_87d1, sregion_ctor_1008_e757,
};
use crate::control_release::{
    dlg_control_dtor_1008_ec94, sbutton_dtor_1008_e9d0, sedit_box_dtor_1050_8171,
    simage_button_dtor_1008_e8ee, sregion_dtor_1008_ea2c,
};
use crate::far_pointer::FarPointer;
use crate::host::{Drawing, WindowSystem};
use crate::window_object::DialogWindow;

/// The original's `DlgControl_ctor_1030_f013`: module 1030's copy of [`dlg_control_ctor_1008_ec05`].
pub fn dlg_control_ctor_1030_f013(control: &mut Control) {
    dlg_control_ctor_1008_ec05(control);
}

/// The original's `DlgControl_ctor_1040_b0e8`: module 1040's copy of [`dlg_control_ctor_1008_ec05`].
pub fn dlg_control_ctor_1040_b0e8(control: &mut Control) {
    dlg_control_ctor_1008_ec05(control);
}

/// The original's `DlgControl_ctor_1048_ed24`: module 1048's copy of [`dlg_control_ctor_1008_ec05`].
pub fn dlg_control_ctor_1048_ed24(control: &mut Control) {
    dlg_control_ctor_1008_ec05(control);
}

/// The original's `DlgControl_ctor_1050_9389`: module 1050's copy of [`dlg_control_ctor_1008_ec05`].
pub fn dlg_control_ctor_1050_9389(control: &mut Control) {
    dlg_control_ctor_1008_ec05(control);
}

/// The original's `DlgControl_ctor_1058_c632`: module 1058's copy of [`dlg_control_ctor_1008_ec05`].
pub fn dlg_control_ctor_1058_c632(control: &mut Control) {
    dlg_control_ctor_1008_ec05(control);
}

/// The original's `DlgControl_ctor_1068_e3e9`: module 1068's copy of [`dlg_control_ctor_1008_ec05`].
pub fn dlg_control_ctor_1068_e3e9(control: &mut Control) {
    dlg_control_ctor_1008_ec05(control);
}

/// The original's `DlgControl_dtor_1030_f0a2`: module 1030's copy of [`dlg_control_dtor_1008_ec94`].
pub fn dlg_control_dtor_1030_f0a2(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    dlg_control_dtor_1008_ec94(system, controls, window, control);
}

/// The original's `DlgControl_dtor_1040_b177`: module 1040's copy of [`dlg_control_dtor_1008_ec94`].
pub fn dlg_control_dtor_1040_b177(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    dlg_control_dtor_1008_ec94(system, controls, window, control);
}

/// The original's `DlgControl_dtor_1048_edb3`: module 1048's copy of [`dlg_control_dtor_1008_ec94`].
pub fn dlg_control_dtor_1048_edb3(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    dlg_control_dtor_1008_ec94(system, controls, window, control);
}

/// The original's `DlgControl_dtor_1050_92a3`: module 1050's copy of [`dlg_control_dtor_1008_ec94`].
pub fn dlg_control_dtor_1050_92a3(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    dlg_control_dtor_1008_ec94(system, controls, window, control);
}

/// The original's `DlgControl_dtor_1058_c46c`: module 1058's copy of [`dlg_control_dtor_1008_ec94`].
pub fn dlg_control_dtor_1058_c46c(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    dlg_control_dtor_1008_ec94(system, controls, window, control);
}

/// The original's `DlgControl_dtor_1068_e376`: module 1068's copy of [`dlg_control_dtor_1008_ec94`].
pub fn dlg_control_dtor_1068_e376(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    dlg_control_dtor_1008_ec94(system, controls, window, control);
}

/// The original's `SButton_ctor`: a copy of [`sbutton_ctor_1008_e799`].
pub fn sbutton_ctor(control: &mut Control, button: &mut Button) {
    sbutton_ctor_1008_e799(control, button);
}

/// The original's `SButton_ctor_1030_edda`: module 1030's copy of [`sbutton_ctor_1008_e799`].
pub fn sbutton_ctor_1030_edda(control: &mut Control, button: &mut Button) {
    sbutton_ctor_1008_e799(control, button);
}

/// The original's `SButton_ctor_1040_acd8`: module 1040's copy of [`sbutton_ctor_1008_e799`].
pub fn sbutton_ctor_1040_acd8(control: &mut Control, button: &mut Button) {
    sbutton_ctor_1008_e799(control, button);
}

/// The original's `SButton_ctor_1048_ea17`: module 1048's copy of [`sbutton_ctor_1008_e799`].
pub fn sbutton_ctor_1048_ea17(control: &mut Control, button: &mut Button) {
    sbutton_ctor_1008_e799(control, button);
}

/// The original's `SButton_ctor_1050_8a75`: module 1050's copy of [`sbutton_ctor_1008_e799`].
pub fn sbutton_ctor_1050_8a75(control: &mut Control, button: &mut Button) {
    sbutton_ctor_1008_e799(control, button);
}

/// The original's `SButton_ctor_1068_da80`: module 1068's copy of [`sbutton_ctor_1008_e799`].
pub fn sbutton_ctor_1068_da80(control: &mut Control, button: &mut Button) {
    sbutton_ctor_1008_e799(control, button);
}

/// The original's `SButton_dtor_1030_ee2d`: module 1030's copy of [`sbutton_dtor_1008_e9d0`].
pub fn sbutton_dtor_1030_ee2d(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    sbutton_dtor_1008_e9d0(system, controls, window, control);
}

/// The original's `SButton_dtor_1040_ad2b`: module 1040's copy of [`sbutton_dtor_1008_e9d0`].
pub fn sbutton_dtor_1040_ad2b(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    sbutton_dtor_1008_e9d0(system, controls, window, control);
}

/// The original's `SButton_dtor_1048_eaee`: module 1048's copy of [`sbutton_dtor_1008_e9d0`].
pub fn sbutton_dtor_1048_eaee(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    sbutton_dtor_1008_e9d0(system, controls, window, control);
}

/// The original's `SButton_dtor_1050_81cd`: module 1050's copy of [`sbutton_dtor_1008_e9d0`].
pub fn sbutton_dtor_1050_81cd(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    sbutton_dtor_1008_e9d0(system, controls, window, control);
}

/// The original's `SButton_dtor_1058_bbb9`: module 1058's copy of [`sbutton_dtor_1008_e9d0`].
pub fn sbutton_dtor_1058_bbb9(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    sbutton_dtor_1008_e9d0(system, controls, window, control);
}

/// The original's `SButton_dtor_1068_d9c9`: module 1068's copy of [`sbutton_dtor_1008_e9d0`].
pub fn sbutton_dtor_1068_d9c9(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    sbutton_dtor_1008_e9d0(system, controls, window, control);
}

/// The original's `SEditBox_ctor_1068_e070`: module 1068's copy of [`sedit_box_ctor_1050_89e7`].
pub fn sedit_box_ctor_1068_e070(control: &mut Control, edit_box: &mut EditBox) {
    sedit_box_ctor_1050_89e7(control, edit_box);
}

/// The original's `SEditBox_dtor_1068_e0de`: module 1068's copy of [`sedit_box_dtor_1050_8171`].
pub fn sedit_box_dtor_1068_e0de(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    sedit_box_dtor_1050_8171(system, controls, window, control);
}

/// The original's `SImageButton_ctor_1048_e9a9`: module 1048's copy of [`simage_button_ctor_1008_e6e9`].
pub fn simage_button_ctor_1048_e9a9(control: &mut Control, button: &mut ImageButton) {
    simage_button_ctor_1008_e6e9(control, button);
}

/// The original's `SImageButton_dtor_1048_ea6a`: module 1048's copy of [`simage_button_dtor_1008_e8ee`].
pub fn simage_button_dtor_1048_ea6a(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
    button: &mut ImageButton,
) {
    simage_button_dtor_1008_e8ee(host, controls, window, control, button);
}

/// The original's `SRadioSet_ctor_1068_ddbe`: module 1068's copy of [`sradio_set_ctor_1050_87d1`].
pub fn sradio_set_ctor_1068_ddbe(control: &mut Control, radio_set: &mut RadioSet) {
    sradio_set_ctor_1050_87d1(control, radio_set);
}

/// The original's `SRegion_ctor_1050_8908`: module 1050's copy of [`sregion_ctor_1008_e757`].
pub fn sregion_ctor_1050_8908(control: &mut Control) {
    sregion_ctor_1008_e757(control);
}

/// The original's `SRegion_dtor_1050_8285`: module 1050's copy of [`sregion_dtor_1008_ea2c`].
pub fn sregion_dtor_1050_8285(
    system: &mut impl WindowSystem,
    controls: &mut Controls,
    window: &mut DialogWindow,
    control: FarPointer,
) {
    sregion_dtor_1008_ea2c(system, controls, window, control);
}
