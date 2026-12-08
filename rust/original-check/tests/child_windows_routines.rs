//! What the game's child windows keep besides their picture changes as in the original:
//! their own message, and the map window's zoom.

use colonization_rules::child_window::{
    col_child_activate_message, col_child_add_string_to_message, col_child_backspace_message,
    col_child_cancel_message, map_win_get_zoom, map_win_tile_size, MapWindow, OwnMessage,
    OWN_MESSAGE_BYTES,
};
use original_check::assert_matches_original;

const ADDITION_BYTES: usize = 16;
const MESSAGES: [&[u8]; 4] = [
    b"",
    b"x",
    b"Sell furs ",
    b"a message with several words in it",
];
const ADDITIONS: [&[u8]; 4] = [b"", b"y", b"100", b"fifteen letters"];
const KINDS: [u8; 3] = [0, 1, 0xfe];
const NUMBERS: [i16; 5] = [0, 1, 7, 0x1ff, -2];

/// A message followed by its terminator and then by bytes that are not zero, so that a
/// routine that writes past the text shows.
fn own_message(text: &[u8], is_active: bool, kind: u8) -> OwnMessage {
    let mut message = OwnMessage {
        text: std::array::from_fn(|position| 0x80 | position as u8),
        is_active,
        kind,
    };
    message.text[..text.len()].copy_from_slice(text);
    message.text[text.len()] = 0;
    message
}

fn extend_with_message(bytes: &mut Vec<u8>, message: &OwnMessage) {
    bytes.extend(message.text);
    bytes.push(u8::from(message.is_active));
    bytes.push(message.kind);
}

/// Each message, active and not, of each kind, with each number and each text a routine
/// may be given.
fn assert_message_routine_matches(
    routine: &str,
    ported_routine: impl Fn(&mut OwnMessage, i16, &[u8]),
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in MESSAGES {
        for is_active in [false, true] {
            for kind in KINDS {
                for number in NUMBERS {
                    for addition in ADDITIONS {
                        let mut message = own_message(text, is_active, kind);
                        extend_with_message(&mut oracle_input, &message);
                        oracle_input.extend(number.to_le_bytes());
                        let mut addition_bytes = [0u8; ADDITION_BYTES];
                        addition_bytes[..addition.len()].copy_from_slice(addition);
                        oracle_input.extend(addition_bytes);
                        ported_routine(&mut message, number, addition);
                        extend_with_message(&mut ported_results, &message);
                    }
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn col_child_cancel_message_matches_the_original() {
    assert_message_routine_matches("ColChild_CancelMessage", |message, number, _| {
        col_child_cancel_message(message, number)
    });
}

#[test]
fn col_child_activate_message_matches_the_original() {
    assert_message_routine_matches("ColChild_ActivateMessage", |message, number, _| {
        col_child_activate_message(message, number, 0)
    });
}

#[test]
fn col_child_add_string_to_message_matches_the_original() {
    assert_message_routine_matches("ColChild_AddStringToMessage", |message, _, addition| {
        col_child_add_string_to_message(message, addition)
    });
}

#[test]
fn col_child_backspace_message_matches_the_original() {
    assert_message_routine_matches("ColChild_BackspaceMessage", |message, _, _| {
        col_child_backspace_message(message)
    });
}

#[test]
#[should_panic(expected = "ColChild_AddStringToMessage would write byte 160")]
fn a_text_that_does_not_fit_the_own_message_is_refused() {
    let mut message = own_message(&[b'a'; OWN_MESSAGE_BYTES - 2], true, 0);
    col_child_add_string_to_message(&mut message, b"b");
}

/// Zooms a window has, zooms below nought, and the furthest either way whose size still
/// fits 16 bits before it is divided: past those the 1995 program wraps and the oracle's
/// wider `int` does not, so they are left to the test below.
const ZOOMS: [i16; 14] = [-1032, -1031, -100, -9, -8, -7, -1, 0, 1, 2, 3, 8, 100, 1015];

fn assert_zoom_routine_matches(routine: &str, ported_routine: fn(&MapWindow) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for zoom in ZOOMS {
        oracle_input.extend(zoom.to_le_bytes());
        ported_results.extend(ported_routine(&MapWindow { zoom }).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn map_win_get_zoom_matches_the_original() {
    assert_zoom_routine_matches("MapWin_GetZoom", map_win_get_zoom);
}

#[test]
fn map_win_tile_size_matches_the_original() {
    assert_zoom_routine_matches("MapWin_TileSize", map_win_tile_size);
}

#[test]
fn map_win_tile_size_wraps_in_16_bits() {
    const ZOOM_WHOSE_SIZE_WRAPS: i16 = 1016;
    let window = MapWindow {
        zoom: ZOOM_WHOSE_SIZE_WRAPS,
    };
    assert_eq!(map_win_tile_size(&window), i16::MIN / 8);
}
