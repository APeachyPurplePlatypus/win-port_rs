//! What windows do as they are closed, the name the encyclopedia shows, and the small
//! routines beside them that give a fixed answer or do nothing, are as in the original.
//!
//! No number handed over is worked on, so nothing is left out for the oracle's wider `int`.

use colonization_rules::control_look::{reset_popup_font, FONT16};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::files::close_log_file;
use colonization_rules::fixed_answers::{colony_win_do_exit, pedia_win_close};
use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::named_lines::{pedia_win_pedia_name, PediaEntry, DISPLAY_NAME_BYTES};
use colonization_rules::placeholders::{
    report_error_1028_e4db, report_error_1040_a948, report_win_on_labor_mouse_move,
};
use colonization_rules::text::TextPool;
use colonization_rules::window_closing::fame_on_lmouse_down;
use colonization_rules::window_ref::{EventWindow, WindowRef};
use original_check::assert_matches_original;

const REFS: [u32; 4] = [0, 1, 0x1038_e355, u32::MAX];

/// The encyclopedia as no window, and as each of three, being the one whose event is
/// handled.
#[test]
fn pedia_win_close_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in REFS {
        oracle_input.extend(window.to_le_bytes());
        ported_results.extend(pedia_win_close().to_le_bytes());
        ported_results.extend(window.to_le_bytes());
    }
    assert_matches_original("PediaWin_Close", &oracle_input, &ported_results);
}

#[test]
fn colony_win_do_exit_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for screen in REFS {
        oracle_input.extend(screen.to_le_bytes());
        ported_results.extend(colony_win_do_exit().to_le_bytes());
    }
    assert_matches_original("ColonyWin_DoExit", &oracle_input, &ported_results);
}

/// No step failed, each step the loader of maps tells apart, and numbers it never gives.
/// The routine closes no file: the log file is never open.
#[test]
fn close_log_file_matches_the_original() {
    const FILES_CLOSED: i16 = 0;
    const FAILED_STEPS: [i16; 10] = [0, 1, 2, 3, 4, 5, 6, -1, 0x100, i16::MIN];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for failed_step in FAILED_STEPS {
        oracle_input.extend(failed_step.to_le_bytes());
        let mut game = Game::blank();
        game.map_load_error = failed_step;
        ported_results.extend(close_log_file(&mut game).to_le_bytes());
        ported_results.extend(game.map_load_error.to_le_bytes());
        ported_results.extend(FILES_CLOSED.to_le_bytes());
    }
    assert_matches_original("close_log_file", &oracle_input, &ported_results);
}

/// No font named beforehand, and each of three.
#[test]
fn reset_popup_font_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for font in REFS {
        oracle_input.extend(font.to_le_bytes());
        let mut game = Game::blank();
        game.control_look.popup_font = FarPointer(font);
        reset_popup_font(&mut game);
        ported_results.extend(game.control_look.popup_font.0.to_le_bytes());
    }
    assert_matches_original("reset_popup_font", &oracle_input, &ported_results);
    assert_eq!(FONT16, FarPointer(0x0022_24e8));
}

/// Where the hall of fame is while a test's click on it is handled.
const HALL_OF_FAME: WindowRef = WindowRef(0x1048_0200);

/// No modal window and each of three, with the hall of fame's loop stopped and running.
///
/// Left out: a click while no window's event is handled, where the original writes
/// through a pointer to nothing; the test after this one shows the port refuses.
#[test]
fn fame_on_lmouse_down_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for modal_window in REFS {
        for running in [0, 1, -1, 0x100] {
            oracle_input.extend(modal_window.to_le_bytes());
            oracle_input.extend(i16::to_le_bytes(running));

            let mut game = Game::blank();
            game.modal_window = WindowRef(modal_window);
            game.event_window = HALL_OF_FAME;
            let mut hall_of_fame = EventWindow {
                running,
                ..EventWindow::NOT_RUNNING
            };
            fame_on_lmouse_down(&mut game, &mut hall_of_fame);
            ported_results.extend(game.modal_window.0.to_le_bytes());
            ported_results.extend(hall_of_fame.running.to_le_bytes());
            ported_results.extend(i16::from(game.event_window == HALL_OF_FAME).to_le_bytes());
        }
    }
    assert_matches_original("fame_OnLMouseDown", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "fame_OnLMouseDown ends the modal loop of no window")]
fn a_click_on_the_hall_of_fame_while_no_event_is_handled_is_refused() {
    let mut game = Game::blank();
    let mut hall_of_fame = EventWindow::NOT_RUNNING;
    fame_on_lmouse_down(&mut game, &mut hall_of_fame);
}

/// Matches `oracle/groups/window_closing.c`: text number n is two letters, a capital that
/// goes round the alphabet with n and a small one that counts the rounds.
const TEXT_COUNT: i16 = 64;
const LETTER_COUNT: i16 = 26;

fn pool_of(bytes: Vec<u8>, count: i16) -> TextPool {
    TextPool {
        heap: Heap::locked_over(bytes),
        count,
        ..TextPool::empty()
    }
}

fn game_with_stored_texts() -> Game {
    let mut game = Game::blank();
    let bytes = (0..TEXT_COUNT)
        .flat_map(|number| {
            [
                b'A' + (number % LETTER_COUNT) as u8,
                b'a' + (number / LETTER_COUNT) as u8,
                0,
            ]
        })
        .collect();
    game.text_pool = pool_of(bytes, TEXT_COUNT);
    game
}

/// A name kept from before that is empty, short, and as long as there is room for; an
/// entry of the list before the terrain's, of the terrain's and of the one after; places
/// in the list on both sides of where the forested kinds start and end; two names and two
/// words for a forest.
///
/// Left out: a name longer than the room kept for it, which the port refuses, as the test
/// after this one shows.
#[test]
fn pedia_win_pedia_name_matches_the_original() {
    const FEATURE_FOREST: usize = 0;
    const CATEGORIES: [i16; 5] = [1, 2, 3, 0x102, -2];
    const INDEXES: [i16; 8] = [i16::MIN, -1, 0, 7, 8, 0xf, 0x10, 0x108];
    const NAMES: [i16; 2] = [0, 41];
    const FOREST_WORDS: [i16; 2] = [5, 63];

    let names_before: [Vec<u8>; 3] = [
        vec![0],
        b"Old name\0".to_vec(),
        vec![b'x'; DISPLAY_NAME_BYTES],
    ];
    let mut game = game_with_stored_texts();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for name_before in &names_before {
        for category in CATEGORIES {
            for index in INDEXES {
                for name in NAMES {
                    for forest_word in FOREST_WORDS {
                        game.display_name = [0xa5; DISPLAY_NAME_BYTES];
                        game.display_name[..name_before.len()].copy_from_slice(name_before);
                        game.feature_words[FEATURE_FOREST] = forest_word;
                        let entry = PediaEntry {
                            name,
                            category,
                            index,
                        };
                        oracle_input.extend(game.display_name);
                        for number in [name, category, index, forest_word] {
                            oracle_input.extend(number.to_le_bytes());
                        }
                        let name_length = pedia_win_pedia_name(&mut game, &entry).len() as i16;
                        ported_results.extend(game.display_name);
                        ported_results.extend(name_length.to_le_bytes());
                    }
                }
            }
        }
    }
    assert_matches_original("PediaWin_PediaName", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "PediaWin_PediaName would write byte 80 of a line buffer that holds 80")]
fn a_name_longer_than_the_room_kept_for_it_is_refused() {
    let mut game = Game::blank();
    let mut long_name = vec![b'n'; DISPLAY_NAME_BYTES];
    long_name.push(0);
    game.text_pool = pool_of(long_name, 1);
    pedia_win_pedia_name(&mut game, &PediaEntry::default());
}

const FIRST_NUMBER: i16 = 7;
const SECOND_NUMBER: i16 = -2;
const CAME_BACK: [u8; 1] = [1];

fn assert_original_comes_back(routine: &str) {
    let mut oracle_input = Vec::new();
    for number in [FIRST_NUMBER, SECOND_NUMBER] {
        oracle_input.extend(number.to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &CAME_BACK);
}

#[test]
fn the_routines_that_do_nothing_come_back() {
    report_error_1040_a948(b"message", b"name");
    assert_original_comes_back("report_error_1040_a948");
    report_error_1028_e4db(b"message", (i32::from(FIRST_NUMBER) << 16) | 0xfffe);
    assert_original_comes_back("report_error_1028_e4db");
    report_win_on_labor_mouse_move();
    assert_original_comes_back("ReportWin_OnLaborMouseMove");
}
