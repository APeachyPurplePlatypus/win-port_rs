//! The highlight on a popup's current picture: putting it on and taking it off.

use crate::control::Control;
use crate::game::Game;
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

/// The area a picture's highlight covers: the picture's area and the outline around it.
fn highlighted_area(popup: &Popup, picture: usize, routine: &str) -> Rect {
    grown_by(
        &picture_area(&popup.arena, picture, routine),
        HIGHLIGHT_WIDTH,
    )
}

/// Shows again the region of the picture the popup's answer counts, and those of the
/// pictures before and after the current one where there are such pictures.
fn show_regions_around(
    popup: &Popup,
    system: &mut impl WindowSystem,
    picture: usize,
    routine: &str,
) {
    let position = popup.result;
    msshow_control_1050_8459(system, &region_at(popup, position, routine));
    let has_previous = has_link(&popup.arena, picture + PICTURE_PREVIOUS, routine);
    if position > 1 && has_previous {
        msshow_control_1050_8459(system, &region_at(popup, position.wrapping_sub(1), routine));
    }
    if has_link(&popup.arena, picture + PICTURE_NEXT, routine) {
        msshow_control_1050_8459(system, &region_at(popup, position.wrapping_add(1), routine));
    }
}

/// The original's `DrawSpriteSquare`: puts the highlight on the current picture, keeping
/// first what the window shows under it so that it can be taken off, then shows again the
/// regions around it.
pub fn draw_sprite_square(game: &Game, popup: &Popup, system: &mut (impl Drawing + WindowSystem)) {
    const ROUTINE: &str = "DrawSpriteSquare";

    let picture = current_picture(popup, ROUTINE);
    let highlighted = highlighted_area(popup, picture, ROUTINE);
    system.copy_to_port(
        &popup.window,
        &popup.saved,
        &highlighted,
        &moved_to_origin(&highlighted),
    );
    system.set_text_color(game.text_color);
    system.draw_rect(&popup.window, &picture_area(&popup.arena, picture, ROUTINE));
    show_regions_around(popup, system, picture, ROUTINE);
}

/// The original's `RedrawSpriteSquare`: takes the highlight off the current picture by
/// copying back what was kept from under it, then shows again the regions around it.
pub fn redraw_sprite_square(popup: &Popup, system: &mut (impl Drawing + WindowSystem)) {
    const ROUTINE: &str = "RedrawSpriteSquare";

    let picture = current_picture(popup, ROUTINE);
    let highlighted = highlighted_area(popup, picture, ROUTINE);
    system.copy_to_port(
        &popup.saved,
        &popup.window,
        &moved_to_origin(&highlighted),
        &highlighted,
    );
    show_regions_around(popup, system, picture, ROUTINE);
}
