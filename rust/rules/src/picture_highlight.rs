//! The highlight on a popup's current picture: putting it on, taking it off, and moving it
//! with the keys or a click.

use crate::control::Control;
use crate::control_chain::Controls;
use crate::event_table::Handler;
use crate::game::Game;
use crate::heap::Heap;
use crate::host::{Drawing, WindowSystem};
use crate::popup::{popup_done, Popup};
use crate::popup_controls::FIRST_REGION_ID;
use crate::popup_lists::{picture_area, PICTURE_ID, PICTURE_NEXT, PICTURE_PREVIOUS};
use crate::screen_area::Rect;
use crate::window_system::{copy_all_to_screen_1050_843b, msshow_control_1050_8459};

/// How far the highlight reaches past a picture's area on every side.
const HIGHLIGHT_WIDTH: i16 = 1;
/// The key that answers a popup with no picture.
const CLEAR_KEY: i16 = 0xd2;
/// The keys that move the highlight to the picture before, from the arrows and the keypad.
const BACK_KEYS: [i16; 2] = [0xa8, 0xc0];
/// The keys that move the highlight to the picture after, from the arrows and the keypad.
const FORWARD_KEYS: [i16; 2] = [0xa2, 0xc1];
/// The answer of a popup given no picture.
const NO_PICTURE_ANSWER: i16 = -1;

fn current_picture(popup: &Popup, routine: &str) -> usize {
    popup
        .current_picture
        .unwrap_or_else(|| panic!("{routine} is given a popup with no current picture"))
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
fn region_at(controls: &Controls, popup: &Popup, position: i16, routine: &str) -> Control {
    let regions = popup.regions.as_ref();
    let address = regions
        .and_then(|regions| regions.address_at(position.wrapping_sub(1)))
        .unwrap_or_else(|| {
            let count = regions.map_or(0, |regions| regions.parts.len());
            panic!("{routine} shows the region of picture {position} of {count}")
        });
    *controls.at(address, routine)
}

/// The area a picture's highlight covers: the picture's area and the outline around it.
fn highlighted_area(popup: &Popup, picture: usize, routine: &str) -> Rect {
    picture_area(&popup.arena, picture, routine).grown_by(HIGHLIGHT_WIDTH)
}

/// Shows again the region of the picture the popup's answer counts, and those of the
/// pictures before and after the current one where there are such pictures.
fn show_regions_around(
    controls: &Controls,
    popup: &Popup,
    system: &mut impl WindowSystem,
    picture: usize,
    routine: &str,
) {
    let position = popup.result;
    msshow_control_1050_8459(system, &region_at(controls, popup, position, routine));
    let has_previous = has_link(&popup.arena, picture + PICTURE_PREVIOUS, routine);
    if position > 1 && has_previous {
        msshow_control_1050_8459(
            system,
            &region_at(controls, popup, position.wrapping_sub(1), routine),
        );
    }
    if has_link(&popup.arena, picture + PICTURE_NEXT, routine) {
        msshow_control_1050_8459(
            system,
            &region_at(controls, popup, position.wrapping_add(1), routine),
        );
    }
}

/// The original's `DrawSpriteSquare`: puts the highlight on the current picture, keeping
/// first what the window shows under it so that it can be taken off, then shows again the
/// regions around it.
pub fn draw_sprite_square(
    game: &Game,
    controls: &Controls,
    popup: &Popup,
    system: &mut (impl Drawing + WindowSystem),
) {
    const ROUTINE: &str = "DrawSpriteSquare";

    let picture = current_picture(popup, ROUTINE);
    let highlighted = highlighted_area(popup, picture, ROUTINE);
    system.copy_to_port(
        &popup.window.port,
        &popup.saved,
        &highlighted,
        &moved_to_origin(&highlighted),
    );
    system.set_text_color(game.text_color);
    system.draw_rect(
        &popup.window.port,
        &picture_area(&popup.arena, picture, ROUTINE),
    );
    show_regions_around(controls, popup, system, picture, ROUTINE);
}

/// The original's `RedrawSpriteSquare`: takes the highlight off the current picture by
/// copying back what was kept from under it, then shows again the regions around it.
pub fn redraw_sprite_square(
    controls: &Controls,
    popup: &Popup,
    system: &mut (impl Drawing + WindowSystem),
) {
    const ROUTINE: &str = "RedrawSpriteSquare";

    let picture = current_picture(popup, ROUTINE);
    let highlighted = highlighted_area(popup, picture, ROUTINE);
    system.copy_to_port(
        &popup.saved,
        &popup.window.port,
        &moved_to_origin(&highlighted),
        &highlighted,
    );
    show_regions_around(controls, popup, system, picture, ROUTINE);
}

/// Whether the keys and clicks move the highlight: only between two pictures or more, and
/// only on a popup with no items.
fn highlight_moves_between_pictures(popup: &Popup, routine: &str) -> bool {
    let Some(first) = popup.first_picture else {
        return false;
    };
    has_link(&popup.arena, first + PICTURE_NEXT, routine) && popup.item_count == 0
}

fn choose_picture(popup: &mut Popup, picture: usize, routine: &str) {
    popup.result = popup.arena.number_at(picture + PICTURE_ID, routine);
    popup.current_picture = Some(picture);
}

fn picture_before(popup: &Popup, picture: usize, routine: &str) -> usize {
    popup
        .arena
        .place_at(picture + PICTURE_PREVIOUS, routine)
        .unwrap_or_else(|| panic!("{routine} steps back from a picture with none before it"))
}

/// The picture after, or the first after the last.
fn picture_after(popup: &Popup, picture: usize, first: usize, routine: &str) -> usize {
    popup
        .arena
        .place_at(picture + PICTURE_NEXT, routine)
        .unwrap_or(first)
}

/// Moves the highlight to the picture `choose` picks from the current one, and shows the
/// window as it is then.
fn move_highlight(
    game: &Game,
    controls: &Controls,
    popup: &mut Popup,
    system: &mut (impl Drawing + WindowSystem),
    choose: impl Fn(&Popup, usize) -> usize,
    routine: &str,
) {
    redraw_sprite_square(controls, popup, system);
    let picture = choose(popup, current_picture(popup, routine));
    choose_picture(popup, picture, routine);
    draw_sprite_square(game, controls, popup, system);
    copy_all_to_screen_1050_843b(system, &popup.window.port, &popup.window.screen);
}

/// The original's `key_click`: a key pressed in a popup. The clear key answers it with no
/// picture; the arrow keys move the highlight between its pictures, round from the last to
/// the first going forward.
pub fn key_click(
    game: &mut Game,
    controls: &Controls,
    popup: &mut Popup,
    system: &mut (impl Drawing + WindowSystem),
    key: i16,
) {
    const ROUTINE: &str = "key_click";

    if key == CLEAR_KEY {
        popup.result = NO_PICTURE_ANSWER;
        popup_done(game, popup);
        return;
    }
    if !highlight_moves_between_pictures(popup, ROUTINE) {
        return;
    }
    if BACK_KEYS.contains(&key) {
        let choose = |popup: &Popup, current| picture_before(popup, current, ROUTINE);
        move_highlight(game, controls, popup, system, choose, ROUTINE);
    } else if FORWARD_KEYS.contains(&key) {
        let first = popup
            .first_picture
            .expect("the keys move only where there is a first");
        let choose = |popup: &Popup, current| picture_after(popup, current, first, ROUTINE);
        move_highlight(game, controls, popup, system, choose, ROUTINE);
    }
}

/// The picture `position` places after the first; a position below nought is the first.
fn picture_counted_from(popup: &Popup, first: usize, position: i16, routine: &str) -> usize {
    let mut picture = first;
    for _ in 0..position.max(0) {
        picture = popup
            .arena
            .place_at(picture + PICTURE_NEXT, routine)
            .unwrap_or_else(|| panic!("{routine} counts on past the popup's last picture"));
    }
    picture
}

/// The original's `sprite_click`: a click on the region of one of a popup's pictures moves
/// the highlight to that picture, where the keys would move it.
pub fn sprite_click(
    game: &Game,
    controls: &Controls,
    popup: &mut Popup,
    system: &mut (impl Drawing + WindowSystem),
    region_id: i16,
) {
    const ROUTINE: &str = "sprite_click";

    if !highlight_moves_between_pictures(popup, ROUTINE) {
        return;
    }
    let first = popup
        .first_picture
        .expect("the highlight moves only where there is a first");
    let position = region_id.wrapping_sub(FIRST_REGION_ID);
    let choose = |popup: &Popup, _| picture_counted_from(popup, first, position, ROUTINE);
    move_highlight(game, controls, popup, system, choose, ROUTINE);
    if popup.on_click != Handler::NONE {
        panic!(
            "{ROUTINE} would call the popup's own click routine at {:#x}, which no routine of \
             the game sets",
            popup.on_click.0
        );
    }
}
