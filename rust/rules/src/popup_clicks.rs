//! What a click on a popup's list answers.

use crate::game::Game;
use crate::popup::{popup_done, Popup};
use crate::popup_lists::{ITEM_ID, ITEM_NEXT};

/// The answer of a popup given no item.
const NO_ITEM_ANSWER: i16 = -1;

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
    popup.result = item_at(popup, position, ROUTINE).map_or(NO_ITEM_ANSWER, |item| {
        popup
            .arena
            .number_at(item + ITEM_ID, ROUTINE)
            .wrapping_add(1)
    });
    popup_done(game, popup);
}
