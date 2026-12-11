//! The bytes of the original's dialog controls, as the checks build and read them.

use crate::drawing_ports::{filled_port, port_bytes};
use colonization_rules::control::{Button, Control, ImageButton, ScrollBar};
use colonization_rules::event_table::Handler;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::WindowRef;

/// A control every byte of which is `byte`.
pub fn filled_control(byte: u8) -> Control {
    let word = i16::from_le_bytes([byte; 2]);
    let long = u32::from_le_bytes([byte; 4]);
    Control {
        kind: word,
        id: word,
        window: WindowRef(long),
        area: Rect {
            left: word,
            top: word,
            right: word,
            bottom: word,
        },
        system_window: word,
        next: FarPointer(long),
        initial_focus: byte as i8,
        hotkey: byte as i8,
        hotkey_position: word,
    }
}

/// The control's fields in the order and at the widths of the original's class.
pub fn control_bytes(control: &Control) -> Vec<u8> {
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

/// A push button's own fields every byte of which is `byte`.
pub fn filled_button(byte: u8) -> Button {
    let word = i16::from_le_bytes([byte; 2]);
    Button {
        system_window: word,
        enabled: word,
        action: Handler(u32::from_le_bytes([byte; 4])),
        color: word,
    }
}

/// A push button's fields in the order and at the widths of the original's class.
pub fn button_bytes(control: &Control, button: &Button) -> Vec<u8> {
    let mut bytes = control_bytes(control);
    bytes.extend(button.enabled.to_le_bytes());
    bytes.extend(button.action.0.to_le_bytes());
    bytes.extend(button.color.to_le_bytes());
    bytes
}

/// A scroll bar's own fields every byte of which is `byte`.
pub fn filled_scroll_bar(byte: u8) -> ScrollBar {
    let word = i16::from_le_bytes([byte; 2]);
    let long = u32::from_le_bytes([byte; 4]);
    ScrollBar {
        on_change: Handler(long),
        on_track: Handler(long),
        page: word,
        unread_flag: word,
        place: word,
    }
}

/// A scroll bar's fields in the order and at the widths of the original's class.
pub fn scroll_bar_bytes(control: &Control, scroll_bar: &ScrollBar) -> Vec<u8> {
    let mut bytes = control_bytes(control);
    bytes.extend(scroll_bar.on_change.0.to_le_bytes());
    bytes.extend(scroll_bar.on_track.0.to_le_bytes());
    for word in [scroll_bar.page, scroll_bar.unread_flag, scroll_bar.place] {
        bytes.extend(word.to_le_bytes());
    }
    bytes
}

/// An image button's own fields every byte of which is `byte`.
pub fn filled_image_button(byte: u8) -> ImageButton {
    let long = u32::from_le_bytes([byte; 4]);
    ImageButton {
        on_click: Handler(long),
        on_right_click: Handler(long),
        released_face: filled_port(byte),
        pressed_face: filled_port(byte),
        colors: FarPointer(long),
        remakes_faces: true,
    }
}

/// An image button's fields in the order and at the widths of the original's class, each
/// picture without the pointer to its class's routines, and `padding_byte` as its last.
pub fn image_button_bytes(control: &Control, button: &ImageButton, padding_byte: u8) -> Vec<u8> {
    let mut bytes = control_bytes(control);
    bytes.extend(button.on_click.0.to_le_bytes());
    bytes.extend(button.on_right_click.0.to_le_bytes());
    bytes.extend(port_bytes(&button.released_face));
    bytes.extend(port_bytes(&button.pressed_face));
    bytes.extend(button.colors.0.to_le_bytes());
    bytes.push(u8::from(button.remakes_faces));
    bytes.push(padding_byte);
    bytes
}
