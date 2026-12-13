//! Working out how big a popup is and where each of its parts goes, before it is shown.

use crate::arithmetic::max_ptr_1050_97d1;
use crate::drawing::{sprite_width_1050_83f9, Port, Sprite};
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::popup::{popup_button_x_size, popup_button_y_size, popup_edit_y_size, Popup};
use crate::popup_lists::{PICTURE_NEXT, PICTURE_SPRITE, PICTURE_TEXT};
use crate::popup_portrait::NO_PORTRAIT;
use crate::port_making::grport_ctor;
use crate::poured_text::popup_string_pour_calculate;
use crate::screen_area::{
    rect_height_1050_832b, rect_height_1050_83da, rect_width_1050_830c, rect_width_1050_841c, Rect,
};
use crate::text::{terminated_text, text_at};
use crate::tribe::{piss_factor, pissed};

const ROUTINE: &str = "Popup_compute_size";

/// What `Popup_compute_size` gives: whether the popup has nothing to show.
pub const NOTHING_TO_SHOW: i16 = 1;
pub const SIZED: i16 = 0;

/// Set in a popup's flags for one whose items are shown as a list.
const SHOWN_AS_A_LIST: i16 = 0x1000;
/// Set in a popup's flags for one with a button that accepts.
const HAS_AN_ACCEPT_BUTTON: i16 = 0x40;
/// Set in a popup's flags for one with a button that cancels.
pub(crate) const HAS_A_CANCEL_BUTTON: i16 = 1;
/// A flag the menus of a unit's orders set on their popups, which no popup routine reads.
pub(crate) const UNIT_MENU_FLAG: i16 = 2;
/// The commands of a popup's own buttons, which are also the numbers of their labels.
const ACCEPT_COMMAND: i16 = 1;
const CANCEL_COMMAND: i16 = 2;
const CLOSE_COMMAND: i16 = 0;
const OWN_BUTTON_LABELS: usize = 3;

/// How tall each row of the pictures after the first is.
pub const PICTURE_ROW_HEIGHT: i16 = 0x20;
/// How wide each row of the pictures after the first is before any picture is put in it.
const PICTURE_ROW_START_WIDTH: i16 = 0x20;
/// The largest desktop on which a popup is centred rather than placed where asked.
const CENTRED_UP_TO_WIDTH: i16 = 0x280;
const CENTRED_UP_TO_HEIGHT: i16 = 0x1e0;

/// How much wider and taller a frame's window is than what it holds, and how far from
/// its edges what it holds starts.
const FRAME_ROOM: i16 = 0x14;
const FRAME_MARGIN: i16 = 0xa;

/// The resources of a figure's portrait and of the tile of its frame, by its number.
const FIGURE_PORTRAITS: i16 = 0xd2;
const FIGURE_TILES: i16 = 0x69;
/// How far each figure's frame reaches above what it holds, below nought.
const FIGURE_FRAME_TOPS: [i16; 6] = [-171, -189, -188, -206, -132, -147];
/// The figure whose frame is wider than the others, and by how much.
const WIDE_FRAMED_FIGURE: i16 = 1;
const WIDE_FIGURE_FRAME_EXTRA: i16 = 0x32;

/// The King, whose frame is drawn from fixed pictures, in place of a tribe.
const THE_KING: i16 = 8;
const KING_PORTRAIT: i16 = 0x7d;
const KING_TILE: i16 = 0x6f;
/// The resources of a tribe's portraits, four to a tribe by its anger, and of its tile.
const TRIBE_PORTRAITS: i16 = 0x104;
const TRIBE_TILES: i16 = 0x73;
/// The tribe whose text is placed far into its frame, which is narrower than the others.
const TRIBE_WITH_TEXT_INSET: i16 = 5;
const TRIBE_TEXT_INSET: i16 = 0xd2;
const TRIBE_FRAME_NARROWED_BY: i16 = 0x54;
/// The tribe whose text starts at the frame's edge rather than past its portrait.
const TRIBE_WITH_TEXT_AT_THE_EDGE: i16 = 4;

/// The resources of a nation's portrait and of its frame's tile.
const NATION_PORTRAITS: i16 = 0xdc;
const NATION_TILES: i16 = 0x64;
/// How far each nation's frame reaches above what it holds, below nought.
const NATION_FRAME_TOPS: [i16; 4] = [-138, -188, -143, -137];
/// The nation whose frame is wider than the others, and by how much.
const WIDE_FRAMED_NATION: i16 = 0;
const WIDE_NATION_FRAME_EXTRA: i16 = 0x14;

/// Where the game keeps the pictures of its units and goods, the only pictures popups are
/// given, and how many bytes each takes.
pub const ICON_SPRITES_AT: FarPointer = FarPointer((20 << 16) | 25158);
const SPRITE_BYTES: u32 = 0x20;

/// The original's `Popup_compute_size`: works out how big the popup's box is, where its
/// text, items, boxes for typing in, pictures and buttons go inside it, and where its window
/// is on the desktop, framed with a portrait where one is asked for. Gives `NOTHING_TO_SHOW`,
/// leaving the rest unworked, when the popup has no text, items, pictures or boxes.
pub fn popup_compute_size(
    game: &Game,
    host: &mut (impl WindowSystem + Drawing),
    popup: &mut Popup,
) -> i16 {
    // The original keeps a drawing port of its own that it never draws on, and lets it go
    // on the way out.
    let mut unused_port = Port::default();
    grport_ctor(&mut unused_port);
    let given = lay_out_the_popup(game, host, popup);
    host.dispose_port(&mut unused_port);
    given
}

fn lay_out_the_popup(
    game: &Game,
    host: &mut (impl WindowSystem + Drawing),
    popup: &mut Popup,
) -> i16 {
    if popup.edit_count != 0 && popup.item_count != 0 {
        popup.edit_count = 0;
        popup.first_edit = None;
    }
    start_inside_the_padding(popup);
    popup.width = *max_ptr_1050_97d1(
        max_ptr_1050_97d1(&popup.width, &popup.item_width),
        &popup.edit_width,
    );
    popup.item_width = popup.width;
    popup.edit_width = popup.width;
    let parts = popup
        .item_count
        .wrapping_add(popup.line_count)
        .wrapping_add(popup.picture_count)
        .wrapping_add(popup.edit_count);
    if parts == 0 {
        return NOTHING_TO_SHOW;
    }
    let pictures_height = place_the_pictures(game, popup);
    let right_height = place_the_text_items_and_boxes(host, popup);
    let tallest_side = if popup.first_picture.is_none() || popup.item_count == 0 {
        if pictures_height != 0 && right_height != 0 {
            move_the_text_items_and_boxes_right(popup, popup.horizontal_gap);
        }
        pictures_height
    } else {
        pictures_height.wrapping_add(right_height)
    };
    popup.box_height = popup
        .box_height
        .wrapping_add(*max_ptr_1050_97d1(&tallest_side, &right_height));
    popup.box_width = popup.box_width.wrapping_add(popup.width);
    place_the_buttons(game, host, popup);
    popup.box_height = *max_ptr_1050_97d1(&popup.box_height, &popup.min_height);
    let font = popup.font;
    popup.button_top = popup
        .box_height
        .wrapping_sub(popup_button_y_size(host, popup, &font).wrapping_add(popup.vertical_padding));
    let desktop = host.desktop_size();
    centre_on_a_small_desktop(
        popup,
        rect_width_1050_830c(&desktop),
        rect_height_1050_832b(&desktop),
    );
    move_by_the_origin(popup);
    place_the_window(game, host, popup, &desktop);
    SIZED
}

fn start_inside_the_padding(popup: &mut Popup) {
    let across = popup.horizontal_padding;
    let down = popup.vertical_padding;
    popup.position_left = popup.requested_left;
    popup.position_top = popup.requested_top;
    popup.box_width = across.wrapping_mul(2);
    popup.box_height = down.wrapping_mul(2);
    popup.text_left = across;
    popup.text_top = down;
    popup.item_left = across;
    popup.item_top = down;
    popup.edit_left = across;
    popup.edit_top = down;
    popup.picture_left = across;
    popup.picture_top = down;
}

fn move_the_text_items_and_boxes_right(popup: &mut Popup, distance: i16) {
    popup.text_left = popup.text_left.wrapping_add(distance);
    popup.item_left = popup.item_left.wrapping_add(distance);
    popup.edit_left = popup.edit_left.wrapping_add(distance);
}

/// Makes room for the popup's pictures to the left of its text, and gives how tall they
/// are: one above another, or the first beside rows of the others that wrap at the
/// popup's width.
fn place_the_pictures(game: &Game, popup: &mut Popup) -> i16 {
    let pictures = pictures_of(popup);
    if pictures.is_empty() {
        return 0;
    }
    move_the_text_items_and_boxes_right(popup, popup.picture_width);
    let any_has_text = pictures.iter().any(|&picture| has_text(popup, picture));
    if popup.item_count == 0 || any_has_text {
        return height_one_above_another(game, popup, &pictures);
    }
    let after_the_first = &pictures[1..];
    if after_the_first.is_empty() {
        return 0;
    }
    wrap_the_rows_after(game, popup, after_the_first);
    popup.picture_row_height
}

fn height_one_above_another(game: &Game, popup: &Popup, pictures: &[usize]) -> i16 {
    let mut height: i16 = 0;
    for (place, &picture) in pictures.iter().enumerate() {
        height = height.wrapping_add(rect_height_1050_83da(
            &sprite_of(game, popup, picture).bounds,
        ));
        if place + 1 < pictures.len() {
            height = height.wrapping_add(popup.vertical_gap);
        }
    }
    height
}

fn wrap_the_rows_after(game: &Game, popup: &mut Popup, others: &[usize]) {
    popup.picture_row_wraps = 0;
    popup.picture_row_height = PICTURE_ROW_HEIGHT;
    let mut row_width = PICTURE_ROW_START_WIDTH;
    for &picture in others {
        let width = sprite_width_1050_83f9(sprite_of(game, popup, picture));
        row_width = row_width
            .wrapping_add(width)
            .wrapping_add(popup.horizontal_gap);
        if popup.width < row_width {
            popup.picture_row_wraps = popup.picture_row_wraps.wrapping_add(1);
            popup.picture_row_height = popup
                .picture_row_height
                .wrapping_add(popup.vertical_gap)
                .wrapping_add(PICTURE_ROW_HEIGHT);
            row_width = PICTURE_ROW_START_WIDTH;
        }
    }
}

/// Lays out the popup's text and places its items and boxes below it, and gives how tall
/// the three are together.
fn place_the_text_items_and_boxes(host: &mut impl WindowSystem, popup: &mut Popup) -> i16 {
    let mut text_height = 0;
    if popup.first_line.is_some() {
        text_height = popup_string_pour_calculate(host, popup);
        let below_the_text = popup.vertical_gap.wrapping_add(text_height);
        popup.item_top = popup.item_top.wrapping_add(below_the_text);
        popup.edit_top = popup.edit_top.wrapping_add(below_the_text);
    } else {
        popup.poured_lines.0[0].text = None;
    }
    let items_height = if popup.first_item.is_some() {
        height_of_the_items(popup)
    } else {
        0
    };
    let font = popup.font;
    let boxes_height = if popup.first_edit.is_some() {
        popup_edit_y_size(host, &font).wrapping_mul(popup.edit_count)
    } else {
        0
    };
    let below_the_text = items_height.wrapping_add(boxes_height);
    let mut height = text_height.wrapping_add(below_the_text);
    if height != 0 && text_height != 0 && below_the_text != 0 {
        height = height.wrapping_add(popup.vertical_gap);
    }
    height
}

fn height_of_the_items(popup: &Popup) -> i16 {
    if popup.flags & SHOWN_AS_A_LIST != 0 {
        // BUG(1995) B107: a popup flagged as a list by its caller alone has no list height.
        return popup.list_height;
    }
    let one = 1;
    let columns = *max_ptr_1050_97d1(&one, &popup.columns);
    let rows = popup
        .columns
        .wrapping_add(popup.item_count)
        .wrapping_sub(1)
        .wrapping_div(columns);
    popup.row_height.wrapping_mul(rows)
}

/// Gives the popup its own buttons, closing always and accepting and cancelling where its
/// flags ask, all as wide as the widest label, and lines them and the buttons it was given
/// up from the right of its box.
fn place_the_buttons(game: &Game, host: &mut impl WindowSystem, popup: &mut Popup) {
    let commands = [
        (HAS_AN_ACCEPT_BUTTON, ACCEPT_COMMAND),
        (HAS_A_CANCEL_BUTTON, CANCEL_COMMAND),
    ];
    let mut own_buttons = 0;
    for (flag, command) in commands {
        if popup.flags & flag != 0 {
            popup.buttons[own_buttons].command = command;
            own_buttons += 1;
        }
    }
    popup.buttons[own_buttons].command = CLOSE_COMMAND;
    own_buttons += 1;
    popup.button_count = own_buttons as i16;

    popup.button_width = widest_button(game, host, popup);
    let font = popup.font;
    popup.box_height = popup
        .box_height
        .wrapping_add(popup_button_y_size(host, popup, &font))
        .wrapping_add(popup.vertical_gap.wrapping_mul(2));
    let extra_buttons = extra_button_count(popup);
    let mut right = popup.box_width.wrapping_sub(popup.horizontal_gap);
    let from_the_right = (0..own_buttons)
        .rev()
        .chain((own_buttons..own_buttons + extra_buttons).rev());
    for button in from_the_right {
        right = right.wrapping_sub(popup.button_width);
        popup.buttons[button].x = right;
        right = right.wrapping_sub(popup.horizontal_gap);
    }
    let buttons = popup.button_count.wrapping_add(popup.extra_button_count);
    let is_alone = buttons == 1 && popup.item_count == 0 && popup.edit_count == 0;
    if is_alone {
        popup.buttons[0].x = (popup.box_width >> 1).wrapping_sub(popup.button_width >> 1);
    }
}

fn widest_button(game: &Game, host: &mut impl WindowSystem, popup: &Popup) -> i16 {
    let font = popup.font;
    let mut widest: i16 = 0;
    for label in &game.popup_labels[..OWN_BUTTON_LABELS] {
        let text = text_at(&game.text_pool, *label, ROUTINE);
        let width = popup_button_x_size(host, popup, &font, text);
        widest = *max_ptr_1050_97d1(&widest, &width);
    }
    for button in 0..extra_button_count(popup) {
        let label = popup.extra_button_labels[button].unwrap_or_else(|| {
            panic!("{ROUTINE} measures an extra button {button} without a label")
        });
        let text = terminated_text(popup.arena.locked_memory(ROUTINE), label, ROUTINE);
        let width = popup_button_x_size(host, popup, &font, text);
        widest = *max_ptr_1050_97d1(&widest, &width);
    }
    widest
}

/// How many buttons the popup was given, none where the count is below nought. More than
/// it has labels for stops: the original would read its own buttons' slots as labels.
fn extra_button_count(popup: &Popup) -> usize {
    let count = popup.extra_button_count;
    let counted = usize::try_from(count.max(0)).unwrap_or_default();
    if counted > popup.extra_button_labels.len() {
        panic!("{ROUTINE} reads the labels of {count} extra buttons");
    }
    counted
}

fn centre_on_a_small_desktop(popup: &mut Popup, desktop_width: i16, desktop_height: i16) {
    if desktop_width <= CENTRED_UP_TO_WIDTH {
        popup.position_left = (desktop_width >> 1).wrapping_sub(popup.box_width >> 1);
    }
    if desktop_height <= CENTRED_UP_TO_HEIGHT {
        popup.position_top = (desktop_height >> 1).wrapping_sub(popup.box_height >> 1);
    }
}

fn move_by_the_origin(popup: &mut Popup) {
    let (across, down) = (popup.origin_left, popup.origin_top);
    popup.item_left = popup.item_left.wrapping_add(across);
    popup.item_top = popup.item_top.wrapping_add(down);
    popup.text_left = popup.text_left.wrapping_add(across);
    popup.text_top = popup.text_top.wrapping_add(down);
    popup.edit_left = popup.edit_left.wrapping_add(across);
    popup.edit_top = popup.edit_top.wrapping_add(down);
    popup.button_top = popup.button_top.wrapping_add(down);
    let buttons = popup.button_count.wrapping_add(popup.extra_button_count);
    for button in 0..buttons.max(0) as usize {
        let slot = popup
            .buttons
            .get_mut(button)
            .unwrap_or_else(|| panic!("{ROUTINE} moves button {button}, past the popup's slots"));
        slot.x = slot.x.wrapping_add(across);
    }
}

/// Places the popup's window: in a frame around a portrait, centred on the desktop, where
/// a figure, a tribe, the King or a nation speaks; otherwise around the box where it was
/// placed.
fn place_the_window(game: &Game, host: &mut impl Drawing, popup: &mut Popup, desktop: &Rect) {
    if game.popup_figure != NO_PORTRAIT {
        frame_a_figure(host, popup, game.popup_figure);
    } else if game.popup_tribe == THE_KING {
        frame_the_king(host, popup);
    } else if game.popup_tribe != NO_PORTRAIT {
        frame_a_tribe(game, host, popup, game.popup_tribe);
    } else if game.popup_nation != NO_PORTRAIT {
        frame_a_nation(host, popup, game.popup_nation);
    } else {
        popup.window_left = popup.position_left;
        popup.window_top = popup.position_top;
        popup.window_width = popup.box_width;
        popup.window_height = popup.box_height;
        return;
    }
    popup.framed = 1;
    popup.window_left = (rect_width_1050_830c(desktop) >> 1).wrapping_sub(popup.window_width >> 1);
    popup.window_top = (rect_height_1050_832b(desktop) >> 1).wrapping_sub(popup.window_height >> 1);
}

fn load_the_frame(
    host: &mut impl Drawing,
    popup: &mut Popup,
    portrait: i16,
    tile: i16,
    colors: i16,
) {
    host.init_sprite(&mut popup.portrait, portrait);
    host.init_sprite(&mut popup.tile, tile);
    host.load_game_palette(colors);
}

fn frame_a_figure(host: &mut impl Drawing, popup: &mut Popup, figure: i16) {
    let portrait = figure.wrapping_add(FIGURE_PORTRAITS);
    load_the_frame(
        host,
        popup,
        portrait,
        figure.wrapping_add(FIGURE_TILES),
        portrait,
    );
    let frame_top = frame_top(&FIGURE_FRAME_TOPS, figure, "figure");
    popup.window_width = popup.box_width.wrapping_add(FRAME_ROOM);
    popup.window_height = popup
        .box_height
        .wrapping_sub(frame_top)
        .wrapping_add(FRAME_ROOM);
    if figure == WIDE_FRAMED_FIGURE {
        popup.window_width = popup.window_width.wrapping_add(WIDE_FIGURE_FRAME_EXTRA);
    }
    popup.box_left = FRAME_MARGIN;
    popup.box_top = FRAME_MARGIN.wrapping_sub(frame_top);
    let portrait_height = rect_height_1050_83da(&popup.portrait.bounds).wrapping_add(FRAME_ROOM);
    if portrait_height > popup.window_height {
        popup.window_height = portrait_height;
    }
}

fn frame_the_king(host: &mut impl Drawing, popup: &mut Popup) {
    load_the_frame(host, popup, KING_PORTRAIT, KING_TILE, KING_TILE);
    beside_the_portrait(popup);
    popup.box_left = portrait_width(&popup.portrait).wrapping_add(FRAME_MARGIN);
    centre_the_box_down(popup);
}

fn frame_a_tribe(game: &Game, host: &mut impl Drawing, popup: &mut Popup, tribe: i16) {
    let anger = piss_factor(pissed(&game.tribes, tribe, game.header.player_nation()));
    let portrait = tribe
        .wrapping_shl(2)
        .wrapping_add(anger)
        .wrapping_add(TRIBE_PORTRAITS);
    load_the_frame(
        host,
        popup,
        portrait,
        tribe.wrapping_add(TRIBE_TILES),
        portrait,
    );
    beside_the_portrait(popup);
    popup.box_left = match tribe {
        TRIBE_WITH_TEXT_INSET => {
            popup.window_width = popup.window_width.wrapping_sub(TRIBE_FRAME_NARROWED_BY);
            TRIBE_TEXT_INSET
        }
        TRIBE_WITH_TEXT_AT_THE_EDGE => FRAME_MARGIN,
        _ => portrait_width(&popup.portrait).wrapping_add(FRAME_MARGIN),
    };
    centre_the_box_down(popup);
}

fn frame_a_nation(host: &mut impl Drawing, popup: &mut Popup, nation: i16) {
    let portrait = nation.wrapping_add(NATION_PORTRAITS);
    load_the_frame(
        host,
        popup,
        portrait,
        nation.wrapping_add(NATION_TILES),
        portrait,
    );
    let frame_top = frame_top(&NATION_FRAME_TOPS, nation, "nation");
    popup.window_width = popup.box_width.wrapping_add(FRAME_ROOM);
    popup.window_height = popup
        .box_height
        .wrapping_sub(frame_top)
        .wrapping_add(FRAME_ROOM);
    if nation == WIDE_FRAMED_NATION {
        popup.window_width = popup.window_width.wrapping_add(WIDE_NATION_FRAME_EXTRA);
    }
    popup.box_left = FRAME_MARGIN;
    popup.box_top = FRAME_MARGIN.wrapping_sub(frame_top);
    let portrait_height = rect_height_1050_83da(&popup.portrait.bounds);
    if portrait_height > popup.window_height {
        popup.window_height = portrait_height;
    }
}

/// Sizes a frame with the portrait to the left of the box: as tall as the taller of the
/// two.
fn beside_the_portrait(popup: &mut Popup) {
    popup.window_width = portrait_width(&popup.portrait)
        .wrapping_add(popup.box_width)
        .wrapping_add(FRAME_ROOM);
    let portrait_height = rect_height_1050_83da(&popup.portrait.bounds).wrapping_add(FRAME_ROOM);
    let box_height = popup.box_height.wrapping_add(FRAME_ROOM);
    popup.window_height = *max_ptr_1050_97d1(&portrait_height, &box_height);
}

fn centre_the_box_down(popup: &mut Popup) {
    popup.box_top = (popup.window_height >> 1)
        .wrapping_sub(popup.box_height >> 1)
        .wrapping_add(FRAME_MARGIN);
}

fn portrait_width(portrait: &Sprite) -> i16 {
    rect_width_1050_841c(&portrait.bounds)
}

fn frame_top(tops: &[i16], number: i16, kind: &str) -> i16 {
    usize::try_from(number)
        .ok()
        .and_then(|place| tops.get(place))
        .copied()
        .unwrap_or_else(|| panic!("{ROUTINE} reads the frame of {kind} {number}, which has none"))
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

fn has_text(popup: &Popup, picture: usize) -> bool {
    popup
        .arena
        .place_at(picture + PICTURE_TEXT, ROUTINE)
        .is_some()
}

/// The sprite a popup's picture shows.
pub fn sprite_of<'game>(game: &'game Game, popup: &Popup, picture: usize) -> &'game Sprite {
    icon_sprite_at(
        game,
        popup
            .arena
            .far_pointer_at(picture + PICTURE_SPRITE, ROUTINE),
    )
}

/// Where the game keeps its picture of a unit or goods with the given number.
pub fn icon_sprite_pointer(picture: i16) -> FarPointer {
    FarPointer(
        ICON_SPRITES_AT
            .0
            .wrapping_add(picture as u32 * SPRITE_BYTES),
    )
}

/// The game's picture of a unit or goods at `pointer`; any other place stops, naming it.
pub fn icon_sprite_at(game: &Game, pointer: FarPointer) -> &Sprite {
    let place = pointer.0.wrapping_sub(ICON_SPRITES_AT.0);
    let index = (place / SPRITE_BYTES) as usize;
    let is_a_sprite = place.is_multiple_of(SPRITE_BYTES) && index < game.icon_sprites.len();
    if !is_a_sprite {
        panic!(
            "a popup's picture at {:#x} is not one of the game's pictures",
            pointer.0
        );
    }
    &game.icon_sprites[index]
}
