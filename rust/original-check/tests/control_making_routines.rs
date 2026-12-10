//! Checks the constructors of the dialog controls against the original routines
//! (`oracle/groups/control_making.c`).
//!
//! Each control is made in memory every byte of which held the same byte before, and the
//! control's bytes afterwards are compared, those the port keeps and those it leaves alone.

use colonization_rules::control::{
    Button, CheckBox, Control, EditBox, ImageButton, ListBox, RadioSet, Region, ScrollBar,
};
use colonization_rules::control_copies::*;
use colonization_rules::control_making::*;
use colonization_rules::event_table::Handler;
use colonization_rules::far_pointer::FarPointer;
use original_check::assert_matches_original;
use original_check::controls::{control_bytes, filled_control, image_button_bytes};
use original_check::drawing_ports::filled_port;

/// Nought, all ones and between.
const BYTES_BEFORE: [u8; 5] = [0, 1, 0x5a, 0x80, 0xff];

/// The numbers of each width a control holds when every byte of it is the same.
#[derive(Clone, Copy)]
struct Filled {
    byte: u8,
    word: i16,
    long: u32,
}

impl Filled {
    fn with(byte: u8) -> Filled {
        Filled {
            byte,
            word: i16::from_le_bytes([byte; 2]),
            long: u32::from_le_bytes([byte; 4]),
        }
    }
}

/// Makes a control of one kind, every byte of which held each of `BYTES_BEFORE`, and gives
/// its bytes afterwards.
fn assert_control_matches(routine: &str, made_bytes: impl Fn(Filled) -> Vec<u8>) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for byte in BYTES_BEFORE {
        oracle_input.push(byte);
        ported_results.extend(made_bytes(Filled::with(byte)));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn dlg_control_ctor_1008_ec05_matches_the_original() {
    for (routine, make) in [
        (
            "DlgControl_ctor_1008_ec05",
            dlg_control_ctor_1008_ec05 as fn(&mut Control),
        ),
        ("DlgControl_ctor_1030_f013", dlg_control_ctor_1030_f013),
        ("DlgControl_ctor_1040_b0e8", dlg_control_ctor_1040_b0e8),
        ("DlgControl_ctor_1048_ed24", dlg_control_ctor_1048_ed24),
        ("DlgControl_ctor_1050_9389", dlg_control_ctor_1050_9389),
        ("DlgControl_ctor_1058_c632", dlg_control_ctor_1058_c632),
        ("DlgControl_ctor_1068_e3e9", dlg_control_ctor_1068_e3e9),
    ] {
        assert_control_matches(routine, |filled| {
            let mut control = filled_control(filled.byte);
            make(&mut control);
            control_bytes(&control)
        });
    }
}

#[test]
fn sbutton_ctor_1008_e799_matches_the_original() {
    for (routine, make) in [
        (
            "SButton_ctor_1008_e799",
            sbutton_ctor_1008_e799 as fn(&mut Control, &mut Button),
        ),
        ("SButton_ctor", sbutton_ctor),
        ("SButton_ctor_1030_edda", sbutton_ctor_1030_edda),
        ("SButton_ctor_1040_acd8", sbutton_ctor_1040_acd8),
        ("SButton_ctor_1048_ea17", sbutton_ctor_1048_ea17),
        ("SButton_ctor_1050_8a75", sbutton_ctor_1050_8a75),
        ("SButton_ctor_1068_da80", sbutton_ctor_1068_da80),
    ] {
        assert_control_matches(routine, |filled| {
            let mut control = filled_control(filled.byte);
            let mut button = Button {
                system_window: filled.word,
                enabled: filled.word,
                action: Handler(filled.long),
                color: filled.word,
            };
            make(&mut control, &mut button);
            assert_eq!(button.system_window, control.system_window);
            let mut bytes = control_bytes(&control);
            bytes.extend(button.enabled.to_le_bytes());
            bytes.extend(button.action.0.to_le_bytes());
            bytes.extend(button.color.to_le_bytes());
            bytes
        });
    }
}

#[test]
fn scheck_box_ctor_matches_the_original() {
    assert_control_matches("SCheckBox_ctor", |filled| {
        let mut control = filled_control(filled.byte);
        let check_box = CheckBox {
            on_change: Handler(filled.long),
            checked: filled.word,
            enabled: filled.word,
        };
        scheck_box_ctor(&mut control);
        let mut bytes = control_bytes(&control);
        bytes.extend(check_box.on_change.0.to_le_bytes());
        bytes.extend(check_box.checked.to_le_bytes());
        bytes.extend(check_box.enabled.to_le_bytes());
        bytes
    });
}

#[test]
fn sedit_box_ctor_1050_89e7_matches_the_original() {
    for (routine, make) in [
        (
            "SEditBox_ctor_1050_89e7",
            sedit_box_ctor_1050_89e7 as fn(&mut Control, &mut EditBox),
        ),
        ("SEditBox_ctor_1068_e070", sedit_box_ctor_1068_e070),
    ] {
        assert_control_matches(routine, |filled| {
            let mut control = filled_control(filled.byte);
            let mut edit_box = EditBox {
                on_change: Handler(filled.long),
                key_filter: Handler(filled.long),
                multiline: filled.byte as i8,
                unread_long: filled.long as i32,
            };
            make(&mut control, &mut edit_box);
            let padding_byte = filled.byte;
            let mut bytes = control_bytes(&control);
            bytes.extend(edit_box.on_change.0.to_le_bytes());
            bytes.extend(edit_box.key_filter.0.to_le_bytes());
            bytes.push(edit_box.multiline as u8);
            bytes.push(padding_byte);
            bytes.extend(edit_box.unread_long.to_le_bytes());
            bytes
        });
    }
}

#[test]
fn slist_box_ctor_matches_the_original() {
    assert_control_matches("SListBox_ctor", |filled| {
        let mut control = filled_control(filled.byte);
        let mut list_box = ListBox {
            count: filled.word,
            unread_long: filled.long as i32,
        };
        slist_box_ctor(&mut control, &mut list_box);
        let mut bytes = control_bytes(&control);
        bytes.extend(list_box.count.to_le_bytes());
        bytes.extend(list_box.unread_long.to_le_bytes());
        bytes
    });
}

#[test]
fn sradio_set_ctor_1050_87d1_matches_the_original() {
    for (routine, make) in [
        (
            "SRadioSet_ctor_1050_87d1",
            sradio_set_ctor_1050_87d1 as fn(&mut Control, &mut RadioSet),
        ),
        ("SRadioSet_ctor_1068_ddbe", sradio_set_ctor_1068_ddbe),
    ] {
        assert_control_matches(routine, |filled| {
            let mut control = filled_control(filled.byte);
            let mut radio_set = RadioSet {
                on_change: Handler(filled.long),
                on_double_click: Handler(filled.long),
                on_right_button_down: Handler(filled.long),
                count: filled.word,
                columns: filled.word,
                current_item: filled.word,
                items_handle: filled.word,
                items: FarPointer(filled.long),
            };
            make(&mut control, &mut radio_set);
            let mut bytes = control_bytes(&control);
            for handler in [
                radio_set.on_change,
                radio_set.on_double_click,
                radio_set.on_right_button_down,
            ] {
                bytes.extend(handler.0.to_le_bytes());
            }
            for word in [
                radio_set.count,
                radio_set.columns,
                radio_set.current_item,
                radio_set.items_handle,
            ] {
                bytes.extend(word.to_le_bytes());
            }
            bytes.extend(radio_set.items.0.to_le_bytes());
            bytes
        });
    }
}

#[test]
fn sregion_ctor_1008_e757_matches_the_original() {
    for (routine, make) in [
        (
            "SRegion_ctor_1008_e757",
            sregion_ctor_1008_e757 as fn(&mut Control),
        ),
        ("SRegion_ctor_1050_8908", sregion_ctor_1050_8908),
    ] {
        assert_control_matches(routine, |filled| {
            let mut control = filled_control(filled.byte);
            let region = Region {
                on_enter: Handler(filled.long),
                on_leave: Handler(filled.long),
                on_click: Handler(filled.long),
                on_press: Handler(filled.long),
                on_double_click: Handler(filled.long),
            };
            make(&mut control);
            let mut bytes = control_bytes(&control);
            for handler in [
                region.on_enter,
                region.on_leave,
                region.on_click,
                region.on_press,
                region.on_double_click,
            ] {
                bytes.extend(handler.0.to_le_bytes());
            }
            bytes
        });
    }
}

#[test]
fn sscroll_bar_ctor_matches_the_original() {
    assert_control_matches("SScrollBar_ctor", |filled| {
        let mut control = filled_control(filled.byte);
        let mut scroll_bar = ScrollBar {
            on_change: Handler(filled.long),
            on_track: Handler(filled.long),
            page: filled.word,
            unread_flag: filled.word,
            place: filled.word,
        };
        sscroll_bar_ctor(&mut control, &mut scroll_bar);
        let mut bytes = control_bytes(&control);
        bytes.extend(scroll_bar.on_change.0.to_le_bytes());
        bytes.extend(scroll_bar.on_track.0.to_le_bytes());
        for word in [scroll_bar.page, scroll_bar.unread_flag, scroll_bar.place] {
            bytes.extend(word.to_le_bytes());
        }
        bytes
    });
}

#[test]
fn simage_button_ctor_1008_e6e9_matches_the_original() {
    for (routine, make) in [
        (
            "SImageButton_ctor_1008_e6e9",
            simage_button_ctor_1008_e6e9 as fn(&mut Control, &mut ImageButton),
        ),
        ("SImageButton_ctor_1048_e9a9", simage_button_ctor_1048_e9a9),
    ] {
        assert_control_matches(routine, |filled| {
            let mut control = filled_control(filled.byte);
            let mut button = ImageButton {
                on_click: Handler(filled.long),
                on_right_click: Handler(filled.long),
                released_face: filled_port(filled.byte),
                pressed_face: filled_port(filled.byte),
                colors: FarPointer(filled.long),
                remakes_faces: true,
            };
            make(&mut control, &mut button);
            image_button_bytes(&control, &button, filled.byte)
        });
    }
}
