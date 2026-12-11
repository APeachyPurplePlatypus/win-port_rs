//! The labels of a popup's three buttons, which the game's texts may replace.

use crate::game::Game;
use crate::host::Resources;
use crate::text::{place_of_string, TextPlace};
use crate::text_reader::{text_open, text_string, TEXT_OPENED};

pub const POPUP_LABEL_COUNT: usize = 3;

/// The labels before the game's texts are read, as the program file holds them: the
/// letter after the tilde is the button's key.
pub const DEFAULT_POPUP_LABELS: [TextPlace; POPUP_LABEL_COUNT] = [
    TextPlace::Fixed(b"~OK"),
    TextPlace::Fixed(b"~Help"),
    TextPlace::Fixed(b"~Cancel"),
];

/// The group of the game's texts that holds the labels.
const POPUP_LABELS_GROUP: &[u8] = b"POPUPS";

/// The original's `load_popup_labels`: reads the first three lines of the texts' popup
/// group into the text pool and makes them the labels, keeping the number of each. Where
/// the group cannot be opened the labels stay as they were.
pub fn load_popup_labels(game: &mut Game, resources: &mut impl Resources) {
    if text_open(&mut game.text_reader, resources, Some(POPUP_LABELS_GROUP)) != TEXT_OPENED {
        return;
    }
    for label in 0..POPUP_LABEL_COUNT {
        let number = text_string(&mut game.text_reader, &mut game.text_pool);
        game.popup_label_numbers[label] = number;
        game.popup_labels[label] = place_of_string(&game.text_pool, number);
    }
}
