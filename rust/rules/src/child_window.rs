//! What the game's child windows (the map, a colony, Europe) keep besides their picture.

use crate::game::Game;
use crate::map_view::MapView;
use crate::nation::NationTable;
use crate::text::{
    say_bucks, strings, terminated_text, write_decimal, TextPool, LONGEST_NUMBER_BYTES,
};
use crate::treasury::check_gold;

pub const OWN_MESSAGE_BYTES: usize = 0xa0;
const TERMINATOR: u8 = 0;
const WORD_GAP: &[u8] = b" ";

/// The line a child window shows as its own message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnMessage {
    /// The text, ended by a zero byte.
    pub text: [u8; OWN_MESSAGE_BYTES],
    pub is_active: bool,
    pub kind: u8,
}

impl OwnMessage {
    pub const BLANK: OwnMessage = OwnMessage {
        text: [0; OWN_MESSAGE_BYTES],
        is_active: false,
        kind: 0,
    };

    fn length(&self, routine: &str) -> usize {
        self.text
            .iter()
            .position(|byte| *byte == TERMINATOR)
            .unwrap_or_else(|| panic!("{routine} finds no end to the window's own message"))
    }

    fn append(&mut self, addition: &[u8], routine: &str) {
        let start = self.length(routine);
        let end = start + addition.len();
        assert!(
            end < OWN_MESSAGE_BYTES,
            "{routine} would write byte {end} of an own message that holds {OWN_MESSAGE_BYTES}"
        );
        self.text[start..end].copy_from_slice(addition);
        self.text[end] = TERMINATOR;
    }
}

/// The original's `ColChild_CancelMessage`: the window has no message of its own any more.
pub fn col_child_cancel_message(message: &mut OwnMessage, _unused: i16) {
    message.is_active = false;
    message.kind = 0;
    message.text[0] = TERMINATOR;
}

/// The original's `ColChild_ActivateMessage`: the window has a message of its own, of the
/// given kind. Only the kind's low byte is kept.
pub fn col_child_activate_message(message: &mut OwnMessage, kind: i16, _unused: i32) {
    message.is_active = true;
    message.kind = kind as u8;
}

/// The original's `ColChild_AddStringToMessage`: adds a text and a space to the window's own
/// message. `addition` is the text without its terminator.
pub fn col_child_add_string_to_message(message: &mut OwnMessage, addition: &[u8]) {
    const ROUTINE: &str = "ColChild_AddStringToMessage";
    message.append(addition, ROUTINE);
    message.append(WORD_GAP, ROUTINE);
}

/// The original's `ColChild_BackspaceMessage`: takes the last character off the window's
/// own message, if it has one.
pub fn col_child_backspace_message(message: &mut OwnMessage) {
    let length = message.length("ColChild_BackspaceMessage");
    if length != 0 {
        message.text[length - 1] = TERMINATOR;
    }
}

/// What the map window keeps about how the map is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapWindow {
    /// How far the map is zoomed: nought for squares of the size they are stored at.
    pub zoom: i16,
    /// The square drawn in the middle of the window's frame.
    pub center_column: i16,
    pub center_row: i16,
}

/// The original's `MapWin_GetZoom`: how far the map is zoomed.
pub fn map_win_get_zoom(window: &MapWindow) -> i16 {
    window.zoom
}

pub(crate) const EIGHTHS_AT_NO_ZOOM: i16 = 8;
pub(crate) const EIGHTHS_IN_A_WHOLE: i16 = 8;
const SQUARE_SIZE_SHIFT: u32 = 5;

/// The original's `MapWin_TileSize`: how many screen dots a map square is across at the
/// window's zoom. Each step of zoom adds an eighth of the size at no zoom.
pub fn map_win_tile_size(window: &MapWindow) -> i16 {
    let eighths = window.zoom.wrapping_add(EIGHTHS_AT_NO_ZOOM);
    eighths.wrapping_shl(SQUARE_SIZE_SHIFT) / EIGHTHS_IN_A_WHOLE
}

/// The original's `ColChild_AddToMessage`: adds the stored text with the given number to
/// the message, and a space after it.
pub fn col_child_add_to_message(message: &mut OwnMessage, texts: &TextPool, number: i16) {
    col_child_add_string_to_message(message, strings(texts, number));
}

/// The original's `ColChild_AddNumberToMessage`: adds a number in decimal digits to the
/// message, and a space after it.
pub fn col_child_add_number_to_message(message: &mut OwnMessage, number: i16) {
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let digits = write_decimal(i32::from(number), &mut number_bytes);
    col_child_add_string_to_message(message, digits);
}

/// Which ninth of a map square a point of the window is in. A square is cut in thirds each
/// way; the outer ninths are numbered clockwise from the top one, as the directions are.
pub mod square_part {
    pub const CENTRE: i16 = 0;
    pub const TOP: i16 = 1;
    pub const TOP_RIGHT: i16 = 2;
    pub const RIGHT: i16 = 3;
    pub const BOTTOM_RIGHT: i16 = 4;
    pub const BOTTOM: i16 = 5;
    pub const BOTTOM_LEFT: i16 = 6;
    pub const LEFT: i16 = 7;
    pub const TOP_LEFT: i16 = 8;
}

const THIRDS_OF_A_SQUARE: i16 = 3;

/// The parts of a square, by the third across and then the third down a point is in.
const PARTS_BY_THIRD: [[i16; 3]; 3] = [
    [
        square_part::TOP_LEFT,
        square_part::LEFT,
        square_part::BOTTOM_LEFT,
    ],
    [square_part::TOP, square_part::CENTRE, square_part::BOTTOM],
    [
        square_part::TOP_RIGHT,
        square_part::RIGHT,
        square_part::BOTTOM_RIGHT,
    ],
];

/// The square of the map under a point of the map window, and the part of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointedSquare {
    pub column: i16,
    pub row: i16,
    /// One of [`square_part`].
    pub part: i16,
}

/// The original's `MapWin_WinPos2MapPos`: the map square under a point of the map window,
/// counted from the first square the window shows, and which ninth of that square the
/// point is in. A point past the first two thirds, or before the square, counts as in the
/// last third.
pub fn map_win_win_pos2_map_pos(
    window: &MapWindow,
    view: &MapView,
    x: i16,
    y: i16,
) -> PointedSquare {
    let square_size = map_win_tile_size(window);
    assert!(
        square_size != 0,
        "MapWin_WinPos2MapPos divides by a square size of 0 at zoom {}",
        window.zoom
    );
    let third_size = square_size / THIRDS_OF_A_SQUARE;
    let (squares_across, third_across) = square_and_third(x, square_size, third_size);
    let (squares_down, third_down) = square_and_third(y, square_size, third_size);
    PointedSquare {
        column: view.first_column.wrapping_add(squares_across),
        row: view.first_row.wrapping_add(squares_down),
        part: PARTS_BY_THIRD[third_across][third_down],
    }
}

/// How many whole squares lie before a distance along the window, and which third of the
/// next square the distance ends in.
fn square_and_third(distance: i16, square_size: i16, third_size: i16) -> (i16, usize) {
    const LAST_THIRD: usize = 2;

    let whole_squares = distance / square_size;
    let into_square = distance.wrapping_sub(whole_squares.wrapping_mul(square_size));
    let third = match into_square / third_size {
        0 => 0,
        1 => 1,
        _ => LAST_THIRD,
    };
    (whole_squares, third)
}

/// The original's `ColChild_AddBucksToMessage`: adds an amount of gold to the message, and
/// a space after it.
pub fn col_child_add_bucks_to_message(message: &mut OwnMessage, amount: i32) {
    const ROUTINE: &str = "ColChild_AddBucksToMessage";
    const AMOUNT_LINE_BYTES: usize = 0x14;

    let mut amount_line = [TERMINATOR; AMOUNT_LINE_BYTES];
    say_bucks(&mut amount_line, amount);
    let amount_text = terminated_text(&amount_line, 0, ROUTINE);
    col_child_add_string_to_message(message, amount_text);
}

/// The two numbers a kind of message is given by `ColChild_GetMessageColors`. The 1995
/// program fetches them for every message it shows and then uses neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageColors {
    pub first: i16,
    pub second: i16,
}

/// The original's `ColChild_GetMessageColors`: the two numbers of a kind of message. A
/// kind it does not know has those of kind 0.
pub fn col_child_get_message_colors(kind: i16) -> MessageColors {
    const SECOND_OF_EVERY_KIND: i16 = 0x22;

    let first = match kind {
        1 | 2 => 0x95,
        3 => 0x0c,
        _ => 0x44,
    };
    MessageColors {
        first,
        second: SECOND_OF_EVERY_KIND,
    }
}

/// The original's `ColChild_AddLongToMessage`: adds a 32-bit number in decimal digits to
/// the message, and a space after it.
pub fn col_child_add_long_to_message(message: &mut OwnMessage, number: i32) {
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let digits = write_decimal(number, &mut number_bytes);
    col_child_add_string_to_message(message, digits);
}

/// The original's `ColChild_AddMyBucksToMessage`: adds the gold a power has to the
/// message, and a space after it.
pub fn col_child_add_my_bucks_to_message(
    message: &mut OwnMessage,
    nations: &NationTable,
    nation: i16,
) {
    col_child_add_bucks_to_message(message, check_gold(nations, nation));
}

/// The original's `ColChild_CancelIfActive`: cancels the message when one is showing, and
/// says whether it did.
pub fn col_child_cancel_if_active(message: &mut OwnMessage) -> i16 {
    if !message.is_active {
        return 0;
    }
    col_child_cancel_message(message, 0);
    1
}

/// The number of the stored text for a word of a table of words.
///
/// Panics, naming `routine`, for a word outside the table: the original reads whatever
/// lies beside it, and no routine has been shown to do so.
pub(crate) fn text_number_of_word(words: &[i16], word: i16, routine: &str) -> i16 {
    usize::try_from(word)
        .ok()
        .and_then(|word| words.get(word).copied())
        .unwrap_or_else(|| panic!("{routine} reads word {word} of a table of {}", words.len()))
}

/// The original's `viceroy_message`: adds one of the game's miscellaneous words to the map
/// window's message, and a space after it.
pub fn viceroy_message(game: &mut Game, word: i16) {
    let text_number = text_number_of_word(&game.misc_words, word, "viceroy_message");
    col_child_add_to_message(&mut game.map_window_message, &game.text_pool, text_number);
}

/// The original's `colony_message`: adds one of the colony screen's words to the colony
/// window's message, and a space after it.
pub fn colony_message(game: &mut Game, word: i16) {
    let text_number = text_number_of_word(&game.colony_message_words, word, "colony_message");
    col_child_add_to_message(
        &mut game.colony_window_message,
        &game.text_pool,
        text_number,
    );
}
