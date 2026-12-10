//! The highlight on a popup's current picture: taking it off.

use crate::control::Control;
use crate::heap::Heap;
use crate::host::{Drawing, WindowSystem};
use crate::popup::Popup;
use crate::popup_lists::{PICTURE_AREA, PICTURE_NEXT, PICTURE_PREVIOUS};
use crate::screen_area::Rect;
use crate::window_system::msshow_control_1050_8459;

/// How far the highlight reaches past a picture's area on every side.
const HIGHLIGHT_WIDTH: i16 = 1;

fn current_picture(popup: &Popup, routine: &str) -> usize {
    popup
        .current_picture
        .unwrap_or_else(|| panic!("{routine} is given a popup with no current picture"))
}

fn picture_area(arena: &Heap, picture: usize, reader: &str) -> Rect {
    let edge = |index: usize| arena.number_at(picture + PICTURE_AREA + 2 * index, reader);
    Rect {
        left: edge(0),
        top: edge(1),
        right: edge(2),
        bottom: edge(3),
    }
}

fn grown_by(area: &Rect, reach: i16) -> Rect {
    Rect {
        left: area.left.wrapping_sub(reach),
        top: area.top.wrapping_sub(reach),
        right: area.right.wrapping_add(reach),
        bottom: area.bottom.wrapping_add(reach),
    }
}

fn moved_to_origin(area: &Rect) -> Rect {
    Rect {
        left: 0,
        top: 0,
        right: area.right.wrapping_sub(area.left),
        bottom: area.bottom.wrapping_sub(area.top),
    }
}

fn has_link(arena: &Heap, link: usize, reader: &str) -> bool {
    arena.place_at(link, reader).is_some()
}

/// The region of the picture at `position`, counted from 1.
fn region_at(popup: &Popup, position: i16, routine: &str) -> Control {
    usize::try_from(position.wrapping_sub(1))
        .ok()
        .and_then(|index| popup.regions.get(index))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "{routine} shows the region of picture {position} of {}",
                popup.regions.len()
            )
        })
}

/// The original's `RedrawSpriteSquare`: takes the highlight off the current picture by
/// copying back what the popup drew there, then shows again the region of the picture the
/// popup's answer counts, and those of the pictures before and after the current one
/// where there are such pictures.
pub fn redraw_sprite_square(popup: &Popup, system: &mut (impl Drawing + WindowSystem)) {
    const ROUTINE: &str = "RedrawSpriteSquare";

    let picture = current_picture(popup, ROUTINE);
    let highlighted = grown_by(
        &picture_area(&popup.arena, picture, ROUTINE),
        HIGHLIGHT_WIDTH,
    );
    system.copy_to_port(
        &popup.drawn,
        &popup.window,
        &moved_to_origin(&highlighted),
        &highlighted,
    );
    let position = popup.result;
    msshow_control_1050_8459(system, &region_at(popup, position, ROUTINE));
    let has_previous = has_link(&popup.arena, picture + PICTURE_PREVIOUS, ROUTINE);
    if position > 1 && has_previous {
        msshow_control_1050_8459(system, &region_at(popup, position.wrapping_sub(1), ROUTINE));
    }
    if has_link(&popup.arena, picture + PICTURE_NEXT, ROUTINE) {
        msshow_control_1050_8459(system, &region_at(popup, position.wrapping_add(1), ROUTINE));
    }
}
