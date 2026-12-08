//! The marks the windows leave for one another are raised as in the original, and the
//! window that lists other windows finds them as in the original.

use colonization_rules::game::Game;
use colonization_rules::list_window::{list_has_item, ListWindow};
use colonization_rules::window_marks::{flag_4bee_set, super_win_set_open};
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
