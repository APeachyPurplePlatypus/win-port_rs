//! The colony reports and labels a person turns on and off.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_get_check, popup_set_check};
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1048_de13;
use crate::popup_text::PopupFonts;
use crate::text_dialogs::show_text_dialog_1048_e35c;
use crate::window_classes::ReportWindowParts;

const OPTIONS_POPUP_BYTES: u16 = 0x800;
const OPTIONS_TEXT: &[u8] = b"COLONYOPTIONS";

/// The option each check box of the popup turns off when it is left unchecked, in the order
/// of the boxes: labels on buildings, labels on cargo and terrain, then the reports of
/// colonists trained, food shortages, raw materials shortages, tools needed, inefficient
/// government, new cargoes, Sons of Liberty membership and rebel majorities.
const OPTION_OF_EACH_BOX: [i16; 10] = [
    0x0002, 0x0001, 0x0080, 0x0040, 0x0020, 0x0010, 0x0008, 0x0004, 0x0100, 0x0200,
];
const EVERY_OPTION: i16 = 0x03ff;

/// The original's `game_colony_options`: shows each colony report and label that is on as
/// a checked box, and turns off each one whose box the person leaves unchecked.
pub fn game_colony_options(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        OPTIONS_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    show_text_dialog_1048_e35c(
        game,
        host,
        controls,
        report,
        &mut popup,
        OPTIONS_TEXT,
        fonts,
    );
    let options_before = game.header.colony_options();
    for (check_box, option) in (0..).zip(OPTION_OF_EACH_BOX) {
        let is_on = options_before & option == 0;
        popup_set_check(&mut popup, check_box, i16::from(is_on));
    }
    popup_run_thunk_1048_de13(game, host, controls, &mut popup, report);
    let mut options = game.header.colony_options() & !EVERY_OPTION;
    for (check_box, option) in (0..).zip(OPTION_OF_EACH_BOX) {
        if popup_get_check(&popup, check_box) == 0 {
            options |= option;
        }
    }
    game.header.set_colony_options(options);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}
