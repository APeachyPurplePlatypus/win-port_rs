//! How the controls of every window look: the fonts they are written in and their colours.

use crate::far_pointer::FarPointer;
use crate::game::Game;

/// Where the original keeps its sixteen-point font, as `import/addresses.json` records it:
/// the number of its segment above its place in that segment.
pub const FONT16: FarPointer = FarPointer((34 << 16) | 9448);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControlLook {
    pub button_font: FarPointer,
    pub control_font: FarPointer,
    pub editbox_font: FarPointer,
    pub default_font: FarPointer,
    pub popup_font: FarPointer,
    pub wrap_font: FarPointer,
    pub pointer_at_2504: FarPointer,
    pub check_color_enabled: u8,
    pub check_color_disabled: u8,
    pub radio_color_enabled: u8,
    pub radio_color_disabled: u8,
    pub popup_text_color: u8,
    pub popup_hilite_color: u8,
    pub popup_third_setting: u8,
    pub popup_fourth_setting: u8,
}

impl ControlLook {
    pub const UNSET: ControlLook = ControlLook {
        button_font: FarPointer::NONE,
        control_font: FarPointer::NONE,
        editbox_font: FarPointer::NONE,
        default_font: FarPointer::NONE,
        popup_font: FarPointer::NONE,
        wrap_font: FarPointer::NONE,
        pointer_at_2504: FarPointer::NONE,
        check_color_enabled: 0,
        check_color_disabled: 0,
        radio_color_enabled: 0,
        radio_color_disabled: 0,
        popup_text_color: 0,
        popup_hilite_color: 0,
        popup_third_setting: 0,
        popup_fourth_setting: 0,
    };
}

/// The original's `set_button_font_1008_d033`: names the font buttons are written in.
pub fn set_button_font_1008_d033(game: &mut Game, font: FarPointer) {
    game.control_look.button_font = font;
}

/// The original's `set_button_font_1010_ea9e`: names the font buttons are written in.
pub fn set_button_font_1010_ea9e(game: &mut Game, font: FarPointer) {
    game.control_look.button_font = font;
}

/// The original's `set_button_font_1050_85b5`: names the font buttons are written in.
pub fn set_button_font_1050_85b5(game: &mut Game, font: FarPointer) {
    game.control_look.button_font = font;
}

/// The original's `set_control_font_1050_8598`: names the font check boxes and radio sets are
/// written in.
pub fn set_control_font_1050_8598(game: &mut Game, font: FarPointer) {
    game.control_look.control_font = font;
}

/// The original's `set_editbox_font_1050_85ef`: names the font edit boxes are written in.
pub fn set_editbox_font_1050_85ef(game: &mut Game, font: FarPointer) {
    game.control_look.editbox_font = font;
}

/// The original's `set_default_font_ref`: names the font used where no other is named.
pub fn set_default_font_ref(game: &mut Game, font: FarPointer) {
    game.control_look.default_font = font;
}

/// The original's `set_popup_font`: names the font popups are written in.
pub fn set_popup_font(game: &mut Game, font: FarPointer) {
    game.control_look.popup_font = font;
}

/// The original's `reset_popup_font`: goes back to the font popups are written in when no
/// other was named.
pub fn reset_popup_font(game: &mut Game) {
    game.control_look.popup_font = FONT16;
}

/// The original's `set_wrap_font`: names the font wrapped text is measured in.
pub fn set_wrap_font(game: &mut Game, font: FarPointer) {
    game.control_look.wrap_font = font;
}

/// The original's `set_ptr_2504`: sets a pointer kept beside the popup colours, which nothing
/// ported so far reads.
pub fn set_ptr_2504(game: &mut Game, pointer: FarPointer) {
    game.control_look.pointer_at_2504 = pointer;
}

/// The original's `set_check_color_off`: sets the colour of a check box that cannot be changed.
pub fn set_check_color_off(game: &mut Game, color: u8) {
    game.control_look.check_color_disabled = color;
}

/// The original's `set_check_color_off_1010_e43e`: sets the colour of a check box that cannot
/// be changed.
pub fn set_check_color_off_1010_e43e(game: &mut Game, color: u8) {
    game.control_look.check_color_disabled = color;
}

/// The original's `set_check_color_on`: sets the colour of a check box that can be changed.
pub fn set_check_color_on(game: &mut Game, color: u8) {
    game.control_look.check_color_enabled = color;
}

/// The original's `set_check_color_on_1010_e423`: sets the colour of a check box that can be
/// changed.
pub fn set_check_color_on_1010_e423(game: &mut Game, color: u8) {
    game.control_look.check_color_enabled = color;
}

/// The original's `set_radio_color_off`: sets the colour of a radio set that cannot be changed.
pub fn set_radio_color_off(game: &mut Game, color: u8) {
    game.control_look.radio_color_disabled = color;
}

/// The original's `set_radio_color_on`: sets the colour of a radio set that can be changed.
pub fn set_radio_color_on(game: &mut Game, color: u8) {
    game.control_look.radio_color_enabled = color;
}

/// The original's `set_four_bytes`: sets the colour of a popup's text, the colour of its
/// chosen line, and two settings of popups whose meaning is not known.
pub fn set_four_bytes(
    game: &mut Game,
    text_color: u8,
    hilite_color: u8,
    third_setting: u8,
    fourth_setting: u8,
) {
    let look = &mut game.control_look;
    look.popup_text_color = text_color;
    look.popup_hilite_color = hilite_color;
    look.popup_third_setting = third_setting;
    look.popup_fourth_setting = fourth_setting;
}
