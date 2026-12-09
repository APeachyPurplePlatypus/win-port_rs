//! What the controls of a window keep is read and changed as in the original.

use colonization_rules::control::*;
use colonization_rules::event_table::Handler;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::window_ref::WindowRef;
use original_check::assert_matches_original;

const REFS: [u32; 4] = [0, 1, 0x1060_abe3, u32::MAX];
const NUMBERS: [i16; 5] = [0, 1, -1, 0x1234, i16::MIN];
const FOCUS_BYTES: [i8; 5] = [0, 1, -1, i8::MAX, i8::MIN];

/// Controls whose facts all differ from one another.
fn controls() -> Vec<Control> {
    let mut all = Vec::new();
    for (place, number) in NUMBERS.into_iter().enumerate() {
        let reference = REFS[place % REFS.len()];
        all.push(Control {
            kind: number,
            id: number.wrapping_add(3),
            window: WindowRef(reference),
            system_window: number.wrapping_mul(5) ^ 0x55,
            next: FarPointer(!reference),
            initial_focus: FOCUS_BYTES[place],
            ..Control::default()
        });
    }
    all
}

fn extend_with_control(bytes: &mut Vec<u8>, control: &Control) {
    bytes.extend(control.kind.to_le_bytes());
    bytes.extend(control.id.to_le_bytes());
    bytes.extend(control.window.0.to_le_bytes());
    bytes.extend(control.system_window.to_le_bytes());
    bytes.extend(control.next.0.to_le_bytes());
    bytes.extend(control.initial_focus.to_le_bytes());
}

fn number_result(number: impl Into<i32>) -> [u8; 4] {
    number.into().to_le_bytes()
}

type ControlGetter = fn(&Control) -> [u8; 4];

#[test]
fn each_control_getter_matches_the_original() {
    const GETTERS: [(&str, ControlGetter); 7] = [
        ("ctl_next_1060_abe3", |control| {
            ctl_next_1060_abe3(control).0.to_le_bytes()
        }),
        ("ctl_id_1060_abca", |control| {
            number_result(ctl_id_1060_abca(control))
        }),
        ("ctl_kind_1060_ac19", |control| {
            number_result(ctl_kind_1060_ac19(control))
        }),
        ("ctl_hwnd_1060_ac4a", |control| {
            number_result(ctl_hwnd_1060_ac4a(control))
        }),
        ("ctl_window_1060_ab51", |control| {
            ctl_window_1060_ab51(control).0.to_le_bytes()
        }),
        ("ctl_window_1050_948e", |control| {
            ctl_window_1050_948e(control).0.to_le_bytes()
        }),
        ("get_initial_focus", |control| {
            number_result(get_initial_focus(control))
        }),
    ];
    for (routine, get) in GETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for control in controls() {
            extend_with_control(&mut oracle_input, &control);
            ported_results.extend(get(&control));
            extend_with_control(&mut ported_results, &control);
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
fn set_initial_focus_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut control in controls() {
        extend_with_control(&mut oracle_input, &control);
        set_initial_focus(&mut control);
        extend_with_control(&mut ported_results, &control);
    }
    assert_matches_original("set_initial_focus", &oracle_input, &ported_results);
}

fn extend_with_button(bytes: &mut Vec<u8>, button: &Button) {
    bytes.extend(button.action.0.to_le_bytes());
    bytes.extend(button.enabled.to_le_bytes());
}

/// Each button with each routine it may be given.
fn for_each_button_case(mut visit: impl FnMut(Button, Handler)) -> Vec<u8> {
    let mut oracle_input = Vec::new();
    for action in REFS {
        for enabled in NUMBERS {
            for given in REFS {
                let button = Button {
                    system_window: 0,
                    action: Handler(action),
                    enabled,
                    color: 0,
                };
                extend_with_button(&mut oracle_input, &button);
                oracle_input.extend(given.to_le_bytes());
                visit(button, Handler(given));
            }
        }
    }
    oracle_input
}

#[test]
fn each_button_action_setter_matches_the_original() {
    type ActionSetter = fn(&mut Button, Handler);
    const SETTERS: [(&str, ActionSetter); 5] = [
        ("set_button_action_1058_c17f", set_button_action_1058_c17f),
        ("set_button_action_1030_e5bf", set_button_action_1030_e5bf),
        ("set_button_action_1010_eaf5", set_button_action_1010_eaf5),
        ("set_button_action_1048_e087", set_button_action_1048_e087),
        ("set_button_action_1050_8b2c", set_button_action_1050_8b2c),
    ];
    for (routine, set_action) in SETTERS {
        let mut ported_results = Vec::new();
        let oracle_input = for_each_button_case(|mut button, given| {
            set_action(&mut button, given);
            extend_with_button(&mut ported_results, &button);
        });
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
fn get_button_enabled_matches_the_original() {
    let mut ported_results = Vec::new();
    let oracle_input = for_each_button_case(|button, _| {
        ported_results.extend(number_result(get_button_enabled_1060_ac31(&button)));
        extend_with_button(&mut ported_results, &button);
    });
    assert_matches_original(
        "get_button_enabled_1060_ac31",
        &oracle_input,
        &ported_results,
    );
}

fn extend_with_check_box(bytes: &mut Vec<u8>, check: &CheckBox) {
    bytes.extend(check.checked.to_le_bytes());
    bytes.extend(check.enabled.to_le_bytes());
}

/// Each check box with each number its setter may be given.
fn for_each_check_box_case(mut visit: impl FnMut(CheckBox, i16)) -> Vec<u8> {
    let mut oracle_input = Vec::new();
    for checked in NUMBERS {
        for enabled in NUMBERS {
            for given in NUMBERS {
                let check = CheckBox {
                    checked,
                    enabled,
                    ..CheckBox::default()
                };
                extend_with_check_box(&mut oracle_input, &check);
                oracle_input.extend(given.to_le_bytes());
                visit(check, given);
            }
        }
    }
    oracle_input
}

#[test]
fn each_check_box_getter_matches_the_original() {
    type CheckGetter = fn(&CheckBox) -> i16;
    const GETTERS: [(&str, CheckGetter); 2] = [
        ("get_check_enabled_1060_ac63", get_check_enabled_1060_ac63),
        ("get_checked_1050_8d83", get_checked_1050_8d83),
    ];
    for (routine, get) in GETTERS {
        let mut ported_results = Vec::new();
        let oracle_input = for_each_check_box_case(|check, _| {
            ported_results.extend(number_result(get(&check)));
            extend_with_check_box(&mut ported_results, &check);
        });
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
fn set_checked_matches_the_original() {
    let mut ported_results = Vec::new();
    let oracle_input = for_each_check_box_case(|mut check, given| {
        set_checked_1050_87a2(&mut check, given);
        extend_with_check_box(&mut ported_results, &check);
    });
    assert_matches_original("set_checked_1050_87a2", &oracle_input, &ported_results);
}

type OneActionSetter = fn(Handler, Handler) -> Handler;

fn image_button_after(
    set_action: fn(&mut ImageButton, Handler),
    before: Handler,
    given: Handler,
) -> Handler {
    let mut button = ImageButton {
        on_click: before,
        ..ImageButton::default()
    };
    set_action(&mut button, given);
    button.on_click
}

fn region_after(set_action: fn(&mut Region, Handler), before: Handler, given: Handler) -> Handler {
    let mut region = Region {
        on_click: before,
        ..Region::default()
    };
    set_action(&mut region, given);
    region.on_click
}

#[test]
fn each_setter_of_a_control_with_one_action_matches_the_original() {
    const SETTERS: [(&str, OneActionSetter); 9] = [
        ("set_control_action_1048_d65a", |before, given| {
            image_button_after(set_control_action_1048_d65a, before, given)
        }),
        ("set_control_action_1010_eb0f", |before, given| {
            image_button_after(set_control_action_1010_eb0f, before, given)
        }),
        ("set_control_action_1040_aecc", |before, given| {
            image_button_after(set_control_action_1040_aecc, before, given)
        }),
        ("set_control_action_1058_bb68", |before, given| {
            image_button_after(set_control_action_1058_bb68, before, given)
        }),
        ("set_control_action_1060_6584", |before, given| {
            image_button_after(set_control_action_1060_6584, before, given)
        }),
        ("set_control_action_1060_6685", |before, given| {
            let mut bar = ScrollBar {
                on_change: before,
                ..ScrollBar::default()
            };
            set_control_action_1060_6685(&mut bar, given);
            bar.on_change
        }),
        ("set_region_click_1010_e93f", |before, given| {
            region_after(set_region_click_1010_e93f, before, given)
        }),
        ("set_region_click_1048_e033", |before, given| {
            region_after(set_region_click_1048_e033, before, given)
        }),
        ("set_region_click_1050_89cd", |before, given| {
            region_after(set_region_click_1050_89cd, before, given)
        }),
    ];
    for (routine, action_after) in SETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for before in REFS {
            for given in REFS {
                oracle_input.extend(before.to_le_bytes());
                oracle_input.extend(given.to_le_bytes());
                let after = action_after(Handler(before), Handler(given));
                ported_results.extend(after.0.to_le_bytes());
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

fn extend_with_radios(bytes: &mut Vec<u8>, radios: &RadioSet) {
    bytes.extend(radios.on_double_click.0.to_le_bytes());
    bytes.extend(radios.current_item.to_le_bytes());
    bytes.extend(radios.items.0.to_le_bytes());
}

/// Each radio set with each routine and each button its setters may be given.
fn for_each_radio_case(mut visit: impl FnMut(RadioSet, Handler, i16)) -> Vec<u8> {
    let mut oracle_input = Vec::new();
    for on_double_click in REFS {
        for current_item in NUMBERS {
            for (place, given_action) in REFS.into_iter().enumerate() {
                let given_item = NUMBERS[place];
                let radios = RadioSet {
                    on_double_click: Handler(on_double_click),
                    count: !current_item,
                    current_item,
                    items: FarPointer(!on_double_click ^ 0x0101),
                    ..RadioSet::default()
                };
                extend_with_radios(&mut oracle_input, &radios);
                oracle_input.extend(given_action.to_le_bytes());
                oracle_input.extend(given_item.to_le_bytes());
                visit(radios, Handler(given_action), given_item);
            }
        }
    }
    oracle_input
}

#[test]
fn get_cur_item_matches_the_original() {
    let mut ported_results = Vec::new();
    let oracle_input = for_each_radio_case(|radios, _, _| {
        ported_results.extend(number_result(get_cur_item_1050_848f(&radios)));
        extend_with_radios(&mut ported_results, &radios);
    });
    assert_matches_original("get_cur_item_1050_848f", &oracle_input, &ported_results);
}

#[test]
fn get_items_matches_the_original() {
    let mut ported_results = Vec::new();
    let oracle_input = for_each_radio_case(|radios, _, _| {
        ported_results.extend(get_items_1060_ac7c(&radios).0.to_le_bytes());
        extend_with_radios(&mut ported_results, &radios);
    });
    assert_matches_original("get_items_1060_ac7c", &oracle_input, &ported_results);
}

#[test]
fn set_cur_item_matches_the_original() {
    let mut ported_results = Vec::new();
    let oracle_input = for_each_radio_case(|mut radios, _, given_item| {
        set_cur_item_1050_88f0(&mut radios, given_item);
        extend_with_radios(&mut ported_results, &radios);
    });
    assert_matches_original("set_cur_item_1050_88f0", &oracle_input, &ported_results);
}

#[test]
fn set_radio_dblclk_matches_the_original() {
    let mut ported_results = Vec::new();
    let oracle_input = for_each_radio_case(|mut radios, given_action, _| {
        set_radio_dblclk_1050_88d6(&mut radios, given_action);
        extend_with_radios(&mut ported_results, &radios);
    });
    assert_matches_original("set_radio_dblclk_1050_88d6", &oracle_input, &ported_results);
}
