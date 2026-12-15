//! The order to throw a ship's cargo overboard.

use crate::cargo::{get_cargo, get_cargo_amount, unload_cargo};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_portrait::NO_PORTRAIT;
use crate::popup_running::popup_run_thunk_1008_cd83;
use crate::popup_text::PopupFonts;
use crate::text::{say_number, say_string, space_string, strings, terminated_text, TERMINATOR};
use crate::text_dialogs::show_plain_dialog_1008_cd53;
use crate::unit::Unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "orders_overboard";
const OVERBOARD_POPUP_BYTES: u16 = 0x800;
const OVERBOARD: &[u8] = b"OVERBOARD";
const PLAIN_DIALOG: i16 = 0;
const FIRST_FIGURE: i16 = 0;
const MISC_NOTHING: usize = 32;
/// The item that throws nothing away. Every other item's id is its cargo slot.
const NOTHING_ITEM: i16 = 0x63;
/// The popup answers with the id of the item picked and one more.
const ANSWER_ABOVE_ID: i16 = 1;
const LINE_BYTES: usize = 0x50;

/// A cargo slot's line: how much it holds, then the goods' name.
pub(crate) fn cargo_line(game: &Game, unit: i16, slot: i16) -> [u8; LINE_BYTES] {
    let goods = get_cargo(&game.units, unit, slot);
    let amount = get_cargo_amount(&game.units, unit, slot);
    let mut line = [TERMINATOR; LINE_BYTES];
    say_number(&mut line, amount);
    space_string(&mut line);
    say_string(
        &mut line,
        &game.text_pool,
        game.goods_name_words[goods as usize],
    );
    line
}

fn selected_record(game: &Game, unit: i16) -> &Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"))
}

/// Asks which of the unit's cargo slots to throw away, and gives the slot picked, if any.
fn ask_slot_to_throw(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
    unit: i16,
    fonts: PopupFonts,
) -> Option<i16> {
    let slot_count = i16::from(selected_record(game, unit).cargo_count());
    if slot_count == 0 {
        return None;
    }
    game.popup_figure = FIRST_FIGURE;
    show_plain_dialog_1008_cd53(
        game,
        host,
        controls,
        report,
        popup,
        OVERBOARD,
        PLAIN_DIALOG,
        fonts,
    );
    let font = popup.font;
    let nothing = strings(&game.text_pool, game.misc_words[MISC_NOTHING]);
    popup_item(host, popup, &font, nothing, NOTHING_ITEM);
    for slot in 0..slot_count {
        let line = cargo_line(game, unit, slot);
        popup_item(host, popup, &font, terminated_text(&line, 0, ROUTINE), slot);
    }
    let answer = popup_run_thunk_1008_cd83(game, host, controls, popup, report);
    let picked = answer.wrapping_sub(ANSWER_ABOVE_ID);
    (picked >= 0 && picked != NOTHING_ITEM).then_some(picked)
}

/// The original's `orders_overboard`: asks which of the selected unit's cargo slots to throw
/// overboard, and throws it away. A unit carrying nothing is not asked.
pub fn orders_overboard(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let unit = game.header.selected_unit();
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        OVERBOARD_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let slot = ask_slot_to_throw(game, host, controls, &mut popup, report, unit, fonts);
    if let Some(slot) = slot {
        unload_cargo(game, unit, slot);
    }
    game.popup_figure = NO_PORTRAIT;
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}
