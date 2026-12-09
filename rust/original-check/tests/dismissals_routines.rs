//! The marks that say a window was sent away are raised as in the original, a popup is set
//! as in the original, and so are a radio set's count, a check box, the turn's phase and a
//! drawing port's window.

use colonization_rules::control::{checkbox_disable, radio_count_1060_ac99, CheckBox, RadioSet};
use colonization_rules::drawing::{grport_get_win_1038_e355, Port};
use colonization_rules::event_table::Handler;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::game::Game;
use colonization_rules::game_brains::{panel_clear_4, GameBrains};
use colonization_rules::popup::*;
use colonization_rules::window_marks::{
    bordered_win_dismiss_1020_665a, bordered_win_dismiss_1020_667c, opening_dismiss_1040_7d80,
    opening_dismiss_1040_7d94, viewer_dismiss_handler, work_buffer_dismiss_handler,
};
use colonization_rules::window_ref::{EventWindow, WindowRef};
use original_check::assert_matches_original;

const REFS: [u32; 4] = [0, 1, 0x1038_e355, u32::MAX];
const NUMBERS: [i16; 5] = [0, 1, -1, 0x1234, i16::MIN];

#[test]
fn radio_count_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for count in NUMBERS {
        let radios = RadioSet {
            on_double_click: Handler::NONE,
            count,
            current_item: !count,
            items: FarPointer::NONE,
            ..RadioSet::default()
        };
        oracle_input.extend(radios.count.to_le_bytes());
        oracle_input.extend(radios.current_item.to_le_bytes());
        ported_results.extend(radio_count_1060_ac99(&radios).to_le_bytes());
    }
    assert_matches_original("radio_count_1060_ac99", &oracle_input, &ported_results);
}

#[test]
fn checkbox_disable_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for checked in NUMBERS {
        for enabled in NUMBERS {
            let mut check = CheckBox {
                checked,
                enabled,
                ..CheckBox::default()
            };
            oracle_input.extend(checked.to_le_bytes());
            oracle_input.extend(enabled.to_le_bytes());
            checkbox_disable(&mut check);
            ported_results.extend(check.checked.to_le_bytes());
            ported_results.extend(check.enabled.to_le_bytes());
        }
    }
    assert_matches_original("checkbox_disable", &oracle_input, &ported_results);
}

fn extend_with_brains(bytes: &mut Vec<u8>, brains: &GameBrains) {
    for number in [
        brains.first_number,
        brains.step,
        brains.phase,
        brains.awaiting_human,
        brains.nation,
        brains.unit_held,
    ] {
        bytes.extend(number.to_le_bytes());
    }
}

/// Each phase among other numbers that are not nought, with each second number handed over.
#[test]
fn panel_clear_4_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for phase in NUMBERS {
        for handed in NUMBERS {
            let mut brains = GameBrains {
                first_number: 0x101,
                step: 0x202,
                phase,
                awaiting_human: 0x404,
                nation: 0x505,
                unit_held: 0x606,
            };
            extend_with_brains(&mut oracle_input, &brains);
            oracle_input.extend(handed.to_le_bytes());
            panel_clear_4(&mut brains);
            extend_with_brains(&mut ported_results, &brains);
        }
    }
    assert_matches_original("panel_clear_4", &oracle_input, &ported_results);
}

#[test]
fn grport_get_win_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in REFS {
        let port = Port {
            width: 640,
            height: 480,
            window: WindowRef(window),
            ..Port::default()
        };
        oracle_input.extend(port.width.to_le_bytes());
        oracle_input.extend(port.height.to_le_bytes());
        oracle_input.extend(window.to_le_bytes());
        ported_results.extend(grport_get_win_1038_e355(&port).0.to_le_bytes());
    }
    assert_matches_original("GRPort_GetWin_1038_e355", &oracle_input, &ported_results);
}

fn extend_with_popup(bytes: &mut Vec<u8>, popup: &Popup) {
    bytes.extend(popup.min_height.to_le_bytes());
    bytes.extend(popup.columns.to_le_bytes());
    bytes.extend(popup.result.to_le_bytes());
    bytes.extend(popup.width.to_le_bytes());
    bytes.extend(popup.on_click.0.to_le_bytes());
    bytes.extend(popup.draw_sprite.0.to_le_bytes());
}

/// Popups whose facts all differ, each with each number and routine a setter may be given.
fn assert_popup_setter_matches(routine: &str, set: impl Fn(&mut Popup, i16, Handler)) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (place, number) in NUMBERS.into_iter().enumerate() {
        for (given_place, given_number) in NUMBERS.into_iter().enumerate() {
            let reference = REFS[place % REFS.len()];
            let given_handler = Handler(REFS[given_place % REFS.len()] ^ 0x0202);
            let mut popup = Popup {
                min_height: number,
                columns: number.wrapping_add(2),
                flags: 0,
                vertical_padding: 0,
                horizontal_gap: 0,
                result: number.wrapping_add(30),
                width: number.wrapping_add(400),
                on_click: Handler(reference),
                draw_sprite: Handler(!reference),
                ..Popup::default()
            };
            extend_with_popup(&mut oracle_input, &popup);
            oracle_input.extend(given_number.to_le_bytes());
            oracle_input.extend(given_handler.0.to_le_bytes());
            set(&mut popup, given_number, given_handler);
            extend_with_popup(&mut ported_results, &popup);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn each_number_of_a_popup_is_set_as_in_the_original() {
    type NumberSetter = fn(&mut Popup, i16);
    const SETTERS: [(&str, NumberSetter); 4] = [
        ("Popup_set_columns", popup_set_columns),
        ("Popup_set_result", popup_set_result),
        ("Popup_set_width", popup_set_width),
        ("Popup_set_height", popup_set_height),
    ];
    for (routine, set_number) in SETTERS {
        assert_popup_setter_matches(routine, |popup, number, _| set_number(popup, number));
    }
}

#[test]
fn popup_item_x_size_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in REFS {
        oracle_input.extend(window.to_le_bytes());
        ported_results.extend(popup_item_x_size(&Popup::default()).to_le_bytes());
    }
    assert_matches_original("Popup_item_x_size", &oracle_input, &ported_results);
}

/// Every bit of the flags alone, all of them and none.
#[test]
fn popup_help_me_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for flags in (0..16).map(|bit| 1i16 << bit).chain([0, -1, 0x7f, !0x80]) {
        let popup = Popup {
            flags,
            ..Popup::default()
        };
        oracle_input.extend(flags.to_le_bytes());
        ported_results.extend(popup_help_me(&popup).to_le_bytes());
    }
    assert_matches_original("Popup_help_me", &oracle_input, &ported_results);
}

#[test]
fn each_routine_of_a_popup_is_named_as_in_the_original() {
    type HandlerSetter = fn(&mut Popup, Handler);
    const SETTERS: [(&str, HandlerSetter); 2] = [
        ("Popup_set_draw_sprite", popup_set_draw_sprite),
        ("Popup_set_on_click", popup_set_on_click),
    ];
    for (routine, set_handler) in SETTERS {
        assert_popup_setter_matches(routine, |popup, _, handler| set_handler(popup, handler));
    }
}

const MARK_COUNT: usize = 4;
const MODAL_WINDOW: WindowRef = WindowRef(0x1020_665a);

fn extend_with_dismissals(bytes: &mut Vec<u8>, game: &Game) {
    for is_raised in [
        game.is_opening_dismissed,
        game.is_viewer_dismissed,
        game.is_work_buffer_dismissed,
        game.is_bordered_window_dismissed,
    ] {
        bytes.extend(i16::from(is_raised).to_le_bytes());
    }
    bytes.extend(game.bordered_window.running.to_le_bytes());
    bytes.extend(game.modal_window.0.to_le_bytes());
}

/// Every pattern of the four marks down and up, with the bordered window's loop stopped
/// and running. The original keeps a mark as a number and the port as a truth, so a mark
/// is given as nought or one.
fn assert_dismissal_matches(routine: &str, dismiss: impl Fn(&mut Game) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for raised_marks in 0..1u8 << MARK_COUNT {
        for running in [0, 1, -1] {
            let mut game = Game::blank();
            game.is_opening_dismissed = raised_marks & 1 != 0;
            game.is_viewer_dismissed = raised_marks & 2 != 0;
            game.is_work_buffer_dismissed = raised_marks & 4 != 0;
            game.is_bordered_window_dismissed = raised_marks & 8 != 0;
            game.bordered_window = EventWindow {
                running,
                ..EventWindow::NOT_RUNNING
            };
            game.modal_window = MODAL_WINDOW;
            extend_with_dismissals(&mut oracle_input, &game);
            let result = dismiss(&mut game);
            ported_results.extend(result.to_le_bytes());
            extend_with_dismissals(&mut ported_results, &game);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn each_silent_dismissal_matches_the_original() {
    type Dismissal = fn(&mut Game);
    const DISMISSALS: [(&str, Dismissal); 4] = [
        ("opening_dismiss_1040_7d80", opening_dismiss_1040_7d80),
        ("opening_dismiss_1040_7d94", opening_dismiss_1040_7d94),
        (
            "bordered_win_dismiss_1020_665a",
            bordered_win_dismiss_1020_665a,
        ),
        (
            "bordered_win_dismiss_1020_667c",
            bordered_win_dismiss_1020_667c,
        ),
    ];
    for (routine, dismiss) in DISMISSALS {
        assert_dismissal_matches(routine, |game| {
            dismiss(game);
            0
        });
    }
}

#[test]
fn each_answering_dismissal_matches_the_original() {
    assert_dismissal_matches("viewer_dismiss_handler", viewer_dismiss_handler);
    assert_dismissal_matches("work_buffer_dismiss_handler", work_buffer_dismiss_handler);
}
