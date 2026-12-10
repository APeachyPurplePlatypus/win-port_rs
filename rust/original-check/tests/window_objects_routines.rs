//! What the game's window objects keep besides which window they are is read and changed
//! as in the original.

use colonization_rules::control::link_derived_to_ctl;
use colonization_rules::event_table::Handler;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::game_brains::{get_w_6, GameBrains};
use colonization_rules::screen_area::Rect;
use colonization_rules::window_object::*;
use colonization_rules::window_placement::{get_w_a, GamePrefs, Placement, MOST_PLACEMENTS};
use colonization_rules::window_ref::{EventWindow, Screen, WindowRef};
use original_check::assert_matches_original;

const REFS: [u32; 4] = [0, 1, 0x1060_af34, u32::MAX];
const NUMBERS: [i16; 5] = [0, 1, -1, 0x1234, i16::MIN];

/// Each colour table with a window that is another table's number.
#[test]
fn each_color_table_getter_matches_the_original() {
    type ColorTableGetter = fn(&Screen) -> FarPointer;
    const GETTERS: [(&str, ColorTableGetter); 7] = [
        ("get_ctable_1010_ee6f", get_ctable_1010_ee6f),
        ("get_ctable_1040_b1ea", get_ctable_1040_b1ea),
        ("get_ctable_1048_e5f6", get_ctable_1048_e5f6),
        ("get_ctable_1058_c3d9", get_ctable_1058_c3d9),
        ("get_ctable_1060_6b75", get_ctable_1060_6b75),
        ("get_ctable_1060_aa47", get_ctable_1060_aa47),
        ("get_ctable_1060_af34", get_ctable_1060_af34),
    ];
    for (routine, color_table_of) in GETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for color_table in REFS {
            oracle_input.extend((!color_table).to_le_bytes());
            oracle_input.extend(color_table.to_le_bytes());
            let screen = Screen {
                window: WindowRef(!color_table),
                color_table: FarPointer(color_table),
                disabled: 0,
                ..Screen::default()
            };
            ported_results.extend(color_table_of(&screen).0.to_le_bytes());
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

fn extend_with_event_window(bytes: &mut Vec<u8>, window: &EventWindow) {
    bytes.extend(window.min_track_width.to_le_bytes());
    bytes.extend(window.min_track_height.to_le_bytes());
    bytes.extend(window.max_track_width.to_le_bytes());
    bytes.extend(window.max_track_height.to_le_bytes());
    bytes.extend(window.command_handler.0.to_le_bytes());
}

/// Windows whose four sizes all differ, each with each size and routine a setter may be
/// given.
fn for_each_event_window_case(mut visit: impl FnMut(EventWindow, i16, i16, Handler)) -> Vec<u8> {
    let mut oracle_input = Vec::new();
    for (place, size) in NUMBERS.into_iter().enumerate() {
        for given_size in NUMBERS {
            let window = EventWindow {
                running: 1,
                min_track_width: size,
                min_track_height: size.wrapping_add(7),
                max_track_width: size.wrapping_add(640),
                max_track_height: size.wrapping_add(480),
                command_handler: Handler(REFS[place % REFS.len()]),
                ..EventWindow::default()
            };
            let given_width = given_size;
            let given_height = given_size.wrapping_sub(11);
            let given_handler = Handler(!REFS[place % REFS.len()] ^ given_size as u32);
            extend_with_event_window(&mut oracle_input, &window);
            oracle_input.extend(given_width.to_le_bytes());
            oracle_input.extend(given_height.to_le_bytes());
            oracle_input.extend(given_handler.0.to_le_bytes());
            visit(window, given_width, given_height, given_handler);
        }
    }
    oracle_input
}

#[test]
fn each_track_size_getter_matches_the_original() {
    type TrackSizeGetter = fn(&EventWindow) -> (i16, i16);
    const GETTERS: [(&str, TrackSizeGetter); 2] = [
        ("get_max_track_size_1060_af79", get_max_track_size_1060_af79),
        ("get_min_track_size_1060_af51", get_min_track_size_1060_af51),
    ];
    for (routine, track_size_of) in GETTERS {
        let mut ported_results = Vec::new();
        let oracle_input = for_each_event_window_case(|window, _, _, _| {
            let (width, height) = track_size_of(&window);
            ported_results.extend(width.to_le_bytes());
            ported_results.extend(height.to_le_bytes());
            extend_with_event_window(&mut ported_results, &window);
        });
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
fn each_track_size_setter_matches_the_original() {
    type TrackSizeSetter = fn(&mut EventWindow, i16, i16);
    const SETTERS: [(&str, TrackSizeSetter); 6] = [
        ("set_max_track_size_1038_e1f7", set_max_track_size_1038_e1f7),
        ("set_max_track_size_1050_0d1f", set_max_track_size_1050_0d1f),
        ("set_max_track_size_1060_6197", set_max_track_size_1060_6197),
        ("set_min_track_size_1038_e1d5", set_min_track_size_1038_e1d5),
        ("set_min_track_size_1048_e130", set_min_track_size_1048_e130),
        ("set_min_track_size_1060_6175", set_min_track_size_1060_6175),
    ];
    for (routine, set_track_size) in SETTERS {
        let mut ported_results = Vec::new();
        let oracle_input = for_each_event_window_case(|mut window, width, height, _| {
            set_track_size(&mut window, width, height);
            extend_with_event_window(&mut ported_results, &window);
        });
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
fn each_command_handler_setter_matches_the_original() {
    type CommandHandlerSetter = fn(&mut EventWindow, Handler);
    const SETTERS: [(&str, CommandHandlerSetter); 2] = [
        (
            "set_command_handler_1038_e1ba",
            set_command_handler_1038_e1ba,
        ),
        (
            "set_command_handler_1048_e176",
            set_command_handler_1048_e176,
        ),
    ];
    for (routine, set_handler) in SETTERS {
        let mut ported_results = Vec::new();
        let oracle_input = for_each_event_window_case(|mut window, _, _, handler| {
            set_handler(&mut window, handler);
            extend_with_event_window(&mut ported_results, &window);
        });
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
fn each_keyboard_nav_setter_matches_the_original() {
    const BYTES: [i8; 5] = [0, 1, -1, i8::MAX, i8::MIN];
    type KeyboardNavSetter = fn(&mut DialogWindow, i8);
    const SETTERS: [(&str, KeyboardNavSetter); 5] = [
        ("set_keyboard_nav_1010_eb29", set_keyboard_nav_1010_eb29),
        ("set_keyboard_nav_1038_e047", set_keyboard_nav_1038_e047),
        ("set_keyboard_nav_1048_deb3", set_keyboard_nav_1048_deb3),
        ("set_keyboard_nav_1058_b992", set_keyboard_nav_1058_b992),
        ("set_keyboard_nav_1060_615c", set_keyboard_nav_1060_615c),
    ];
    for (routine, set_keyboard_nav) in SETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for before in BYTES {
            for given in BYTES {
                oracle_input.extend(before.to_le_bytes());
                oracle_input.extend(given.to_le_bytes());
                let mut window = DialogWindow {
                    keyboard_nav: before,
                    ..DialogWindow::default()
                };
                set_keyboard_nav(&mut window, given);
                ported_results.extend(window.keyboard_nav.to_le_bytes());
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

const NO_AREA: Rect = Rect {
    left: 0,
    top: 0,
    right: 0,
    bottom: 0,
};

fn relayout_after(set: fn(&mut GameWindow, Handler), before: Handler, given: Handler) -> Handler {
    let mut window = GameWindow { relayout: before };
    set(&mut window, given);
    window.relayout
}

fn repaint_after(set: fn(&mut ChildWindow, Handler), before: Handler, given: Handler) -> Handler {
    let mut window = ChildWindow {
        repaint: before,
        resize: Handler::NONE,
        rect: NO_AREA,
        ..ChildWindow::default()
    };
    set(&mut window, given);
    window.repaint
}

#[test]
fn each_setter_of_an_object_with_one_handler_matches_the_original() {
    type HandlerAfter = fn(Handler, Handler) -> Handler;
    const SETTERS: [(&str, HandlerAfter); 5] = [
        ("set_relayout_handler_1048_d738", |before, given| {
            relayout_after(set_relayout_handler_1048_d738, before, given)
        }),
        ("set_relayout_handler_1050_857d", |before, given| {
            relayout_after(set_relayout_handler_1050_857d, before, given)
        }),
        ("set_repaint_handler_1038_e10b", |before, given| {
            repaint_after(set_repaint_handler_1038_e10b, before, given)
        }),
        ("set_repaint_handler_1058_ba08", |before, given| {
            repaint_after(set_repaint_handler_1058_ba08, before, given)
        }),
        ("set_handler_574", |before, given| {
            let mut flic = Flic { loop_hook: before };
            set_handler_574(&mut flic, given);
            flic.loop_hook
        }),
    ];
    for (routine, handler_after) in SETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for before in REFS {
            for given in REFS {
                oracle_input.extend(before.to_le_bytes());
                oracle_input.extend(given.to_le_bytes());
                let after = handler_after(Handler(before), Handler(given));
                ported_results.extend(after.0.to_le_bytes());
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

fn extend_with_rect(bytes: &mut Vec<u8>, area: &Rect) {
    bytes.extend(area.left.to_le_bytes());
    bytes.extend(area.top.to_le_bytes());
    bytes.extend(area.right.to_le_bytes());
    bytes.extend(area.bottom.to_le_bytes());
}

/// Areas whose four edges all differ.
#[test]
fn each_window_rect_getter_matches_the_original() {
    type WindowRectGetter = fn(&ChildWindow) -> Rect;
    const GETTERS: [(&str, WindowRectGetter); 2] = [
        ("get_window_rect_1058_bcd5", get_window_rect_1058_bcd5),
        ("get_window_rect_1060_61dd", get_window_rect_1060_61dd),
    ];
    for (routine, rect_of) in GETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for left in NUMBERS {
            let window = ChildWindow {
                repaint: Handler::NONE,
                resize: Handler::NONE,
                rect: Rect {
                    left,
                    top: left.wrapping_add(3),
                    right: left.wrapping_add(640),
                    bottom: left.wrapping_add(480),
                },
                ..ChildWindow::default()
            };
            extend_with_rect(&mut oracle_input, &window.rect);
            extend_with_rect(&mut ported_results, &rect_of(&window));
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

fn assert_number_getter_matches(routine: &str, number_kept: impl Fn(i16) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for number in NUMBERS {
        oracle_input.extend(number.to_le_bytes());
        ported_results.extend(number_kept(number).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Each record keeps the number where the routine reads it and other numbers elsewhere.
#[test]
fn each_number_getter_matches_the_original() {
    assert_number_getter_matches("get_w_0", |handle| get_w_0(&Menu { handle }));
    assert_number_getter_matches("get_w_77a", |kind| {
        get_w_77a(&ReportWindow {
            kind,
            ..ReportWindow::default()
        })
    });
    assert_number_getter_matches("get_w_6", |awaiting_human| {
        get_w_6(&GameBrains {
            first_number: !awaiting_human,
            step: awaiting_human.wrapping_add(1),
            phase: awaiting_human.wrapping_add(2),
            awaiting_human,
            nation: awaiting_human.wrapping_add(3),
            unit_held: awaiting_human.wrapping_add(4),
        })
    });
    assert_number_getter_matches("get_w_a", |use_default_layout| {
        get_w_a(&GamePrefs {
            count: !use_default_layout,
            use_default_layout,
            placements: [Placement {
                window: 0,
                area: NO_AREA,
                state: 0,
            }; MOST_PLACEMENTS],
            ..GamePrefs::EMPTY
        })
    });
}

/// Each of three controls linked, over each of them as the OK button before, and none.
#[test]
fn link_derived_to_ctl_matches_the_original() {
    const LINKED_CONTROLS: i8 = 3;
    const NO_CONTROL: i8 = -1;
    let address_of = |control: i8| FarPointer(0x1050_7000 + 0x20 * control as u32);

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for linked in 0..LINKED_CONTROLS {
        for ok_before in NO_CONTROL..LINKED_CONTROLS {
            oracle_input.extend([linked as u8, ok_before as u8]);
            let ok_button_before = if ok_before == NO_CONTROL {
                FarPointer::NONE
            } else {
                address_of(ok_before)
            };
            let mut window = DialogWindow {
                ok_button: ok_button_before,
                ..DialogWindow::default()
            };
            link_derived_to_ctl(&mut window, address_of(linked));
            let ok_after = (0..LINKED_CONTROLS)
                .find(|&control| window.ok_button == address_of(control))
                .unwrap_or(NO_CONTROL);
            let is_rest_unchanged = DialogWindow {
                ok_button: ok_button_before,
                ..window
            } == DialogWindow {
                ok_button: ok_button_before,
                ..DialogWindow::default()
            };
            ported_results.extend([ok_after as u8, u8::from(is_rest_unchanged)]);
        }
    }
    assert_matches_original("link_derived_to_ctl", &oracle_input, &ported_results);
}
