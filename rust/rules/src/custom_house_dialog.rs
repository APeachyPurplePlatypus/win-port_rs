//! The dialog where a person picks the goods a colony's custom house sells.

use crate::colony_screen_redraw::{colony_change_mode, ColonyScreenParts};
use crate::control_chain::Controls;
use crate::control_look::{set_check_color_off_1010_e43e, set_check_color_on_1010_e423};
use crate::current::set_colony;
use crate::custom_house::{custom_sell, custom_set};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_get_check, popup_item, popup_set_check};
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1010_e4b1;
use crate::popup_text::PopupFonts;
use crate::text::strings;
use crate::text_dialogs::show_plain_step_1010_e484;
use crate::window_caption::TitledWindow;
use crate::window_classes::ReportWindowParts;
use crate::window_object::DialogWindow;
use crate::window_ref::Screen;
use crate::window_system::{
    win_disable_1010_e459, win_enable_1010_e4d4, win_show_and_focus_1010_e4ff,
};

const CUSTOM_HOUSE_POPUP_BYTES: u16 = 0x800;
const CUSTOM_HOUSE_TEXT: &[u8] = b"CUSTOM";
const GOODS_KINDS: i16 = 16;
/// The colours of a check box that can be changed and of one that cannot.
const CHECK_COLOR_ENABLED: u8 = 12;
const CHECK_COLOR_DISABLED: u8 = 7;

/// The colony screen's window object: its window and its controls.
pub struct ColonyWindowObject<'a> {
    pub screen: &'a mut Screen,
    pub dialog: &'a DialogWindow,
}

/// The original's `colony_custom_house`: asks a person which goods the custom house of the
/// colony in `custom_house_colony` sells, a box for each kind of goods checked where it does,
/// and records the boxes as they are left. The colony screen takes no input meanwhile; after
/// it the main window takes none, the colony screen takes the keyboard and is drawn again.
#[allow(clippy::too_many_arguments)]
pub fn colony_custom_house(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: ColonyScreenParts,
    title: TitledWindow,
    colony_window: ColonyWindowObject,
    fonts: PopupFonts,
) {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        CUSTOM_HOUSE_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    set_check_color_on_1010_e423(game, CHECK_COLOR_ENABLED);
    set_check_color_off_1010_e43e(game, CHECK_COLOR_DISABLED);
    set_colony(game, game.custom_house_colony);
    win_disable_1010_e459(host, colony_window.screen);
    show_plain_step_1010_e484(
        game,
        host,
        controls,
        report,
        &mut popup,
        CUSTOM_HOUSE_TEXT,
        fonts,
    );
    for goods in 0..GOODS_KINDS {
        let name = strings(&game.text_pool, game.goods_name_words[goods as usize]).to_vec();
        let font = popup.font;
        let box_id = goods + 1;
        popup_item(host, &mut popup, &font, &name, box_id);
        popup_set_check(&mut popup, box_id, custom_sell(game, goods));
    }
    popup_run_thunk_1010_e4b1(game, host, controls, &mut popup, report);
    for goods in 0..GOODS_KINDS {
        let is_sold = popup_get_check(&popup, goods + 1) != 0;
        custom_set(game, goods, is_sold);
    }
    win_disable_1010_e459(host, &mut game.main_window);
    win_enable_1010_e4d4(host, colony_window.screen);
    win_show_and_focus_1010_e4ff(host, controls, colony_window.screen, colony_window.dialog);
    colony_change_mode(game, host, controls, report, parts, title, fonts);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}
