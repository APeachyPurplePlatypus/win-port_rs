//! The marks the windows leave for one another are raised as in the original, and the
//! window that lists other windows finds them as in the original.

use colonization_rules::game::Game;
use colonization_rules::list_window::{list_has_item, ListWindow};
use colonization_rules::window_marks::{
    about_win_keys, about_win_mouse, closing_win_keys, closing_win_mouse, flag_4bee_set,
    super_win_key_down, super_win_left_mouse_down, super_win_right_mouse_down, super_win_set_open,
};
use original_check::assert_matches_original;

/// Matches `oracle/groups/window_marks.c`.
const LISTED_WINDOWS: usize = 8;

/// The mark up and down beforehand; told nought, one, and numbers with only a high bit or
/// only the high byte set.
#[test]
fn super_win_set_open_matches_the_original() {
    const TOLD: [i16; 6] = [0, 1, -1, 2, 0x100, i16::MIN];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for was_open in [false, true] {
        for told in TOLD {
            oracle_input.extend(i16::from(was_open).to_le_bytes());
            oracle_input.extend(told.to_le_bytes());
            let mut game = Game::blank();
            game.is_super_window_open = was_open;
            super_win_set_open(&mut game, told);
            ported_results.extend(i16::from(game.is_super_window_open).to_le_bytes());
        }
    }
    assert_matches_original("super_win_set_open", &oracle_input, &ported_results);
}

#[test]
fn flag_4bee_set_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for was_raised in [false, true] {
        oracle_input.extend(i16::from(was_raised).to_le_bytes());
        let mut game = Game::blank();
        game.is_mark_4bee_raised = was_raised;
        flag_4bee_set(&mut game);
        ported_results.extend(i16::from(game.is_mark_4bee_raised).to_le_bytes());
    }
    assert_matches_original("flag_4bee_set", &oracle_input, &ported_results);
}

/// No window listed, some, all, and a count below nought; a handle among those in use, the
/// last in use, one only among those not in use, one that is nowhere, and one that has
/// only the low byte of a handle in use.
///
/// Left out: a count above the items there is room for, with a handle not among them,
/// where the original reads past them; the test after this one shows the port refuses.
#[test]
fn list_has_item_matches_the_original() {
    const COUNTS: [i16; 5] = [-1, 0, 1, 5, 8];
    const HANDLES: [i16; 7] = [300, 304, 305, 307, 99, -3, 0x200 + 44];
    let item_windows: Vec<i16> = (0..LISTED_WINDOWS as i16).map(|item| 300 + item).collect();

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for count in COUNTS {
        for handle in HANDLES {
            let list = ListWindow {
                count,
                item_windows: item_windows.clone(),
            };
            oracle_input.extend(count.to_le_bytes());
            oracle_input.extend(handle.to_le_bytes());
            oracle_input.extend(item_windows.iter().flat_map(|held| held.to_le_bytes()));
            ported_results.extend(list_has_item(&list, handle).to_le_bytes());
        }
    }
    assert_matches_original("list_has_item", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "list_has_item reads item 8 of 8")]
fn a_search_past_the_listed_windows_is_refused() {
    let list = ListWindow {
        count: 9,
        item_windows: vec![0; LISTED_WINDOWS],
    };
    list_has_item(&list, 500);
}

/// A routine that only changes the marks the game keeps.
type MarkRoutine = fn(&mut Game);

/// Steps below, at and above the one from which a key or a click sends the window away,
/// with the window done and not done beforehand.
#[test]
fn hurrying_the_window_about_the_game_matches_the_original() {
    const ROUTINES: [(&str, MarkRoutine); 2] = [
        ("AboutWin_Keys", about_win_keys),
        ("AboutWin_Mouse", about_win_mouse),
    ];
    const STEPS: [i16; 9] = [i16::MIN, -1, 0, 1, 0xe, 0xf, 0x10, 0x11, i16::MAX];

    for (routine, ported_routine) in ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for step in STEPS {
            for was_done in [false, true] {
                oracle_input.extend(step.to_le_bytes());
                oracle_input.extend(i16::from(was_done).to_le_bytes());
                let mut game = Game::blank();
                game.about_step = step;
                game.is_about_done = was_done;
                ported_routine(&mut game);
                ported_results.extend(game.about_step.to_le_bytes());
                ported_results.extend(i16::from(game.is_about_done).to_le_bytes());
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
fn sending_the_closing_pictures_away_matches_the_original() {
    const ROUTINES: [(&str, MarkRoutine); 2] = [
        ("ClosingWin_Keys", closing_win_keys),
        ("ClosingWin_Mouse", closing_win_mouse),
    ];

    for (routine, ported_routine) in ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for was_dismissed in [false, true] {
            oracle_input.extend(i16::from(was_dismissed).to_le_bytes());
            let mut game = Game::blank();
            game.is_closing_dismissed = was_dismissed;
            ported_routine(&mut game);
            ported_results.extend(i16::from(game.is_closing_dismissed).to_le_bytes());
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// The super window up and down, with the waiting window sent away and not beforehand.
#[test]
fn sending_the_waiting_window_away_matches_the_original() {
    const ROUTINES: [(&str, MarkRoutine); 3] = [
        ("SuperWin_KeyDown", super_win_key_down),
        ("SuperWin_LeftMouseDown", super_win_left_mouse_down),
        ("SuperWin_RightMouseDown", super_win_right_mouse_down),
    ];

    for (routine, ported_routine) in ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for is_super_window_open in [false, true] {
            for was_done in [false, true] {
                oracle_input.extend(i16::from(is_super_window_open).to_le_bytes());
                oracle_input.extend(i16::from(was_done).to_le_bytes());
                let mut game = Game::blank();
                game.is_super_window_open = is_super_window_open;
                game.is_modal_done = was_done;
                ported_routine(&mut game);
                ported_results.extend(i16::from(game.is_super_window_open).to_le_bytes());
                ported_results.extend(i16::from(game.is_modal_done).to_le_bytes());
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}
