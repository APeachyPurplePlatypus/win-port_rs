//! Which window the game is attending to is kept and given as in the original, and words
//! are added to the map window's and the colony window's messages as in the original.

use colonization_rules::child_window::{colony_message, viceroy_message, OWN_MESSAGE_BYTES};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::game::{Game, COLONY_MESSAGE_WORD_COUNT};
use colonization_rules::heap::Heap;
use colonization_rules::nation_words::MISC_WORD_COUNT;
use colonization_rules::text::TextPool;
use colonization_rules::window_ref::{
    event_win_end_modal, get_event_window, get_win_1008_e4e5, get_win_1030_ed1f, get_win_1038_e372,
    get_win_1040_aee6, get_win_1048_e6d0, get_win_1050_94fb, get_win_1060_ab6e, is_backdrop,
    popup_owner_get, set_event_window, set_popup_parent, EventWindow, Screen, WindowRef,
};
use original_check::assert_matches_original;

const WINDOWS: [u32; 5] = [0, 1, 0x1008_e4e5, 0x8000_0000, u32::MAX];

/// Four windows that all differ, starting from each of the windows above, and four that
/// are all the same.
fn attended_windows() -> Vec<[u32; 4]> {
    let mut all = Vec::new();
    for first in WINDOWS {
        all.push(std::array::from_fn(|place| {
            first.wrapping_add(0x0101_0101u32.wrapping_mul(place as u32))
        }));
        all.push([first; 4]);
    }
    all
}

fn game_attending(windows: [u32; 4]) -> Game {
    let mut game = Game::blank();
    game.event_window = WindowRef(windows[0]);
    game.modal_window = WindowRef(windows[1]);
    game.popup_parent = WindowRef(windows[2]);
    game.backdrop_window = WindowRef(windows[3]);
    game
}

fn extend_with_window(bytes: &mut Vec<u8>, window: WindowRef) {
    bytes.extend(window.0.to_le_bytes());
}

fn extend_with_windows(bytes: &mut Vec<u8>, windows: [u32; 4]) {
    for window in windows {
        bytes.extend(window.to_le_bytes());
    }
}

fn extend_with_attended_windows(bytes: &mut Vec<u8>, game: &Game) {
    extend_with_window(bytes, game.event_window);
    extend_with_window(bytes, game.modal_window);
    extend_with_window(bytes, game.popup_parent);
    extend_with_window(bytes, game.backdrop_window);
}

fn assert_window_asked_matches(routine: &str, ask: impl Fn(&Game) -> WindowRef) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for windows in attended_windows() {
        extend_with_windows(&mut oracle_input, windows);
        let game = game_attending(windows);
        extend_with_window(&mut ported_results, ask(&game));
        extend_with_attended_windows(&mut ported_results, &game);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn get_event_window_matches_the_original() {
    assert_window_asked_matches("GetEventWindow", get_event_window);
}

#[test]
fn popup_owner_get_matches_the_original() {
    assert_window_asked_matches("popup_owner_get", popup_owner_get);
}

#[test]
fn is_backdrop_matches_the_original() {
    assert_window_asked_matches("IsBackdrop", is_backdrop);
}

#[test]
fn set_event_window_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for windows in attended_windows() {
        for given in WINDOWS {
            extend_with_windows(&mut oracle_input, windows);
            oracle_input.extend(given.to_le_bytes());
            let mut game = game_attending(windows);
            let before = set_event_window(&mut game, WindowRef(given));
            extend_with_window(&mut ported_results, before);
            extend_with_attended_windows(&mut ported_results, &game);
        }
    }
    assert_matches_original("SetEventWindow", &oracle_input, &ported_results);
}

#[test]
fn set_popup_parent_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for windows in attended_windows() {
        for given in WINDOWS {
            extend_with_windows(&mut oracle_input, windows);
            oracle_input.extend(given.to_le_bytes());
            let mut game = game_attending(windows);
            set_popup_parent(&mut game, WindowRef(given));
            extend_with_attended_windows(&mut ported_results, &game);
        }
    }
    assert_matches_original("SetPopupParent", &oracle_input, &ported_results);
}

#[test]
fn event_win_end_modal_matches_the_original() {
    const RUNNING: [i16; 4] = [0, 1, -1, 0x100];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for windows in attended_windows() {
        for running in RUNNING {
            extend_with_windows(&mut oracle_input, windows);
            oracle_input.extend(running.to_le_bytes());
            let mut game = game_attending(windows);
            let mut window = EventWindow {
                running,
                ..EventWindow::default()
            };
            event_win_end_modal(&mut game, &mut window);
            extend_with_attended_windows(&mut ported_results, &game);
            ported_results.extend(window.running.to_le_bytes());
        }
    }
    assert_matches_original("EventWin_EndModal", &oracle_input, &ported_results);
}

/// Each window with a colour table that is another window's number.
#[test]
fn the_window_of_a_screen_matches_the_original() {
    type WindowOfScreen = fn(&Screen) -> WindowRef;
    const COPIES: [(&str, WindowOfScreen); 7] = [
        ("get_win_1008_e4e5", get_win_1008_e4e5),
        ("get_win_1030_ed1f", get_win_1030_ed1f),
        ("get_win_1038_e372", get_win_1038_e372),
        ("get_win_1040_aee6", get_win_1040_aee6),
        ("get_win_1048_e6d0", get_win_1048_e6d0),
        ("get_win_1050_94fb", get_win_1050_94fb),
        ("get_win_1060_ab6e", get_win_1060_ab6e),
    ];
    for (routine, window_of) in COPIES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for window in WINDOWS {
            oracle_input.extend(window.to_le_bytes());
            oracle_input.extend((!window).to_le_bytes());
            let screen = Screen {
                window: WindowRef(window),
                color_table: FarPointer(!window),
                disabled: 0,
                ..Screen::default()
            };
            extend_with_window(&mut ported_results, window_of(&screen));
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Matches `oracle/groups/window_refs.c`.
const TEXT_POOL_BYTES: usize = 32;
const BEYOND_COUNT_TEXT: [u8; 5] = *b"none\0";
const STORED_TEXT_ENDS: [usize; 5] = [4, 5, 13, 20, 31];
const MESSAGES: [&[u8]; 3] = [b"", b"Sell furs ", b"a message with several words in it"];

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

/// A message followed by its terminator and then by bytes that are not zero, so that a
/// routine that writes past the text shows.
fn message_bytes(text: &[u8]) -> [u8; OWN_MESSAGE_BYTES] {
    let mut bytes: [u8; OWN_MESSAGE_BYTES] = std::array::from_fn(|position| 0x80 | position as u8);
    bytes[..text.len()].copy_from_slice(text);
    bytes[text.len()] = 0;
    bytes
}

struct WordTable {
    routine: &'static str,
    word_count: usize,
    add_word: fn(&mut Game, i16),
    set_words: fn(&mut Game, i16, usize, i16),
}

const WORD_TABLES: [WordTable; 2] = [
    WordTable {
        routine: "viceroy_message",
        word_count: MISC_WORD_COUNT,
        add_word: viceroy_message,
        set_words: |game, other_text_number, word, text_number| {
            game.misc_words = [other_text_number; MISC_WORD_COUNT];
            game.misc_words[word] = text_number;
        },
    },
    WordTable {
        routine: "colony_message",
        word_count: COLONY_MESSAGE_WORD_COUNT,
        add_word: colony_message,
        set_words: |game, other_text_number, word, text_number| {
            game.colony_message_words = [other_text_number; COLONY_MESSAGE_WORD_COUNT];
            game.colony_message_words[word] = text_number;
        },
    },
];

/// The first, second, a middle and the last word of each table, standing for each stored
/// text and for a number past the count while every other word stands for another text,
/// added to each message in both windows.
///
/// Left out: a number that is neither past the count nor that of a stored text, where
/// `strings` leaves the pool.
#[test]
fn words_are_added_to_the_window_messages_as_in_the_original() {
    let stored_texts = STORED_TEXT_ENDS.len() as i16;
    for table in &WORD_TABLES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for text in MESSAGES {
            for word in [0, 1, table.word_count / 2, table.word_count - 1] {
                for text_count in [2, stored_texts] {
                    for text_number in 0..=stored_texts {
                        let other_text_number = (text_number + 1) % stored_texts;
                        if text_number >= stored_texts && text_number <= text_count {
                            continue;
                        }
                        let message = message_bytes(text);
                        let texts = text_pool(text_count);
                        oracle_input.extend(message);
                        oracle_input.extend((word as i16).to_le_bytes());
                        oracle_input.extend(text_number.to_le_bytes());
                        oracle_input.extend(other_text_number.to_le_bytes());
                        oracle_input.extend(text_count.to_le_bytes());
                        oracle_input.extend(texts.heap.memory.as_ref().expect("a locked pool"));

                        let mut game = Game::blank();
                        game.text_pool = texts;
                        game.misc_words = [other_text_number; MISC_WORD_COUNT];
                        game.colony_message_words = [other_text_number; COLONY_MESSAGE_WORD_COUNT];
                        (table.set_words)(&mut game, other_text_number, word, text_number);
                        game.map_window_message.text = message;
                        game.colony_window_message.text = message;
                        (table.add_word)(&mut game, word as i16);
                        ported_results.extend(game.map_window_message.text);
                        ported_results.extend(game.colony_window_message.text);
                    }
                }
            }
        }
        assert_matches_original(table.routine, &oracle_input, &ported_results);
    }
}

#[test]
#[should_panic(expected = "viceroy_message reads word 221 of a table of 221")]
fn a_miscellaneous_word_past_the_table_is_refused() {
    viceroy_message(&mut Game::blank(), MISC_WORD_COUNT as i16);
}

#[test]
#[should_panic(expected = "colony_message reads word -1 of a table of 19")]
fn a_colony_word_before_the_table_is_refused() {
    colony_message(&mut Game::blank(), -1);
}
