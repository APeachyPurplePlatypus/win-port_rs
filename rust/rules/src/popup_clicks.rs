//! What a click on a popup's list or on one of its buttons answers.

use crate::control::get_cur_item_1050_848f;
use crate::game::Game;
use crate::popup::{popup_done, ButtonSlot, Popup, HELP_FLAG};
use crate::popup_lists::{HAS_LIST_FLAG, ITEM_ID, ITEM_NEXT};

/// The answer of a popup given no item.
const NO_ITEM_ANSWER: i16 = -1;
/// The answer of a popup answered with a button and no item.
const BUTTON_ANSWER: i16 = 0;
/// The id of the first of a popup's own buttons; the others follow it in turn.
const FIRST_BUTTON_ID: i16 = 100;
/// What a popup's own button does.
const OK_COMMAND: i16 = 0;
const HELP_COMMAND: i16 = 1;
const CANCEL_COMMAND: i16 = 2;
/// Set in a popup's flags when its items are check boxes, each answering for itself.
const CHECK_BOXES_FLAG: i16 = 4;

/// The place of the popup's item at `position`, counted from 0, if it has one there.
fn item_at(popup: &Popup, position: i16, reader: &str) -> Option<usize> {
    let position = usize::try_from(position).ok()?;
    let mut item = popup.first_item;
    for _ in 0..position {
        item = popup.arena.place_at(item? + ITEM_NEXT, reader);
    }
    item
}

/// The original's `radio_double_click`: a double click on the current popup's list
/// answers it with the item clicked, as its id and one more, or with no item where none
/// is at that position. Without a current popup it does nothing.
pub fn radio_double_click(game: &mut Game, popup: Option<&mut Popup>, position: i16) {
    const ROUTINE: &str = "radio_double_click";

    let Some(popup) = popup else {
        return;
    };
    popup.result = item_at(popup, position, ROUTINE)
        .map_or(NO_ITEM_ANSWER, |item| answer_of_item(popup, item, ROUTINE));
    popup_done(game, popup);
}

/// The answer that chooses an item: its id and one more.
fn answer_of_item(popup: &Popup, item: usize, reader: &str) -> i16 {
    popup
        .arena
        .number_at(item + ITEM_ID, reader)
        .wrapping_add(1)
}

fn button_at(popup: &Popup, slot: i16, reader: &str) -> ButtonSlot {
    usize::try_from(slot)
        .ok()
        .and_then(|slot| popup.buttons.get(slot))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "{reader} reads button slot {slot} of {}",
                popup.buttons.len()
            )
        })
}

/// What the button pressed does. A button past the popup's own is one of the others, which
/// is noted, and answers as the OK button does.
fn command_of_button(popup: &mut Popup, slot: i16, reader: &str) -> i16 {
    if popup.button_count <= slot {
        popup.extra_button_chosen = slot.wrapping_sub(popup.button_count).wrapping_add(1);
        OK_COMMAND
    } else {
        button_at(popup, slot, reader).command
    }
}

/// Whether the popup's items are chosen with its radio buttons.
fn items_are_chosen_by_radio(popup: &Popup) -> bool {
    popup.item_count != 0 && popup.flags & (CHECK_BOXES_FLAG | HAS_LIST_FLAG) == 0
}

/// The answer of a button that does not cancel: nought where the popup has no pictures to
/// choose from, then the item its radio buttons choose, where they choose one.
fn answer_without_cancelling(popup: &mut Popup, reader: &str) {
    if popup.picture_count <= 1 || popup.item_count != 0 {
        popup.result = BUTTON_ANSWER;
    }
    if !items_are_chosen_by_radio(popup) {
        return;
    }
    let radios = popup
        .radios
        .as_ref()
        .unwrap_or_else(|| panic!("{reader} reads the radio buttons of a popup with none"));
    if let Some(item) = item_at(popup, get_cur_item_1050_848f(&radios.part), reader) {
        popup.result = answer_of_item(popup, item, reader);
    }
}

/// The original's `button_click`: a button of the current popup pressed. Cancel answers it
/// with no item; the others answer it with the item its radio buttons choose, if they
/// choose one, help asking for help besides. Without a current popup it does nothing.
pub fn button_click(game: &mut Game, popup: Option<&mut Popup>, id: i16) {
    const ROUTINE: &str = "button_click";

    let Some(popup) = popup else {
        return;
    };
    let command = command_of_button(popup, id.wrapping_sub(FIRST_BUTTON_ID), ROUTINE);
    if command == HELP_COMMAND {
        popup.flags |= HELP_FLAG;
    }
    if command == CANCEL_COMMAND {
        popup.result = NO_ITEM_ANSWER;
    } else {
        answer_without_cancelling(popup, ROUTINE);
    }
    popup_done(game, popup);
}
