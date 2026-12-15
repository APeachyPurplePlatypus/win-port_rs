//! The cheat menu's entry that wipes out a tribe.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_redraw::draw_map;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::nation_words::get_name;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::{popup_ctor, popup_setup_plain_1048_e387};
use crate::popup_running::popup_run_thunk_1048_de13;
use crate::popup_text::PopupFonts;
use crate::text::strings;
use crate::tribe::TRIBE_COUNT;
use crate::tribe_ending::kill_tribe;
use crate::window_classes::ReportWindowParts;

const TRIBE_POPUP_BYTES: u16 = 0x800;
/// The popup answers with the id of the item picked and one more; an item's id is its tribe.
const ANSWER_ABOVE_ID: i16 = 1;

/// The original's `CheatMenuBlow`: unless every tribe is gone, offers the tribes left by
/// name, and wipes out the one picked. The map is drawn afresh either way.
pub fn cheat_menu_blow(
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
        TRIBE_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let is_any_tribe_left = game.tribes.iter().any(|tribe| !tribe.is_destroyed());
    if is_any_tribe_left {
        let answer = ask_tribe_to_wipe_out(game, host, controls, &mut popup, report, fonts);
        if answer > 0 {
            kill_tribe(
                game,
                host,
                controls,
                report,
                answer - ANSWER_ABOVE_ID,
                fonts,
            );
        }
    }
    draw_map(game, host, controls, report, true, fonts);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

/// Lists the tribes left by name, and gives the popup's answer.
fn ask_tribe_to_wipe_out(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    popup_setup_plain_1048_e387(game, host, controls, popup, fonts.normal);
    let font = popup.font;
    for tribe in 0..TRIBE_COUNT as i16 {
        if game.tribes[tribe as usize].is_destroyed() {
            continue;
        }
        let name = get_name(game, tribe + i16::from(EUROPEAN_NATION_COUNT));
        popup_item(host, popup, &font, strings(&game.text_pool, name), tribe);
    }
    popup_run_thunk_1048_de13(game, host, controls, popup, report)
}
