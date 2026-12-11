//! Making a popup, with a block for its texts and lists and a port for what it saves.

use crate::control_look::ControlLook;
use crate::drawing::{Font, Sprite};
use crate::heap::heap_create;
use crate::host::{Drawing, WindowSystem};
use crate::popup::Popup;
use crate::popup_clearing::popup_clear;
use crate::popup_lists::POPUP_HEAP_KIND;
use crate::port_making::grport_ctor;

/// The size of the port a popup keeps parts of its window in, until it is shown.
const SAVED_PORT_SIZE: i16 = 0x28;

/// The original's `Popup_ctor`: a popup with no pictures and an empty port, cleared, given
/// a block of `size` bytes for its texts and lists, cleared again, and with its port
/// made anew at its starting size.
pub fn popup_ctor(
    host: &mut (impl Drawing + WindowSystem),
    popup: &mut Popup,
    size: u16,
    popup_font: Font,
    look: &ControlLook,
) {
    grport_ctor(&mut popup.saved);
    popup.portrait = Sprite::EMPTY;
    popup.tile = Sprite::EMPTY;
    popup_clear(host, popup, popup_font, look);
    heap_create(&mut popup.arena, POPUP_HEAP_KIND, size);
    popup_clear(host, popup, popup_font, look);
    host.init_port_sized(&mut popup.saved, SAVED_PORT_SIZE, SAVED_PORT_SIZE);
}
