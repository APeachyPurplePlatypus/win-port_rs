//! Setting up a window's regions, check boxes, edit boxes and list boxes.

use crate::control::{CheckBox, EditBox, ImageButton, ImageButtonLook, ListBox, RadioSet, Region};
use crate::control_chain::{
    dlg_control_init_1010_edf9, dlg_control_init_1040_b207, dlg_control_init_1048_e633,
    dlg_control_init_1050_9418, dlg_control_init_1058_c3f6, dlg_control_init_1060_6b92,
    dlg_control_init_1060_aa64, ControlSetup, Controls,
};
use crate::drawing::{
    port_height_1010_ebed, port_height_1040_abc7, port_height_1048_d86c, port_height_1058_bd14,
    port_height_1060_65e3, port_width_1010_ebd4, port_width_1040_abae, port_width_1048_d853,
    port_width_1058_bcfb, port_width_1060_65ca, Port,
};
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::port_setup::{
    grport_init_wh_1010_ee8c, grport_init_wh_1040_b0c8, grport_init_wh_1048_e613,
    grport_init_wh_1058_c064, grport_init_wh_1060_65fc,
};
use crate::screen_area::Rect;
use crate::window_object::{
    get_ctable_1010_ee6f, get_ctable_1040_b1ea, get_ctable_1048_e5f6, get_ctable_1058_c3d9,
    get_ctable_1060_6b75, DialogWindow,
};
use crate::window_ref::{Screen, WindowRef};

pub const REGION_KIND: i16 = 1;
pub const CHECK_BOX_KIND: i16 = 2;
pub const RADIO_SET_KIND: i16 = 3;
pub const EDIT_BOX_KIND: i16 = 4;
pub const IMAGE_BUTTON_KIND: i16 = 6;
pub const LIST_BOX_KIND: i16 = 7;
/// How much wider and higher than its picture a picture button is.
const IMAGE_BUTTON_MARGIN: i16 = 2;
const SHOWN: i16 = 1;
const ENABLED: i16 = 1;
const NOT_CHECKED: i16 = 0;
const FIRST_ITEM: i16 = 0;
const EDIT_BOX_STYLE: u32 = 1;
/// How high an edit box of one line is.
const ONE_LINE_EDIT_BOX_HEIGHT: i16 = 30;

/// Where a control is set up: the window it joins, and where the original keeps that
/// window and the control.
pub struct ControlPlace<'a> {
    pub window: &'a mut DialogWindow,
    pub window_address: WindowRef,
    pub address: FarPointer,
}

type ControlSetter = fn(&mut Controls, FarPointer, &mut DialogWindow, &ControlSetup);

fn set_up_as(
    set_up_control: ControlSetter,
    controls: &mut Controls,
    place: &mut ControlPlace,
    kind: i16,
    id: i16,
    area: &Rect,
) {
    let setup = ControlSetup {
        window: place.window_address,
        kind,
        id,
        area: *area,
    };
    set_up_control(controls, place.address, place.window, &setup);
}

fn keep_handle(controls: &mut Controls, address: FarPointer, handle: u16) {
    let mut control = *controls
        .get(address)
        .expect("the control was set up just now");
    control.system_window = handle as i16;
    controls.keep_at(address, control);
}

fn set_up_region(
    set_up_control: ControlSetter,
    controls: &mut Controls,
    host: &mut impl SystemControls,
    mut place: ControlPlace,
    region: &mut Region,
    id: i16,
    area: &Rect,
) {
    set_up_as(set_up_control, controls, &mut place, REGION_KIND, id, area);
    *region = Region {
        on_enter: Handler::NONE,
        on_leave: Handler::NONE,
        on_click: Handler::NONE,
        on_press: Handler::NONE,
        on_double_click: Handler::NONE,
    };
    let handle = host.init_region(area, place.address);
    keep_handle(controls, place.address, handle);
}

/// The original's `sregion_init_1010_e8bc`: sets a region that takes clicks up as a control at the
/// end of its window's chain, without routines to call, and has the system make it.
pub fn sregion_init_1010_e8bc(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ControlPlace,
    region: &mut Region,
    id: i16,
    area: &Rect,
) {
    set_up_region(
        dlg_control_init_1010_edf9,
        controls,
        host,
        place,
        region,
        id,
        area,
    );
}

/// The original's `sregion_init_1048_dfb0`: sets a region that takes clicks up as a control at the
/// end of its window's chain, without routines to call, and has the system make it.
pub fn sregion_init_1048_dfb0(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ControlPlace,
    region: &mut Region,
    id: i16,
    area: &Rect,
) {
    set_up_region(
        dlg_control_init_1048_e633,
        controls,
        host,
        place,
        region,
        id,
        area,
    );
}

/// The original's `sregion_init_1050_894a`: sets a region that takes clicks up as a control at the
/// end of its window's chain, without routines to call, and has the system make it.
pub fn sregion_init_1050_894a(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    place: ControlPlace,
    region: &mut Region,
    id: i16,
    area: &Rect,
) {
    set_up_region(
        dlg_control_init_1050_9418,
        controls,
        host,
        place,
        region,
        id,
        area,
    );
}

/// The original's `checkbox_init`: sets a check box up as a control at the end of its
/// window's chain, over the area its text takes from `x` and `y` on, without a routine
/// to call, enabled and not checked, and has the system make it.
#[allow(clippy::too_many_arguments)]
pub fn checkbox_init(
    controls: &mut Controls,
    host: &mut (impl SystemControls + WindowSystem),
    mut place: ControlPlace,
    check_box: &mut CheckBox,
    id: i16,
    x: i16,
    y: i16,
    text: &[u8],
) {
    let area = host.text_row_area(text, x, y);
    set_up_as(
        dlg_control_init_1050_9418,
        controls,
        &mut place,
        CHECK_BOX_KIND,
        id,
        &area,
    );
    check_box.on_change = Handler::NONE;
    check_box.enabled = ENABLED;
    check_box.checked = NOT_CHECKED;
    let handle = host.init_check_box(&area, place.address, text, SHOWN);
    keep_handle(controls, place.address, handle);
}

#[allow(clippy::too_many_arguments)]
fn set_up_edit_box(
    controls: &mut Controls,
    host: &mut (impl SystemControls + WindowSystem),
    mut place: ControlPlace,
    id: i16,
    area: &Rect,
    text: &[u8],
    shown: i16,
) {
    set_up_as(
        dlg_control_init_1060_aa64,
        controls,
        &mut place,
        EDIT_BOX_KIND,
        id,
        area,
    );
    let handle = host.init_edit_box(area, place.address, EDIT_BOX_STYLE, shown);
    keep_handle(controls, place.address, handle);
    host.set_control_text(handle as i16, text);
}

/// The original's `edit_box_init_1060_a95b`: sets an edit box up as a control at the end
/// of its window's chain, has the system make it, and gives it its text.
pub fn edit_box_init_1060_a95b(
    controls: &mut Controls,
    host: &mut (impl SystemControls + WindowSystem),
    place: ControlPlace,
    id: i16,
    area: &Rect,
    text: &[u8],
) {
    set_up_edit_box(controls, host, place, id, area, text, SHOWN);
}

/// The original's `edit_box_init_1060_a9bc`: as [`edit_box_init_1060_a95b`], with the
/// number the system is given for whether to show the box passed in. The original calls
/// that number a style.
#[allow(clippy::too_many_arguments)]
pub fn edit_box_init_1060_a9bc(
    controls: &mut Controls,
    host: &mut (impl SystemControls + WindowSystem),
    place: ControlPlace,
    id: i16,
    area: &Rect,
    text: &[u8],
    shown: i16,
) {
    set_up_edit_box(controls, host, place, id, area, text, shown);
}

/// The original's `SEditBox_Init`: sets an edit box of one line up, `width` wide from
/// `x` and `y` on, without a routine to call when its text changes, as
/// [`edit_box_init_1060_a95b`] does.
#[allow(clippy::too_many_arguments)]
pub fn sedit_box_init(
    controls: &mut Controls,
    host: &mut (impl SystemControls + WindowSystem),
    place: ControlPlace,
    edit_box: &mut EditBox,
    id: i16,
    x: i16,
    y: i16,
    width: i16,
    text: &[u8],
) {
    edit_box.on_change = Handler::NONE;
    let area = one_line_edit_box_area(x, y, width);
    edit_box_init_1060_a95b(controls, host, place, id, &area, text);
}

/// The original's `edit_box_create`: as [`sedit_box_init`], with the number the system is
/// given for whether to show the box passed in, as [`edit_box_init_1060_a9bc`] takes it.
#[allow(clippy::too_many_arguments)]
pub fn edit_box_create(
    controls: &mut Controls,
    host: &mut (impl SystemControls + WindowSystem),
    place: ControlPlace,
    edit_box: &mut EditBox,
    id: i16,
    (x, y): (i16, i16),
    width: i16,
    text: &[u8],
    shown: i16,
) {
    edit_box.on_change = Handler::NONE;
    let area = one_line_edit_box_area(x, y, width);
    edit_box_init_1060_a9bc(controls, host, place, id, &area, text, shown);
}

fn one_line_edit_box_area(x: i16, y: i16, width: i16) -> Rect {
    Rect {
        left: x,
        top: y,
        right: x.wrapping_add(width),
        bottom: y.wrapping_add(ONE_LINE_EDIT_BOX_HEIGHT),
    }
}

/// The original's `radioset_init`: sets a set of buttons of which one is picked up as a
/// control at the end of its window's chain, without routines to call and with the first
/// picked, and has the system make a button for each of `names` in `columns` columns.
#[allow(clippy::too_many_arguments)]
pub fn radioset_init(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    mut place: ControlPlace,
    radios: &mut RadioSet,
    id: i16,
    area: &Rect,
    columns: i16,
    names: &[&[u8]],
) {
    set_up_as(
        dlg_control_init_1050_9418,
        controls,
        &mut place,
        RADIO_SET_KIND,
        id,
        area,
    );
    radios.on_change = Handler::NONE;
    radios.on_double_click = Handler::NONE;
    radios.on_right_button_down = Handler::NONE;
    radios.count = names.len() as i16;
    radios.columns = columns;
    radios.current_item = FIRST_ITEM;
    radios.items_handle = host.build_radio_buttons(
        &mut radios.count,
        area,
        columns,
        place.address,
        names,
        SHOWN,
    );
    radios.items = host.lock_memory(radios.items_handle);
}

/// The original's `listbox_init`: sets a list box up as a control at the end of its
/// window's chain, has the system make it, and notes that it holds no lines.
pub fn listbox_init(
    controls: &mut Controls,
    host: &mut impl SystemControls,
    mut place: ControlPlace,
    list_box: &mut ListBox,
    id: i16,
    area: &Rect,
) {
    set_up_as(
        dlg_control_init_1050_9418,
        controls,
        &mut place,
        LIST_BOX_KIND,
        id,
        area,
    );
    let handle = host.init_list_box(area, place.address, SHOWN);
    keep_handle(controls, place.address, handle);
    list_box.count = 0;
}

/// The copies one module of the original has of the routines a picture button is set up
/// with.
struct ModuleCopies<Host> {
    colors_of: fn(&Screen) -> FarPointer,
    width_of: fn(&Port) -> i16,
    height_of: fn(&Port) -> i16,
    leave_without_surface: fn(&mut Host, &mut Port),
    set_up_control: ControlSetter,
}

#[allow(clippy::too_many_arguments)]
fn set_up_image_button<Host: SystemControls + Drawing>(
    copies: ModuleCopies<Host>,
    controls: &mut Controls,
    host: &mut Host,
    mut place: ControlPlace,
    screen: &Screen,
    button: &mut ImageButton,
    id: i16,
    look: &ImageButtonLook,
) {
    button.remakes_faces = false;
    button.colors = (copies.colors_of)(screen);

    let mut pressed_picture = Port::default();
    host.load_picture(
        &mut pressed_picture,
        look.pressed_picture,
        look.first_color,
        look.color_count,
        button.colors,
    );
    let area = Rect {
        left: look.x,
        top: look.y,
        right: (copies.width_of)(&pressed_picture)
            .wrapping_add(look.x)
            .wrapping_add(IMAGE_BUTTON_MARGIN),
        bottom: (copies.height_of)(&pressed_picture)
            .wrapping_add(look.y)
            .wrapping_add(IMAGE_BUTTON_MARGIN),
    };
    (copies.leave_without_surface)(host, &mut pressed_picture);

    set_up_as(
        copies.set_up_control,
        controls,
        &mut place,
        IMAGE_BUTTON_KIND,
        id,
        &area,
    );
    button.on_click = Handler::NONE;
    button.on_right_click = Handler::NONE;
    let handle = host.init_image_button(place.address, look, SHOWN);
    keep_handle(controls, place.address, handle);
    host.dispose_port(&mut pressed_picture);
}

/// The original's `image_button_init_1010_e976`: sets a button that shows pictures up as a
/// control at the end of its window's chain, as large as its pressed picture and a
/// margin, with the window's colours and without routines to call, and has the system
/// make it.
#[allow(clippy::too_many_arguments)]
pub fn image_button_init_1010_e976(
    controls: &mut Controls,
    host: &mut (impl SystemControls + Drawing),
    place: ControlPlace,
    screen: &Screen,
    button: &mut ImageButton,
    id: i16,
    look: &ImageButtonLook,
) {
    let copies = ModuleCopies {
        colors_of: get_ctable_1010_ee6f,
        width_of: port_width_1010_ebd4,
        height_of: port_height_1010_ebed,
        leave_without_surface: grport_init_wh_1010_ee8c,
        set_up_control: dlg_control_init_1010_edf9,
    };
    set_up_image_button(copies, controls, host, place, screen, button, id, look);
}

/// The original's `image_button_init_1040_ada4`: sets a button that shows pictures up as a
/// control at the end of its window's chain, as large as its pressed picture and a
/// margin, with the window's colours and without routines to call, and has the system
/// make it.
#[allow(clippy::too_many_arguments)]
pub fn image_button_init_1040_ada4(
    controls: &mut Controls,
    host: &mut (impl SystemControls + Drawing),
    place: ControlPlace,
    screen: &Screen,
    button: &mut ImageButton,
    id: i16,
    look: &ImageButtonLook,
) {
    let copies = ModuleCopies {
        colors_of: get_ctable_1040_b1ea,
        width_of: port_width_1040_abae,
        height_of: port_height_1040_abc7,
        leave_without_surface: grport_init_wh_1040_b0c8,
        set_up_control: dlg_control_init_1040_b207,
    };
    set_up_image_button(copies, controls, host, place, screen, button, id, look);
}

/// The original's `image_button_init_1048_d532`: sets a button that shows pictures up as a
/// control at the end of its window's chain, as large as its pressed picture and a
/// margin, with the window's colours and without routines to call, and has the system
/// make it.
#[allow(clippy::too_many_arguments)]
pub fn image_button_init_1048_d532(
    controls: &mut Controls,
    host: &mut (impl SystemControls + Drawing),
    place: ControlPlace,
    screen: &Screen,
    button: &mut ImageButton,
    id: i16,
    look: &ImageButtonLook,
) {
    let copies = ModuleCopies {
        colors_of: get_ctable_1048_e5f6,
        width_of: port_width_1048_d853,
        height_of: port_height_1048_d86c,
        leave_without_surface: grport_init_wh_1048_e613,
        set_up_control: dlg_control_init_1048_e633,
    };
    set_up_image_button(copies, controls, host, place, screen, button, id, look);
}

/// The original's `image_button_init_1058_ba40`: sets a button that shows pictures up as a
/// control at the end of its window's chain, as large as its pressed picture and a
/// margin, with the window's colours and without routines to call, and has the system
/// make it.
#[allow(clippy::too_many_arguments)]
pub fn image_button_init_1058_ba40(
    controls: &mut Controls,
    host: &mut (impl SystemControls + Drawing),
    place: ControlPlace,
    screen: &Screen,
    button: &mut ImageButton,
    id: i16,
    look: &ImageButtonLook,
) {
    let copies = ModuleCopies {
        colors_of: get_ctable_1058_c3d9,
        width_of: port_width_1058_bcfb,
        height_of: port_height_1058_bd14,
        leave_without_surface: grport_init_wh_1058_c064,
        set_up_control: dlg_control_init_1058_c3f6,
    };
    set_up_image_button(copies, controls, host, place, screen, button, id, look);
}

/// The original's `image_button_init_1060_645c`: sets a button that shows pictures up as a
/// control at the end of its window's chain, as large as its pressed picture and a
/// margin, with the window's colours and without routines to call, and has the system
/// make it.
#[allow(clippy::too_many_arguments)]
pub fn image_button_init_1060_645c(
    controls: &mut Controls,
    host: &mut (impl SystemControls + Drawing),
    place: ControlPlace,
    screen: &Screen,
    button: &mut ImageButton,
    id: i16,
    look: &ImageButtonLook,
) {
    let copies = ModuleCopies {
        colors_of: get_ctable_1060_6b75,
        width_of: port_width_1060_65ca,
        height_of: port_height_1060_65e3,
        leave_without_surface: grport_init_wh_1060_65fc,
        set_up_control: dlg_control_init_1060_6b92,
    };
    set_up_image_button(copies, controls, host, place, screen, button, id, look);
}
