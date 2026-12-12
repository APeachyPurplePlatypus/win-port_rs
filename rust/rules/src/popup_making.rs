//! Making a popup, with a block for its texts and lists and a port for what it saves, and
//! starting one afresh.

use crate::control_chain::Controls;
use crate::control_look::ControlLook;
use crate::drawing::{Font, Sprite};
use crate::game::Game;
use crate::heap::heap_create;
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::popup::{popup_set_font, popup_set_height, popup_set_width, Popup};
use crate::popup_clearing::popup_clear;
use crate::popup_closing::{popup_close, LEAVES_WINDOW_FLAG};
use crate::popup_drawing::DRAWN_FLAG;
use crate::popup_lists::{popup_set_heap, POPUP_HEAP_KIND};
use crate::port_making::grport_ctor;
use crate::screen_area::{rect_height_1050_832b, rect_width_1050_830c, Rect};
use crate::window_ref::WindowRef;

/// The size of the port a popup keeps parts of its window in, until it is shown.
const SAVED_PORT_SIZE: i16 = 0x28;
/// How wide a popup is when it is not given an area to be shown in.
const WIDTH_WITHOUT_AN_AREA: i16 = 0x1b8;
/// The flags of a popup started with none: shown in a window of its own, as a plain popup.
const NO_FLAGS: i16 = 0;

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

/// Where a popup is to be shown: the window it draws in, where it is given one rather than
/// making its own, and the area it is given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopupPlace {
    pub window: Option<WindowRef>,
    pub area: Option<Rect>,
}

/// The original's `Popup_init`: starts a popup afresh, closing and emptying it first where it
/// has been drawn, places it where it is given, sizes it for the area it is given, or makes it
/// the usual width without one, and gives it `kind` as its flags and the game's popup font.
/// The original also keeps the port it is given, which nothing reads.
pub fn popup_init(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    popup: &mut Popup,
    place: PopupPlace,
    kind: i16,
    popup_font: Font,
) {
    if popup.flags & DRAWN_FLAG != 0 {
        popup_close(game, host, controls, popup);
        popup_set_heap(popup, popup.arena.size);
        popup_clear(host, popup, popup_font, &game.control_look);
    }
    popup.window_object = place.window;
    popup.result = 0;
    match place.area {
        Some(area) => {
            popup.origin_left = area.left;
            popup.origin_top = area.top;
            popup_set_width(popup, rect_width_1050_830c(&area));
            popup_set_height(popup, rect_height_1050_832b(&area));
        }
        None => popup_set_width(popup, WIDTH_WITHOUT_AN_AREA),
    }
    popup.flags = kind;
    popup_set_font(host, popup, game.control_look.popup_font, popup_font);
    if place.window.is_some() {
        popup.flags |= LEAVES_WINDOW_FLAG;
    }
}

/// The original's `popup_setup_plain_1008_ce18`: starts a popup afresh in a window of its own, placed where it is
/// shown, with no flags.
pub fn popup_setup_plain_1008_ce18(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    popup: &mut Popup,
    popup_font: Font,
) {
    popup_init(
        game,
        host,
        controls,
        popup,
        PopupPlace::default(),
        NO_FLAGS,
        popup_font,
    );
}

/// The original's `popup_setup_plain_1048_e387`: starts a popup afresh in a window of its own, placed where it is
/// shown, with no flags.
pub fn popup_setup_plain_1048_e387(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    popup: &mut Popup,
    popup_font: Font,
) {
    popup_init(
        game,
        host,
        controls,
        popup,
        PopupPlace::default(),
        NO_FLAGS,
        popup_font,
    );
}
