//! Where a popup draws the portrait of whoever it speaks for.

use crate::game::Game;
use crate::host::Drawing;
use crate::popup::Popup;

/// Whose portrait a popup shows when it shows none of that kind.
pub const NO_PORTRAIT: i16 = -1;
/// How far from the window's top and left a tribe's portrait is drawn.
const TRIBE_PORTRAIT_MARGIN: i16 = 10;
const TRIBE_SHOWN_AT_THE_BOX_END: i16 = 4;

/// Where a portrait goes: at the start of the box of text, at its end, or across the middle
/// of the window, always level with the box's top; or in the window's corner.
enum PortraitPlace {
    BoxStart,
    BoxEnd,
    WindowMiddle,
    Corner,
    TopAtTheBoxEnd,
}

fn figure_place(figure: i16) -> Option<PortraitPlace> {
    match figure {
        0 => Some(PortraitPlace::BoxStart),
        1 => Some(PortraitPlace::BoxEnd),
        2..=5 => Some(PortraitPlace::WindowMiddle),
        _ => None,
    }
}

fn nation_place(nation: i16) -> Option<PortraitPlace> {
    match nation {
        0 => Some(PortraitPlace::BoxEnd),
        1..=3 => Some(PortraitPlace::WindowMiddle),
        _ => None,
    }
}

fn tribe_place(tribe: i16) -> Option<PortraitPlace> {
    match tribe {
        TRIBE_SHOWN_AT_THE_BOX_END => Some(PortraitPlace::TopAtTheBoxEnd),
        0..=8 => Some(PortraitPlace::Corner),
        _ => None,
    }
}

fn place_of_portrait(game: &Game) -> Option<PortraitPlace> {
    if game.popup_figure != NO_PORTRAIT {
        figure_place(game.popup_figure)
    } else if game.popup_nation != NO_PORTRAIT {
        nation_place(game.popup_nation)
    } else if game.popup_tribe != NO_PORTRAIT {
        tribe_place(game.popup_tribe)
    } else {
        None
    }
}

fn point_of(place: PortraitPlace, popup: &Popup) -> (i16, i16) {
    let box_end = popup.box_left.wrapping_add(popup.box_width);
    match place {
        PortraitPlace::BoxStart => (popup.box_left, popup.box_top),
        PortraitPlace::BoxEnd => (box_end, popup.box_top),
        PortraitPlace::WindowMiddle => (
            popup.box_left.wrapping_add(popup.window_width >> 1),
            popup.box_top,
        ),
        PortraitPlace::Corner => (TRIBE_PORTRAIT_MARGIN, TRIBE_PORTRAIT_MARGIN),
        PortraitPlace::TopAtTheBoxEnd => (box_end, TRIBE_PORTRAIT_MARGIN),
    }
}

/// The original's `Popup_DrawDude`: draws the popup's portrait where the kind of whoever it
/// speaks for puts it. A number of a kind that has no place draws nothing, even where a
/// portrait of a later kind is asked for.
pub fn popup_draw_dude(game: &Game, popup: &Popup, host: &mut impl Drawing) {
    let Some(place) = place_of_portrait(game) else {
        return;
    };
    let (x, y) = point_of(place, popup);
    host.draw_sprite(&popup.portrait, &popup.window.port, x, y);
}
