//! The list of goods a person picks one kind from.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1028_e46b;
use crate::popup_sizing::HAS_A_CANCEL_BUTTON;
use crate::popup_text::PopupFonts;
use crate::text::strings;
use crate::text_dialogs::show_plain_dialog_1028_e43b;
use crate::window_classes::ReportWindowParts;

const CARGO_POPUP_BYTES: u16 = 0x800;
const PLAIN_DIALOG: i16 = 0;
const GOODS_COUNT: i16 = 16;
/// Each kind of goods is listed with the id one above its number, and the popup answers with
/// the id of the item picked and one more.
const ID_ABOVE_GOODS: i16 = 1;
const ANSWER_ABOVE_ID: i16 = 1;

/// The original's `choose_cargo`: asks a person, with the text `title`, to pick one of the
/// sixteen kinds of goods, listed by name. Gives the goods picked; cancelled, below nought.
pub fn choose_cargo(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    title: &[u8],
    fonts: PopupFonts,
) -> i16 {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        CARGO_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    show_plain_dialog_1028_e43b(
        game,
        host,
        controls,
        report,
        &mut popup,
        title,
        PLAIN_DIALOG,
        fonts,
    );
    popup.flags |= HAS_A_CANCEL_BUTTON;
    let font = popup.font;
    for goods in 0..GOODS_COUNT {
        let name = strings(&game.text_pool, game.goods_name_words[goods as usize]);
        popup_item(host, &mut popup, &font, name, goods + ID_ABOVE_GOODS);
    }
    let answer = popup_run_thunk_1028_e46b(game, host, controls, &mut popup, report);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    answer
        .wrapping_sub(ANSWER_ABOVE_ID)
        .wrapping_sub(ID_ABOVE_GOODS)
}
