//! The fonts and colours of the controls are set as in the original, and so are the marks
//! that say a dialog is done or the game is to end.

use colonization_rules::control_look::*;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::game::Game;
use colonization_rules::window_marks::{
    set_done_flag_1008_b362, set_done_flag_1008_b37c, set_quit_flag,
};
use original_check::assert_matches_original;

const POINTERS: [u32; 4] = [0, 1, 0x1050_85b5, u32::MAX];
const BYTES: [u8; 4] = [0, 1, 0x7f, 0xff];

/// A look with nothing set, and one whose every pointer and byte differs from the others.
fn looks() -> [ControlLook; 2] {
    [
        ControlLook::UNSET,
        ControlLook {
            button_font: FarPointer(0x1010_0101),
            control_font: FarPointer(0x1010_0202),
            editbox_font: FarPointer(0x1010_0303),
            default_font: FarPointer(0x1010_0404),
            popup_font: FarPointer(0x1010_0505),
            wrap_font: FarPointer(0x1010_0606),
            pointer_at_2504: FarPointer(0x1010_0707),
            check_color_enabled: 0x11,
            check_color_disabled: 0x22,
            radio_color_enabled: 0x33,
            radio_color_disabled: 0x44,
            popup_text_color: 0x55,
            popup_hilite_color: 0x66,
            popup_third_setting: 0x77,
            popup_fourth_setting: 0x88,
        },
    ]
}

fn extend_with_look(bytes: &mut Vec<u8>, look: &ControlLook) {
    for pointer in [
        look.button_font,
        look.control_font,
        look.editbox_font,
        look.default_font,
        look.popup_font,
        look.wrap_font,
        look.pointer_at_2504,
    ] {
        bytes.extend(pointer.0.to_le_bytes());
    }
    bytes.extend([
        look.check_color_enabled,
        look.check_color_disabled,
        look.radio_color_enabled,
        look.radio_color_disabled,
        look.popup_text_color,
        look.popup_hilite_color,
        look.popup_third_setting,
        look.popup_fourth_setting,
    ]);
}

/// Each look with each pointer and each four bytes a routine may be given; the four bytes
/// all differ unless the first is nought.
fn assert_look_routine_matches(routine: &str, change: impl Fn(&mut Game, FarPointer, [u8; 4])) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for look in looks() {
        for pointer in POINTERS {
            for first_byte in BYTES {
                let given_bytes =
                    std::array::from_fn(|place| first_byte.wrapping_mul(1 + place as u8));
                extend_with_look(&mut oracle_input, &look);
                oracle_input.extend(pointer.to_le_bytes());
                oracle_input.extend(given_bytes);
                let mut game = Game::blank();
                game.control_look = look;
                change(&mut game, FarPointer(pointer), given_bytes);
                extend_with_look(&mut ported_results, &game.control_look);
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn each_pointer_of_the_look_is_set_as_in_the_original() {
    type PointerSetter = fn(&mut Game, FarPointer);
    const SETTERS: [(&str, PointerSetter); 9] = [
        ("set_button_font_1008_d033", set_button_font_1008_d033),
        ("set_button_font_1010_ea9e", set_button_font_1010_ea9e),
        ("set_button_font_1050_85b5", set_button_font_1050_85b5),
        ("set_control_font_1050_8598", set_control_font_1050_8598),
        ("set_editbox_font_1050_85ef", set_editbox_font_1050_85ef),
        ("set_default_font_ref", set_default_font_ref),
        ("set_popup_font", set_popup_font),
        ("set_wrap_font", set_wrap_font),
        ("set_ptr_2504", set_ptr_2504),
    ];
    for (routine, set_pointer) in SETTERS {
        assert_look_routine_matches(routine, |game, pointer, _| set_pointer(game, pointer));
    }
}

#[test]
fn each_colour_of_the_look_is_set_as_in_the_original() {
    type ColorSetter = fn(&mut Game, u8);
    const SETTERS: [(&str, ColorSetter); 6] = [
        ("set_check_color_off", set_check_color_off),
        (
            "set_check_color_off_1010_e43e",
            set_check_color_off_1010_e43e,
        ),
        ("set_check_color_on", set_check_color_on),
        ("set_check_color_on_1010_e423", set_check_color_on_1010_e423),
        ("set_radio_color_off", set_radio_color_off),
        ("set_radio_color_on", set_radio_color_on),
    ];
    for (routine, set_color) in SETTERS {
        assert_look_routine_matches(routine, |game, _, bytes| set_color(game, bytes[0]));
    }
}

#[test]
fn set_four_bytes_matches_the_original() {
    assert_look_routine_matches("set_four_bytes", |game, _, bytes| {
        set_four_bytes(game, bytes[0], bytes[1], bytes[2], bytes[3])
    });
}

/// Each mark down and up beforehand. The original keeps a mark as a number and the port
/// as a truth, so a mark is given as nought or one.
fn assert_mark_routine_matches(routine: &str, raise: impl Fn(&mut Game) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for was_done in [false, true] {
        for was_quitting in [false, true] {
            oracle_input.extend(i16::from(was_done).to_le_bytes());
            oracle_input.extend(i16::from(was_quitting).to_le_bytes());
            let mut game = Game::blank();
            game.is_dialog_done = was_done;
            game.is_quitting = was_quitting;
            let result = raise(&mut game);
            ported_results.extend(result.to_le_bytes());
            ported_results.extend(i16::from(game.is_dialog_done).to_le_bytes());
            ported_results.extend(i16::from(game.is_quitting).to_le_bytes());
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn each_done_mark_is_raised_as_in_the_original() {
    assert_mark_routine_matches("set_done_flag_1008_b362", |game| {
        set_done_flag_1008_b362(game);
        0
    });
    assert_mark_routine_matches("set_done_flag_1008_b37c", |game| {
        set_done_flag_1008_b37c(game);
        0
    });
}

#[test]
fn set_quit_flag_matches_the_original() {
    assert_mark_routine_matches("set_quit_flag", set_quit_flag);
}
