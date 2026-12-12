//! What a popup is given to show: its lines of text, the items to choose from, the boxes
//! for typing in, its title and the labels of its extra buttons, all kept in its block.

use crate::arithmetic::{max_ptr_1050_97d1, min_ptr_1050_979f};
use crate::drawing::Font;
use crate::far_pointer::FarPointer;
use crate::heap::{heap_create, heap_destroy, heap_get, Heap};
use crate::host::WindowSystem;
use crate::popup::{popup_item_x_size, Popup, EXTRA_BUTTON_LIMIT};
use crate::screen_area::Rect;
use crate::window_system::{msget_line_height_1050_834b, msget_text_length_1050_8391};

/// Where an item's fields are in its record, and how long the record is.
pub const ITEM_FLAGS: usize = 0;
pub const ITEM_ID: usize = 2;
pub const ITEM_INDEX: usize = 4;
pub const ITEM_TEXT: usize = 6;
pub const ITEM_NEXT: usize = 10;
pub const ITEM_PREVIOUS: usize = 14;
const ITEM_BYTES: u16 = 0x12;
/// Set in the flags of an item that cannot be chosen; one without text starts so.
const GREYED_ITEM_FLAG: i16 = 1;
const HILITED_ITEM_FLAG: i16 = 2;
pub(crate) const CHECKED_ITEM_FLAG: i16 = 4;
/// An item's text is given room for one letter more than it has.
const SPARE_ITEM_LETTERS: u16 = 1;

/// Where a line's fields are in its record, and how long the record is.
pub const LINE_FLAGS: usize = 0;
pub const LINE_TEXT: usize = 2;
pub const LINE_NEXT: usize = 6;
const LINE_BYTES: u16 = 0xa;
/// What a line of text starts with to set one of the popup's first two flags.
const LINE_MARK: u8 = b'^';
const TWICE_MARKED_LINE_FLAG: i16 = 1;
const ONCE_MARKED_LINE_FLAG: i16 = 2;

/// Where the fields of a box for typing in are in its record, and how long the record is.
pub const EDIT_FLAGS: usize = 0;
pub const EDIT_WIDTH: usize = 2;
pub const EDIT_LETTER_LIMIT: usize = 4;
pub const EDIT_INDEX: usize = 6;
pub const EDIT_LABEL: usize = 8;
pub const EDIT_TYPED: usize = 12;
pub const EDIT_NEXT: usize = 16;
const EDIT_BYTES: u16 = 0x14;
const TYPED_BYTES: u16 = 0x100;
const MOST_TYPED_LETTERS: i16 = 0xff;
const LABEL_END: &[u8] = b" ";
const WIDEST_LETTER: &[u8] = b"W";

pub(crate) const HAS_LIST_FLAG: i16 = 0x1000;
const ROOM_AROUND_LIST: i16 = 2;
pub(crate) const POPUP_HEAP_KIND: i16 = 9;
const END_OF_TEXT_BYTES: u16 = 1;

/// The last record of a chain in a block, each record holding the place of the next
/// `next_offset` bytes in.
fn last_of_chain(
    arena: &Heap,
    first: Option<usize>,
    next_offset: usize,
    reader: &str,
) -> Option<usize> {
    let mut last = None;
    let mut record = first;
    while let Some(place) = record {
        last = record;
        record = arena.place_at(place + next_offset, reader);
    }
    last
}

/// Takes room from the block for `text`, its ending and `spare_letters` more, and puts
/// the text there.
fn keep_text(arena: &mut Heap, text: &[u8], spare_letters: u16, writer: &str) -> usize {
    let byte_count = (text.len() as u16)
        .wrapping_add(END_OF_TEXT_BYTES)
        .wrapping_add(spare_letters);
    let place = heap_get(arena, byte_count);
    arena.set_text_at(place, text, writer);
    place
}

/// The original's `Popup_item`: adds an item with the given text and id to the end of the
/// popup's items, the first one also becoming the chosen one, and widens the popup's
/// items to fit it. Gives the item's place in the popup's block. The original reads the
/// font through the popup.
pub fn popup_item(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    font: &Font,
    text: &[u8],
    id: i16,
) -> usize {
    const WRITER: &str = "Popup_item";
    let last = last_of_chain(&popup.arena, popup.first_item, ITEM_NEXT, WRITER);
    let item = heap_get(&mut popup.arena, ITEM_BYTES);
    match last {
        Some(last) => {
            popup
                .arena
                .set_place_at(last + ITEM_NEXT, Some(item), WRITER);
            popup
                .arena
                .set_place_at(item + ITEM_PREVIOUS, Some(last), WRITER);
        }
        None => {
            popup.first_item = Some(item);
            popup.chosen_item = Some(item);
            popup.arena.set_place_at(item + ITEM_PREVIOUS, None, WRITER);
        }
    }
    popup.last_item = Some(item);
    popup.arena.set_place_at(item + ITEM_NEXT, None, WRITER);
    let text_place = keep_text(&mut popup.arena, text, SPARE_ITEM_LETTERS, WRITER);
    popup
        .arena
        .set_place_at(item + ITEM_TEXT, Some(text_place), WRITER);
    let flags = if text.is_empty() { GREYED_ITEM_FLAG } else { 0 };
    popup.arena.set_number_at(item + ITEM_FLAGS, flags, WRITER);
    popup.arena.set_number_at(item + ITEM_ID, id, WRITER);
    let width = msget_text_length_1050_8391(system, font, text)
        .wrapping_add(popup_item_x_size(popup))
        .wrapping_add(popup.item_margin);
    popup.item_width = *max_ptr_1050_97d1(&width, &popup.item_width);
    popup
        .arena
        .set_number_at(item + ITEM_INDEX, popup.item_count, WRITER);
    popup.item_count = popup.item_count.wrapping_add(1);
    item
}

/// Where a picture's fields are in its record, and how long the record is.
pub const PICTURE_ID: usize = 0;
pub const PICTURE_FLAGS: usize = 2;
pub const PICTURE_TEXT: usize = 4;
pub const PICTURE_AREA: usize = 8;
pub const PICTURE_SPRITE: usize = 0x10;
pub const PICTURE_NEXT: usize = 0x14;
pub const PICTURE_PREVIOUS: usize = 0x18;
const PICTURE_BYTES: u16 = 0x1c;
/// How wide a picture is before its text.
pub const PICTURE_WIDTH_WITHOUT_TEXT: i16 = 0x20;

/// The area a popup's picture takes, as it was last drawn.
pub(crate) fn picture_area(arena: &Heap, picture: usize, reader: &str) -> Rect {
    let edge = |index: usize| arena.number_at(picture + PICTURE_AREA + 2 * index, reader);
    Rect {
        left: edge(0),
        top: edge(1),
        right: edge(2),
        bottom: edge(3),
    }
}

pub(crate) fn set_picture_area(arena: &mut Heap, picture: usize, area: &Rect, writer: &str) {
    let edges = [area.left, area.top, area.right, area.bottom];
    for (index, edge) in edges.into_iter().enumerate() {
        arena.set_number_at(picture + PICTURE_AREA + 2 * index, edge, writer);
    }
}

/// The original's `Popup_sprite`: adds a picture, with an id and a text if one is given,
/// to the end of the popup's pictures, the first one also becoming the chosen one, and
/// widens the popup's pictures to fit it. The first picture's previous is kept as the
/// last. Gives the picture's place in the popup's block.
pub fn popup_sprite(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    sprite: FarPointer,
    id: i16,
    text: Option<&[u8]>,
) -> usize {
    const WRITER: &str = "Popup_sprite";
    let last = last_of_chain(&popup.arena, popup.first_picture, PICTURE_NEXT, WRITER);
    let picture = heap_get(&mut popup.arena, PICTURE_BYTES);
    match (last, popup.first_picture) {
        (Some(last), Some(first)) => {
            let arena = &mut popup.arena;
            arena.set_place_at(last + PICTURE_NEXT, Some(picture), WRITER);
            arena.set_place_at(picture + PICTURE_PREVIOUS, Some(last), WRITER);
            arena.set_place_at(first + PICTURE_PREVIOUS, Some(picture), WRITER);
        }
        _ => {
            popup.first_picture = Some(picture);
            popup.chosen_picture = Some(picture);
            popup
                .arena
                .set_place_at(picture + PICTURE_PREVIOUS, None, WRITER);
        }
    }
    let arena = &mut popup.arena;
    arena.set_place_at(picture + PICTURE_NEXT, None, WRITER);
    arena.set_number_at(picture + PICTURE_FLAGS, 0, WRITER);
    arena.set_far_pointer_at(picture + PICTURE_SPRITE, sprite, WRITER);
    let mut width = PICTURE_WIDTH_WITHOUT_TEXT;
    let text_place = text.map(|text| keep_text(&mut popup.arena, text, 0, WRITER));
    popup
        .arena
        .set_place_at(picture + PICTURE_TEXT, text_place, WRITER);
    if let Some(text) = text {
        width = width
            .wrapping_add(msget_text_length_1050_8391(system, &popup.font, text))
            .wrapping_add(popup.horizontal_gap);
    }
    popup.arena.set_number_at(picture + PICTURE_ID, id, WRITER);
    popup.picture_width = *max_ptr_1050_97d1(&width, &popup.picture_width);
    popup.picture_count = popup.picture_count.wrapping_add(1);
    picture
}

/// Set in a popup's flags by `Popup_check`, for one with items that can be checked.
const HAS_CHECKS_FLAGS: i16 = 5;

/// The original's `Popup_check`: adds an item that can be checked, checked already when
/// `checked` is not nought. Gives the item's place in the popup's block. The original
/// reads the font through the popup.
pub fn popup_check(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    font: &Font,
    text: &[u8],
    id: i16,
    checked: i16,
) -> usize {
    popup.flags |= HAS_CHECKS_FLAGS;
    let item = popup_item(system, popup, font, text, id);
    if checked != 0 {
        let flags = popup.arena.number_at(item + ITEM_FLAGS, "Popup_check");
        popup
            .arena
            .set_number_at(item + ITEM_FLAGS, flags | CHECKED_ITEM_FLAG, "Popup_check");
    }
    item
}

/// Clears `flag` in every item of the popup.
fn clear_flag_of_every_item(popup: &mut Popup, flag: i16, writer: &str) {
    let mut item = popup.first_item;
    while let Some(place) = item {
        let flags = popup.arena.number_at(place + ITEM_FLAGS, writer);
        popup
            .arena
            .set_number_at(place + ITEM_FLAGS, flags & !flag, writer);
        item = popup.arena.place_at(place + ITEM_NEXT, writer);
    }
}

/// The original's `clear_list_bit_1`: makes every item of the popup one that can be
/// chosen.
pub fn clear_list_bit_1(popup: &mut Popup) {
    clear_flag_of_every_item(popup, GREYED_ITEM_FLAG, "clear_list_bit_1");
}

/// The original's `clear_list_bit_2`: marks no item of the popup as hilited.
pub fn clear_list_bit_2(popup: &mut Popup) {
    clear_flag_of_every_item(popup, HILITED_ITEM_FLAG, "clear_list_bit_2");
}

/// The original's `list_find_by_field6`: the place of the first of the popup's boxes for
/// typing in that was added as the `index`th, counting from nought, if there is one.
pub fn list_find_by_field6(popup: &Popup, index: i16) -> Option<usize> {
    const READER: &str = "list_find_by_field6";
    let mut edit = popup.first_edit;
    while let Some(place) = edit {
        if popup.arena.number_at(place + EDIT_INDEX, READER) == index {
            return edit;
        }
        edit = popup.arena.place_at(place + EDIT_NEXT, READER);
    }
    None
}

/// The original's `Popup_find_item`: the place of the first of the popup's items with
/// the given id, if any has it.
pub fn popup_find_item(popup: &Popup, id: i16) -> Option<usize> {
    const READER: &str = "Popup_find_item";
    let mut item = popup.first_item;
    while let Some(place) = item {
        if popup.arena.number_at(place + ITEM_ID, READER) == id {
            return item;
        }
        item = popup.arena.place_at(place + ITEM_NEXT, READER);
    }
    None
}

/// Sets or clears `flag` in the first of the popup's items with the given id, if any has
/// it.
fn set_item_flag(popup: &mut Popup, id: i16, flag: i16, is_set: bool, writer: &str) {
    let Some(item) = popup_find_item(popup, id) else {
        return;
    };
    let flags = popup.arena.number_at(item + ITEM_FLAGS, writer);
    let changed_flags = if is_set { flags | flag } else { flags & !flag };
    popup
        .arena
        .set_number_at(item + ITEM_FLAGS, changed_flags, writer);
}

/// The original's `Popup_grey`: makes the item with the given id one that cannot be
/// chosen when `greyed` is not nought, and one that can when it is.
pub fn popup_grey(popup: &mut Popup, id: i16, greyed: i16) {
    set_item_flag(popup, id, GREYED_ITEM_FLAG, greyed != 0, "Popup_grey");
}

/// The original's `Popup_hilite`: marks the item with the given id as hilited when
/// `hilited` is not nought, and as not when it is.
pub fn popup_hilite(popup: &mut Popup, id: i16, hilited: i16) {
    set_item_flag(popup, id, HILITED_ITEM_FLAG, hilited != 0, "Popup_hilite");
}

/// The original's `Popup_set_check`: checks the item with the given id when `checked` is
/// not nought, and unchecks it when it is.
pub fn popup_set_check(popup: &mut Popup, id: i16, checked: i16) {
    set_item_flag(
        popup,
        id,
        CHECKED_ITEM_FLAG,
        checked != 0,
        "Popup_set_check",
    );
}

/// The original's `Popup_get_check`: 1 when the item with the given id is checked, 0
/// when it is not or no item has the id.
pub fn popup_get_check(popup: &Popup, id: i16) -> i16 {
    let Some(item) = popup_find_item(popup, id) else {
        return 0;
    };
    let flags = popup.arena.number_at(item + ITEM_FLAGS, "Popup_get_check");
    i16::from(flags & CHECKED_ITEM_FLAG != 0)
}

/// The original's `Popup_set_active`: makes the item with the given id the chosen one,
/// or none the chosen one when no item has the id.
pub fn popup_set_active(popup: &mut Popup, id: i16) {
    popup.chosen_item = popup_find_item(popup, id);
}

/// The text of a line without its marks, and the flag the marks set.
fn unmarked_line(text: &[u8]) -> (&[u8], i16) {
    match text {
        [LINE_MARK, LINE_MARK, rest @ ..] => (rest, TWICE_MARKED_LINE_FLAG),
        [LINE_MARK, rest @ ..] => (rest, ONCE_MARKED_LINE_FLAG),
        _ => (text, 0),
    }
}

/// The original's `Popup_string`: adds a line of text to the end of the popup's lines.
/// A line that starts with one or two `^` loses them and sets one of the popup's flags.
/// Gives the line's place in the popup's block.
pub fn popup_string(popup: &mut Popup, text: &[u8]) -> usize {
    const WRITER: &str = "Popup_string";
    let last = last_of_chain(&popup.arena, popup.first_line, LINE_NEXT, WRITER);
    let line = heap_get(&mut popup.arena, LINE_BYTES);
    match last {
        Some(last) => popup
            .arena
            .set_place_at(last + LINE_NEXT, Some(line), WRITER),
        None => popup.first_line = Some(line),
    }
    popup.arena.set_place_at(line + LINE_NEXT, None, WRITER);
    popup.arena.set_number_at(line + LINE_FLAGS, 0, WRITER);
    let (shown_text, flag) = unmarked_line(text);
    popup.flags |= flag;
    let text_place = keep_text(&mut popup.arena, shown_text, 0, WRITER);
    popup
        .arena
        .set_place_at(line + LINE_TEXT, Some(text_place), WRITER);
    popup.line_count = popup.line_count.wrapping_add(1);
    line
}

/// The original's `Popup_set_title`: keeps `title` in the popup's block as its title.
pub fn popup_set_title(popup: &mut Popup, title: &[u8]) {
    popup.title = Some(keep_text(&mut popup.arena, title, 0, "Popup_set_title"));
}

/// The original's `Popup_button`: gives the popup one more button of its own with the
/// given label, unless it has three already.
///
/// Panics when the popup counts fewer than no such buttons: the original would put the
/// label's place before the three it keeps.
pub fn popup_button(popup: &mut Popup, label: &[u8]) {
    if popup.extra_button_count >= EXTRA_BUTTON_LIMIT as i16 {
        return;
    }
    let button = usize::try_from(popup.extra_button_count).unwrap_or_else(|_| {
        panic!(
            "Popup_button writes label {} of the {EXTRA_BUTTON_LIMIT} a popup keeps",
            popup.extra_button_count
        )
    });
    let label_place = keep_text(&mut popup.arena, label, 0, "Popup_button");
    popup.extra_button_labels[button] = Some(label_place);
    popup.extra_button_count += 1;
}

/// Puts the first `letter_limit` letters of `text` where a box keeps what is typed, with
/// zero bytes up to the limit and one after it, as the original's bounded copy does.
fn keep_typed_text(arena: &mut Heap, typed: usize, text: &[u8], letter_limit: i16, writer: &str) {
    let letter_limit = usize::try_from(letter_limit).unwrap_or_else(|_| {
        panic!("{writer} copies {letter_limit} letters into a box for typing in")
    });
    let kept = &text[..text.len().min(letter_limit)];
    arena.clear_bytes_at(typed, letter_limit + 1, writer);
    arena.set_text_at(typed, kept, writer);
}

/// The original's `Popup_edit`: adds a box for typing in to the end of the popup's boxes,
/// with a label before it, room for `letter_limit` letters (255 at most) and, if given,
/// text already in it, and widens the popup's labels and boxes to fit. Gives the box's
/// place in the popup's block. The original reads the font through the popup.
///
/// Panics when text is given with a limit below nought: the original would copy letters
/// without end.
pub fn popup_edit(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    font: &Font,
    label: &[u8],
    text: Option<&[u8]>,
    letter_limit: i16,
) -> usize {
    const WRITER: &str = "Popup_edit";
    let last = last_of_chain(&popup.arena, popup.first_edit, EDIT_NEXT, WRITER);
    let edit = heap_get(&mut popup.arena, EDIT_BYTES);
    match last {
        Some(last) => popup
            .arena
            .set_place_at(last + EDIT_NEXT, Some(edit), WRITER),
        None => popup.first_edit = Some(edit),
    }
    popup.arena.set_place_at(edit + EDIT_NEXT, None, WRITER);
    popup.arena.set_number_at(edit + EDIT_FLAGS, 0, WRITER);

    let ended_label = [label, LABEL_END].concat();
    let label_place = keep_text(&mut popup.arena, &ended_label, 0, WRITER);
    popup
        .arena
        .set_place_at(edit + EDIT_LABEL, Some(label_place), WRITER);
    let label_width = msget_text_length_1050_8391(system, font, &ended_label)
        .wrapping_add(msget_text_length_1050_8391(system, font, LABEL_END));
    popup.label_width = *max_ptr_1050_97d1(&popup.label_width, &label_width);

    let letter_limit = *min_ptr_1050_979f(&MOST_TYPED_LETTERS, &letter_limit);
    popup
        .arena
        .set_number_at(edit + EDIT_LETTER_LIMIT, letter_limit, WRITER);
    let typed = heap_get(&mut popup.arena, TYPED_BYTES);
    popup
        .arena
        .set_place_at(edit + EDIT_TYPED, Some(typed), WRITER);
    let box_width =
        msget_text_length_1050_8391(system, font, WIDEST_LETTER).wrapping_mul(letter_limit);
    popup
        .arena
        .set_number_at(edit + EDIT_WIDTH, box_width, WRITER);
    let labelled_width = popup.label_width.wrapping_add(box_width);
    popup.edit_width = *max_ptr_1050_97d1(&popup.edit_width, &labelled_width);

    match text {
        Some(text) => keep_typed_text(&mut popup.arena, typed, text, letter_limit, WRITER),
        None => popup.arena.set_text_at(typed, b"", WRITER),
    }
    popup
        .arena
        .set_number_at(edit + EDIT_INDEX, popup.edit_count, WRITER);
    popup.edit_count = popup.edit_count.wrapping_add(1);
    edit
}

/// The original's `Popup_set_heap`: gives the popup a new, empty block of `size` bytes in
/// place of the one it has.
pub fn popup_set_heap(popup: &mut Popup, size: u16) {
    heap_destroy(&mut popup.arena);
    heap_create(&mut popup.arena, POPUP_HEAP_KIND, size);
}

/// The original's `Popup_set_list`: makes the popup one that shows a list `rows` lines
/// tall and `width` wide. The original reads the font through the popup.
pub fn popup_set_list(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    font: &Font,
    rows: i16,
    width: i16,
) {
    popup.flags |= HAS_LIST_FLAG;
    popup.list_width = width;
    popup.list_rows = rows;
    popup.list_height = msget_line_height_1050_834b(system, font)
        .wrapping_mul(rows)
        .wrapping_add(ROOM_AROUND_LIST);
}
