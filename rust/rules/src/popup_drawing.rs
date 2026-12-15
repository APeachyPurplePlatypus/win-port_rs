//! Drawing a popup whole: sized, its window and controls made where they are not, then its
//! box, text, pictures and the labels of its boxes for typing in, and shown.

use crate::control_chain::{Controls, MadeControls};
use crate::drawing::sprite_width_1050_83f9;
use crate::drawing::{Font, Sprite};
use crate::drawn_text::popup_do_colors;
use crate::event_table::Handler;
use crate::game::Game;
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::picture_highlight::draw_sprite_square;
use crate::popup::{popup_edit_y_size, Popup};
use crate::popup_background::{popup_fill_area, PORTRAIT_TRIBE};
use crate::popup_controls::{popup_make_controls, CHECK_BOXES_FLAG};
use crate::popup_lists::{
    picture_area, set_picture_area, EDIT_LABEL, EDIT_NEXT, PICTURE_ID, PICTURE_NEXT, PICTURE_TEXT,
    PICTURE_WIDTH_WITHOUT_TEXT,
};
use crate::popup_portrait::popup_draw_dude;
use crate::popup_sizing::{popup_compute_size, sprite_of, PICTURE_ROW_HEIGHT, SIZED};
use crate::popup_window::{popup_make_window, WINDOW_KEPT};
use crate::poured_text::popup_string_pour_draw;
use crate::screen_area::{rect_height_1050_83da, Rect};
use crate::text::terminated_text;
use crate::window_classes::ReportWindowParts;
use crate::window_system::{
    copy_all_to_screen_1050_843b, msdo_all_tasks_1050_8be7, msget_line_height_1050_834b,
    msget_text_length_1050_8391, msshow_control_1050_8459, show_window_1050_8bc8, sradio_set_show,
};

const ROUTINE: &str = "Popup_draw";

/// Set in a popup's flags once it has been drawn.
pub const DRAWN_FLAG: i16 = 0x20;
/// How the popup's texts are placed at the point they are drawn at.
const TEXT_ALIGNMENT: i16 = 5;
/// How far inside the popup's box its pictures and their texts are drawn, across and down.
const BOX_INSET_ACROSS: i16 = 6;
const BOX_INSET_DOWN: i16 = 3;
/// How far a drawn picture's area reaches past the picture on every side.
const PICTURE_AREA_MARGIN: i16 = 2;
/// Marks in a picture's text: what follows is drawn in the highlight colour, what follows
/// is drawn in the text colour, and the text ends.
const HIGHLIGHT_MARK: u8 = b'{';
const PLAIN_MARK: u8 = b'}';
const END_MARK: u8 = b'|';
const MARKS: [u8; 3] = [HIGHLIGHT_MARK, PLAIN_MARK, END_MARK];
/// The font text is written in where the original names none: its current font is always
/// the font of the game's log, which the game never loads.
const CURRENT_FONT: Font = Font::UNLOADED;

/// The original's `Popup_draw`: sizes the popup and, where it has something to show, makes
/// its window and controls where it has none, draws it whole and shows it. A window made now
/// is shown; one it had already is copied to the screen, and its controls shown again.
pub fn popup_draw(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    report: &ReportWindowParts,
    popup: &mut Popup,
) {
    if popup_compute_size(game, host, popup) != SIZED {
        return;
    }
    let window_made = popup_make_window(game, host, report, popup);
    popup_make_controls(game, host, controls, popup);
    popup_fill_area(game, popup, host);
    popup_do_colors(host, popup, 0, 0);
    popup_string_pour_draw(host, popup);
    if popup.picture_count != 0 {
        if popup.item_count == 0 {
            draw_pictures_down(game, host, controls, popup);
        } else {
            draw_pictures_across(game, host, popup);
        }
    }
    if popup.edit_count != 0 {
        draw_edit_labels(host, popup);
    }
    if popup.framed != 0 && game.popup_tribe != PORTRAIT_TRIBE {
        popup_draw_dude(game, popup, host);
    }
    if window_made == WINDOW_KEPT {
        show_again(host, controls, popup);
    } else {
        let window = &popup.window;
        show_window_1050_8bc8(host, controls, &window.screen, &window.dialog);
        msdo_all_tasks_1050_8be7(host);
    }
    popup.flags |= DRAWN_FLAG;
}

/// The original's `port_update`: draws the current popup again, as its window asks when it
/// is repainted. Without a current popup it does nothing.
pub fn port_update(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    report: &ReportWindowParts,
    popup: Option<&mut Popup>,
) {
    if let Some(popup) = popup {
        popup_draw(game, host, controls, report, popup);
    }
}

fn pictures_of(popup: &Popup) -> Vec<usize> {
    let mut pictures = Vec::new();
    let mut next = popup.first_picture;
    while let Some(picture) = next {
        pictures.push(picture);
        next = popup.arena.place_at(picture + PICTURE_NEXT, ROUTINE);
    }
    pictures
}

fn refuse_own_drawer(popup: &Popup) {
    if popup.draw_sprite != Handler::NONE {
        panic!(
            "{ROUTINE} would call the popup's own picture drawer at {:#x}, which no routine \
             of the game sets",
            popup.draw_sprite.0
        );
    }
}

/// Where a picture is drawn for a place in the popup's box, the picture's hot spot put there.
fn drawn_at(popup: &Popup, hot_spot: (i16, i16), across: i16, down: i16) -> (i16, i16) {
    let (hot_across, hot_down) = hot_spot;
    (
        popup
            .box_left
            .wrapping_add(across)
            .wrapping_sub(hot_across)
            .wrapping_add(BOX_INSET_ACROSS),
        popup
            .box_top
            .wrapping_add(down)
            .wrapping_sub(hot_down)
            .wrapping_add(BOX_INSET_DOWN),
    )
}

/// Draws a picture at a place in the popup's box, giving the area it was drawn over, and
/// where its hot spot is.
fn draw_picture(
    host: &mut impl Drawing,
    popup: &Popup,
    sprite: &Sprite,
    across: i16,
    down: i16,
) -> (Rect, (i16, i16)) {
    let hot_spot = host.hot_spot(sprite);
    refuse_own_drawer(popup);
    let (x, y) = drawn_at(popup, hot_spot, across, down);
    (host.draw_sprite(sprite, &popup.window.port, x, y), hot_spot)
}

/// Draws a picture and keeps the area it was drawn over, with a margin, as the picture's.
fn draw_picture_into_its_area(
    game: &Game,
    host: &mut impl Drawing,
    popup: &mut Popup,
    picture: usize,
    across: i16,
    down: i16,
) -> (i16, i16) {
    let sprite = sprite_of(game, popup, picture);
    let (drawn, hot_spot) = draw_picture(host, popup, sprite, across, down);
    set_picture_area(
        &mut popup.arena,
        picture,
        &drawn.grown_by(PICTURE_AREA_MARGIN),
        ROUTINE,
    );
    hot_spot
}

/// The pictures one below another, each with its text to its right, the first with an id
/// then chosen and highlighted.
fn draw_pictures_down(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &Controls,
    popup: &mut Popup,
) {
    let across = popup.picture_left;
    let mut down = popup.picture_top;
    for picture in pictures_of(popup) {
        let (_, hot_down) = draw_picture_into_its_area(game, host, popup, picture, across, down);
        let height = rect_height_1050_83da(&sprite_of(game, popup, picture).bounds);
        if let Some(text) = popup.arena.place_at(picture + PICTURE_TEXT, ROUTINE) {
            let line_height = msget_line_height_1050_834b(host, &popup.font);
            let text_across = popup
                .horizontal_gap
                .wrapping_add(across)
                .wrapping_add(PICTURE_WIDTH_WITHOUT_TEXT);
            let text_down =
                (height.wrapping_sub(line_height) >> 1).wrapping_add(down.wrapping_sub(hot_down));
            draw_marked_text(host, popup, text, text_across, text_down);
        }
        down = down.wrapping_add(height).wrapping_add(popup.vertical_gap);
    }
    choose_first_picture_with_an_id(game, host, controls, popup);
}

/// Draws a picture's text a stretch at a time, changing colour at each mark and stopping
/// at the end mark.
fn draw_marked_text(
    host: &mut (impl Drawing + WindowSystem),
    popup: &Popup,
    text: usize,
    across: i16,
    down: i16,
) {
    let memory = popup.arena.locked_memory(ROUTINE);
    let mut rest = terminated_text(memory, text, ROUTINE);
    let mut x = popup
        .box_left
        .wrapping_add(across)
        .wrapping_add(BOX_INSET_ACROSS);
    let y = popup
        .box_top
        .wrapping_add(down)
        .wrapping_add(BOX_INSET_DOWN);
    while let Some(&first) = rest.first() {
        match first {
            HIGHLIGHT_MARK => host.set_text_color(popup.highlight_color as u8),
            PLAIN_MARK => host.set_text_color(popup.text_color as u8),
            END_MARK => return,
            _ => {
                let stretch_end = 1 + rest[1..]
                    .iter()
                    .position(|letter| MARKS.contains(letter))
                    .unwrap_or(rest.len() - 1);
                let stretch = &rest[..stretch_end];
                host.draw_text(
                    &popup.window.port,
                    &popup.font,
                    stretch,
                    x,
                    y,
                    TEXT_ALIGNMENT,
                );
                x = x.wrapping_add(msget_text_length_1050_8391(host, &popup.font, stretch));
                rest = &rest[stretch_end..];
                continue;
            }
        }
        rest = &rest[1..];
    }
}

fn choose_first_picture_with_an_id(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &Controls,
    popup: &mut Popup,
) {
    let with_an_id = pictures_of(popup)
        .into_iter()
        .find(|&picture| popup.arena.number_at(picture + PICTURE_ID, ROUTINE) != 0);
    let Some(picture) = with_an_id else {
        return;
    };
    popup.result = popup.arena.number_at(picture + PICTURE_ID, ROUTINE);
    popup.current_picture = Some(picture);
    draw_sprite_square(game, controls, popup, host);
}

/// The first picture where the popup's pictures start, the others in rows across the
/// bottom of its box, above its buttons.
fn draw_pictures_across(game: &Game, host: &mut impl Drawing, popup: &mut Popup) {
    let pictures = pictures_of(popup);
    let Some((&first, others)) = pictures.split_first() else {
        panic!("{ROUTINE} draws the first of a popup's pictures, and it has none");
    };
    draw_picture_into_its_area(
        game,
        host,
        popup,
        first,
        popup.picture_left,
        popup.picture_top,
    );
    let mut across = popup.picture_left.wrapping_add(PICTURE_WIDTH_WITHOUT_TEXT);
    let mut down = popup
        .button_top
        .wrapping_sub(popup.vertical_padding)
        .wrapping_sub(PICTURE_ROW_HEIGHT);
    let mut row_width: i16 = 0;
    for &picture in others {
        let sprite = sprite_of(game, popup, picture);
        draw_picture(host, popup, sprite, across, down);
        // BUG(1995) B105: the area grown is the picture's own, never set; the one drawn
        // over is let go of.
        let grown = picture_area(&popup.arena, picture, ROUTINE).grown_by(PICTURE_AREA_MARGIN);
        set_picture_area(&mut popup.arena, picture, &grown, ROUTINE);
        let step = sprite_width_1050_83f9(sprite).wrapping_add(popup.horizontal_gap);
        across = across.wrapping_add(step);
        row_width = row_width.wrapping_add(step);
        if popup.width < row_width {
            // BUG(1995) B21: only the row's width starts again; the next picture is drawn
            // on across from the last.
            row_width = 0;
            down = down
                .wrapping_add(popup.vertical_gap)
                .wrapping_add(PICTURE_ROW_HEIGHT);
        }
    }
}

/// Writes each box for typing in's label to its left, a box's height below the one before.
fn draw_edit_labels(host: &mut (impl Drawing + WindowSystem), popup: &Popup) {
    let across = popup
        .box_left
        .wrapping_add(popup.edit_left)
        .wrapping_add(BOX_INSET_ACROSS);
    let mut edit = popup.first_edit;
    let mut index: i16 = 0;
    while let Some(place) = edit {
        let label = popup
            .arena
            .place_at(place + EDIT_LABEL, ROUTINE)
            .unwrap_or_else(|| panic!("{ROUTINE} writes the label of a box that has none"));
        let down = popup_edit_y_size(host, &popup.font)
            .wrapping_mul(index)
            .wrapping_add(popup.box_top.wrapping_add(popup.edit_top));
        let text = terminated_text(popup.arena.locked_memory(ROUTINE), label, ROUTINE);
        host.draw_text(
            &popup.window.port,
            &CURRENT_FONT,
            text,
            across,
            down,
            TEXT_ALIGNMENT,
        );
        index = index.wrapping_add(1);
        edit = popup.arena.place_at(place + EDIT_NEXT, ROUTINE);
    }
}

/// Copies the popup's window, drawn again, to the screen and shows its controls again.
fn show_again(
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &Controls,
    popup: &Popup,
) {
    copy_all_to_screen_1050_843b(host, &popup.window.port, &popup.window.screen);
    if popup.item_count != 0 {
        show_item_controls(host, controls, popup);
    }
    if popup.edit_count != 0 {
        show_made_controls(host, controls, &popup.edit_boxes, popup.edit_count, "box");
    }
    if popup.button_count != 0 {
        let count = popup.button_count.wrapping_add(popup.extra_button_count);
        show_made_controls(host, controls, &popup.button_controls, count, "button");
    }
    if popup.picture_count > 0 && popup.item_count == 0 {
        let count = popup.picture_count;
        show_made_controls(host, controls, &popup.regions, count, "region");
    }
    msdo_all_tasks_1050_8be7(host);
}

fn show_item_controls(
    host: &mut (impl WindowSystem + SystemControls),
    controls: &Controls,
    popup: &Popup,
) {
    if popup.flags & CHECK_BOXES_FLAG != 0 {
        // BUG(1995) B104: a popup whose items are a list has no check boxes.
        show_made_controls(
            host,
            controls,
            &popup.check_boxes,
            popup.item_count,
            "check box",
        );
        return;
    }
    // BUG(1995) B104: a popup whose items are a list has no radio buttons.
    let Some(radios) = &popup.radios else {
        panic!("{ROUTINE} shows the radio buttons of a popup that has none");
    };
    sradio_set_show(host, &radios.part);
}

/// Shows the first `count` controls made together; past those made, the original reads
/// beyond them, and the port stops.
fn show_made_controls<T>(
    host: &mut impl WindowSystem,
    controls: &Controls,
    made: &Option<MadeControls<T>>,
    count: i16,
    what: &str,
) {
    for index in 0..count.max(0) {
        let address = made
            .as_ref()
            .and_then(|made| made.address_at(index))
            .unwrap_or_else(|| {
                panic!("{ROUTINE} shows {what} {index}, which the popup never made")
            });
        msshow_control_1050_8459(host, controls.at(address, ROUTINE));
    }
}
