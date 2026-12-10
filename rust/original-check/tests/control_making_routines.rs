//! Checks the constructors of the dialog controls against the original routines
//! (`oracle/groups/control_making.c`).
//!
//! Each control is made in memory every byte of which held the same byte before, and the
//! control's bytes afterwards are compared, those the port keeps and those it leaves alone.

use colonization_rules::control::{
    Button, CheckBox, Control, EditBox, ListBox, RadioSet, Region, ScrollBar,
};
use colonization_rules::control_making::*;
use colonization_rules::event_table::Handler;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::WindowRef;
use original_check::assert_matches_original;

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

fn filled_control(filled: Filled) -> Control {
    Control {
        kind: filled.word,
        id: filled.word,
        window: WindowRef(filled.long),
        area: Rect {
            left: filled.word,
            top: filled.word,
            right: filled.word,
            bottom: filled.word,
        },
        system_window: filled.word,
        next: FarPointer(filled.long),
        initial_focus: filled.byte as i8,
        hotkey: filled.byte as i8,
        hotkey_position: filled.word,
    }
}

/// The control's fields in the order and at the widths of the original's class.
fn control_bytes(control: &Control) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(control.kind.to_le_bytes());
    bytes.extend(control.id.to_le_bytes());
    bytes.extend(control.window.0.to_le_bytes());
    for edge in [
        control.area.left,
        control.area.top,
        control.area.right,
        control.area.bottom,
    ] {
        bytes.extend(edge.to_le_bytes());
    }
    bytes.extend(control.system_window.to_le_bytes());
    bytes.extend(control.next.0.to_le_bytes());
    bytes.push(control.initial_focus as u8);
    bytes.push(control.hotkey as u8);
    bytes.extend(control.hotkey_position.to_le_bytes());
    bytes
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
    assert_control_matches("DlgControl_ctor_1008_ec05", |filled| {
        let mut control = filled_control(filled);
        dlg_control_ctor_1008_ec05(&mut control);
        control_bytes(&control)
    });
}

#[test]
fn sbutton_ctor_1008_e799_matches_the_original() {
    assert_control_matches("SButton_ctor_1008_e799", |filled| {
        let mut control = filled_control(filled);
        let mut button = Button {
            system_window: filled.word,
            enabled: filled.word,
            action: Handler(filled.long),
            color: filled.word,
        };
        sbutton_ctor_1008_e799(&mut control, &mut button);
        assert_eq!(button.system_window, control.system_window);
        let mut bytes = control_bytes(&control);
        bytes.extend(button.enabled.to_le_bytes());
        bytes.extend(button.action.0.to_le_bytes());
        bytes.extend(button.color.to_le_bytes());
        bytes
    });
}

#[test]
fn scheck_box_ctor_matches_the_original() {
    assert_control_matches("SCheckBox_ctor", |filled| {
        let mut control = filled_control(filled);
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
    assert_control_matches("SEditBox_ctor_1050_89e7", |filled| {
        let mut control = filled_control(filled);
        let mut edit_box = EditBox {
            on_change: Handler(filled.long),
            key_filter: Handler(filled.long),
            multiline: filled.byte as i8,
            unread_long: filled.long as i32,
        };
        sedit_box_ctor_1050_89e7(&mut control, &mut edit_box);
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

#[test]
fn slist_box_ctor_matches_the_original() {
    assert_control_matches("SListBox_ctor", |filled| {
        let mut control = filled_control(filled);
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
    assert_control_matches("SRadioSet_ctor_1050_87d1", |filled| {
        let mut control = filled_control(filled);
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
        sradio_set_ctor_1050_87d1(&mut control, &mut radio_set);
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

#[test]
fn sregion_ctor_1008_e757_matches_the_original() {
    assert_control_matches("SRegion_ctor_1008_e757", |filled| {
        let mut control = filled_control(filled);
        let region = Region {
            on_enter: Handler(filled.long),
            on_leave: Handler(filled.long),
            on_click: Handler(filled.long),
            on_press: Handler(filled.long),
            on_double_click: Handler(filled.long),
        };
        sregion_ctor_1008_e757(&mut control);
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

#[test]
fn sscroll_bar_ctor_matches_the_original() {
    assert_control_matches("SScrollBar_ctor", |filled| {
        let mut control = filled_control(filled);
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
