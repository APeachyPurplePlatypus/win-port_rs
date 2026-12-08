//! What the game's child windows keep besides their picture changes as in the original:
//! their own message, and the map window's zoom.

use colonization_rules::child_window::{
    col_child_activate_message, col_child_add_bucks_to_message, col_child_add_long_to_message,
    col_child_add_my_bucks_to_message, col_child_add_number_to_message,
    col_child_add_string_to_message, col_child_add_to_message, col_child_backspace_message,
    col_child_cancel_if_active, col_child_cancel_message, col_child_get_message_colors,
    map_win_get_zoom, map_win_tile_size, map_win_win_pos2_map_pos, MapWindow, OwnMessage,
    OWN_MESSAGE_BYTES,
};
use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::map_view::MapView;
use colonization_rules::text::TextPool;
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
const NUMBERS: [i16; 9] = [0, 1, 7, 0x1ff, -2, 10, -10, i16::MAX, i16::MIN];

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
fn col_child_add_number_to_message_matches_the_original() {
    assert_message_routine_matches("ColChild_AddNumberToMessage", |message, number, _| {
        col_child_add_number_to_message(message, number)
    });
}

const TEXT_POOL_BYTES: usize = 32;
/// What the oracle's runner puts where a number past the count is answered from.
const BEYOND_COUNT_TEXT: [u8; 5] = *b"none\0";
/// Where the stored texts end: texts of several lengths, an empty one, and the last one
/// ending in the pool's last byte.
const STORED_TEXT_ENDS: [usize; 5] = [4, 5, 13, 20, 31];

fn text_pool(count: i16) -> TextPool {
    let mut stored: Vec<u8> = (0..TEXT_POOL_BYTES)
        .map(|position| b'A' + position as u8)
        .collect();
    for end in STORED_TEXT_ENDS {
        stored[end] = 0;
    }
    TextPool {
        heap: Heap::locked_over(stored),
        count,
        beyond_count_text: BEYOND_COUNT_TEXT,
    }
}

/// Each stored text and the numbers past the count, for a count that is the number of
/// stored texts and for smaller ones, added to each message.
///
/// Left out: a number that is neither past the count nor that of a stored text, where
/// `strings` leaves the pool.
#[test]
fn col_child_add_to_message_matches_the_original() {
    let stored_texts = STORED_TEXT_ENDS.len() as i16;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in MESSAGES {
        for count in [0, 2, stored_texts] {
            for number in 0..=stored_texts + 1 {
                if number <= count && number >= stored_texts {
                    continue;
                }
                let texts = text_pool(count);
                let mut message = own_message(text, true, 1);
                extend_with_message(&mut oracle_input, &message);
                oracle_input.extend(number.to_le_bytes());
                oracle_input.extend([0u8; ADDITION_BYTES]);
                oracle_input.extend(texts.heap.memory.as_ref().expect("the pool has a block"));
                oracle_input.extend(count.to_le_bytes());
                col_child_add_to_message(&mut message, &texts, number);
                extend_with_message(&mut ported_results, &message);
            }
        }
    }
    assert_matches_original("ColChild_AddToMessage", &oracle_input, &ported_results);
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
        ported_results.extend(
            ported_routine(&MapWindow {
                zoom,
                ..MapWindow::default()
            })
            .to_le_bytes(),
        );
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
        ..MapWindow::default()
    };
    assert_eq!(map_win_tile_size(&window), i16::MIN / 8);
}

/// Every zoom from far below nought to far above it except the one whose square size is 0,
/// with points before, inside and far past the window's first square both ways, so that
/// every third and every remainder past the thirds is met, for several first squares.
///
/// Nothing is left out for the oracle's wider `int`: every value worked out stays far
/// inside 16 bits.
#[test]
fn map_win_win_pos2_map_pos_matches_the_original() {
    const ZOOM_WHOSE_SQUARE_SIZE_IS_0: i16 = -8;
    const FIRST_SQUARES: [(i16, i16); 3] = [(0, 0), (17, 40), (-3, 200)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for zoom in (-20..=24).filter(|zoom| *zoom != ZOOM_WHOSE_SQUARE_SIZE_IS_0) {
        for x in (-150..=700).step_by(7) {
            for y in (-150..=700).step_by(11) {
                for (first_column, first_row) in FIRST_SQUARES {
                    for number in [zoom, x, y, first_column, first_row] {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    let view = MapView {
                        first_column,
                        first_row,
                        ..MapView::BLANK
                    };
                    let pointed = map_win_win_pos2_map_pos(
                        &MapWindow {
                            zoom,
                            ..MapWindow::default()
                        },
                        &view,
                        x,
                        y,
                    );
                    for number in [pointed.column, pointed.row, pointed.part] {
                        ported_results.extend(number.to_le_bytes());
                    }
                }
            }
        }
    }
    assert_matches_original("MapWin_WinPos2MapPos", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "MapWin_WinPos2MapPos divides by a square size of 0 at zoom -8")]
fn a_square_size_of_nought_is_refused() {
    map_win_win_pos2_map_pos(
        &MapWindow {
            zoom: -8,
            ..MapWindow::default()
        },
        &MapView::BLANK,
        10,
        10,
    );
}

/// No gold, small and large amounts, debts, and the ends of what 32 bits hold, added to
/// each message.
#[test]
fn col_child_add_bucks_to_message_matches_the_original() {
    const AMOUNTS: [i32; 9] = [0, 5, 999, 1000, 1_234_567, -1, -40_000, i32::MAX, i32::MIN];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in MESSAGES {
        for amount in AMOUNTS {
            let mut message = own_message(text, false, 2);
            extend_with_message(&mut oracle_input, &message);
            oracle_input.extend([0u8; 2 + ADDITION_BYTES]);
            oracle_input.extend(amount.to_le_bytes());
            col_child_add_bucks_to_message(&mut message, amount);
            extend_with_message(&mut ported_results, &message);
        }
    }
    assert_matches_original("ColChild_AddBucksToMessage", &oracle_input, &ported_results);
}

/// Every kind the routine knows, the kinds on either side of them, and kinds whose low
/// byte is one it knows.
#[test]
fn col_child_get_message_colors_matches_the_original() {
    const KINDS: [i16; 12] = [
        i16::MIN,
        -1,
        0,
        1,
        2,
        3,
        4,
        5,
        0x100,
        0x101,
        0x103,
        i16::MAX,
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kind in KINDS {
        oracle_input.extend(kind.to_le_bytes());
        let colors = col_child_get_message_colors(kind);
        ported_results.extend(colors.first.to_le_bytes());
        ported_results.extend(colors.second.to_le_bytes());
    }
    assert_matches_original("ColChild_GetMessageColors", &oracle_input, &ported_results);
}

/// Amounts that differ in each of their four bytes, of either sign, and both ends of the
/// range.
const LONG_NUMBERS: [i32; 9] = [
    0,
    7,
    -7,
    0xffff,
    0x1_0000,
    0x1234_5678,
    -0x1234_5678,
    i32::MAX,
    i32::MIN,
];
const BYTES_OF_GOLD: usize = 4;
const NATION_GOLD_OFFSET: usize = 42;

fn extend_with_message_case(bytes: &mut Vec<u8>, message: &OwnMessage, number: i16) {
    extend_with_message(bytes, message);
    bytes.extend(number.to_le_bytes());
    bytes.extend([0u8; ADDITION_BYTES]);
}

#[test]
fn col_child_add_long_to_message_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in MESSAGES {
        for number in LONG_NUMBERS {
            let mut message = own_message(text, true, 1);
            extend_with_message_case(&mut oracle_input, &message, 0);
            oracle_input.extend(number.to_le_bytes());
            col_child_add_long_to_message(&mut message, number);
            extend_with_message(&mut ported_results, &message);
        }
    }
    assert_matches_original("ColChild_AddLongToMessage", &oracle_input, &ported_results);
}

/// Each of the four powers, each holding a different amount, the amounts moved round so
/// that each power holds each of four.
///
/// Left out: a number that is no European power's, which reads outside the nation table.
#[test]
fn col_child_add_my_bucks_to_message_matches_the_original() {
    const GOLD: [i32; 4] = [0, 1500, -20, 0x1234_5678];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in MESSAGES {
        for first_amount in 0..GOLD.len() {
            for nation in 0..4 {
                let mut game = Game::blank();
                let mut message = own_message(text, true, 1);
                extend_with_message_case(&mut oracle_input, &message, nation);
                for (holder, record) in game.nations.iter_mut().enumerate().take(GOLD.len()) {
                    let gold = GOLD[(first_amount + holder) % GOLD.len()];
                    oracle_input.extend(gold.to_le_bytes());
                    record.0[NATION_GOLD_OFFSET..NATION_GOLD_OFFSET + BYTES_OF_GOLD]
                        .copy_from_slice(&gold.to_le_bytes());
                }
                col_child_add_my_bucks_to_message(&mut message, &game.nations, nation);
                extend_with_message(&mut ported_results, &message);
            }
        }
    }
    assert_matches_original(
        "ColChild_AddMyBucksToMessage",
        &oracle_input,
        &ported_results,
    );
}

#[test]
fn col_child_cancel_if_active_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in MESSAGES {
        for is_active in [false, true] {
            for kind in KINDS {
                let mut message = own_message(text, is_active, kind);
                extend_with_message_case(&mut oracle_input, &message, 0);
                let cancelled = col_child_cancel_if_active(&mut message);
                extend_with_message(&mut ported_results, &message);
                ported_results.extend(cancelled.to_le_bytes());
            }
        }
    }
    assert_matches_original("ColChild_CancelIfActive", &oracle_input, &ported_results);
}
