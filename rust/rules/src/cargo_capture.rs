//! Which of a beaten ship's cargo slots the winning ship takes.

use crate::arithmetic::sort_16x16;
use crate::cargo::{get_cargo, get_cargo_amount};
use crate::cargo_dumping::cargo_line;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::nation::is_played_by_a_person;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1020_a903;
use crate::popup_text::PopupFonts;
use crate::stack::cargo_check;
use crate::text::{strings, terminated_text};
use crate::text_dialogs::show_plain_dialog_1020_a8d3;
use crate::unit::Unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "capture_cargo";
const CAPTURE_POPUP_BYTES: u16 = 0x800;
const PICK_A_CARGO: &[u8] = b"PICKACARGO";
const PLAIN_DIALOG: i16 = 0;
const MISC_NOTHING: usize = 32;
/// The item that takes nothing. Every other item's id is its cargo slot.
const NOTHING_ITEM: i16 = 0x63;
/// The popup answers with the id of the item picked and one more.
const ANSWER_ABOVE_ID: i16 = 1;
/// The most cargo slots the original's lists for scoring them hold.
const MOST_CARGO_SLOTS: usize = 6;
const ROOM_FOR_ONE_LOAD: i16 = 1;
const FIRST_SLOT: i16 = 0;
/// What [`capture_cargo`] gives when no slot is taken.
pub const NO_SLOT_TAKEN: i16 = -1;

/// The original's `capture_cargo`: which of the beaten unit's cargo slots the winning unit
/// takes, or [`NO_SLOT_TAKEN`]. A winner with room for the whole hold takes the first slot; a
/// person is asked which to take; a computer player takes the slot worth most to it. Notes
/// in `cargo_captured` whether the capture is to be announced.
pub fn capture_cargo(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    loser: i16,
    winner: i16,
    fonts: PopupFonts,
) -> i16 {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        CAPTURE_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let slot = slot_to_take(
        game, host, controls, &mut popup, report, loser, winner, fonts,
    );
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    slot
}

#[allow(clippy::too_many_arguments)]
fn slot_to_take(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
    loser: i16,
    winner: i16,
    fonts: PopupFonts,
) -> i16 {
    let nation = i16::from(unit_record(game, winner).owner_nation());
    let slot_count = i16::from(unit_record(game, loser).cargo_count());
    game.cargo_captured = 0;
    if slot_count == 0 {
        return NO_SLOT_TAKEN;
    }
    game.cargo_captured = 1;
    if cargo_check(game, winner, ROOM_FOR_ONE_LOAD, true) >= slot_count {
        return FIRST_SLOT;
    }
    if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        return slot_a_person_picks(game, host, controls, popup, report, loser, fonts);
    }
    most_valuable_slot(game, loser, nation, slot_count)
}

#[allow(clippy::too_many_arguments)]
fn slot_a_person_picks(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
    loser: i16,
    fonts: PopupFonts,
) -> i16 {
    show_plain_dialog_1020_a8d3(
        game,
        host,
        controls,
        report,
        popup,
        PICK_A_CARGO,
        PLAIN_DIALOG,
        fonts,
    );
    let font = popup.font;
    let nothing = strings(&game.text_pool, game.misc_words[MISC_NOTHING]);
    popup_item(host, popup, &font, nothing, NOTHING_ITEM);
    let slot_count = i16::from(unit_record(game, loser).cargo_count());
    for slot in 0..slot_count {
        let line = cargo_line(game, loser, slot);
        popup_item(host, popup, &font, terminated_text(&line, 0, ROUTINE), slot);
    }
    let answer = popup_run_thunk_1020_a903(game, host, controls, popup, report);
    // BUG(1995) B110: the answer is the item's id and one more, so "nothing" never matches.
    if answer == NOTHING_ITEM {
        return NO_SLOT_TAKEN;
    }
    if answer <= 0 {
        return FIRST_SLOT;
    }
    game.cargo_captured = 0;
    answer.wrapping_sub(ANSWER_ABOVE_ID)
}

/// The slot whose goods, by amount, are worth most to `nation`: the last after sorting them
/// by worth.
fn most_valuable_slot(game: &Game, loser: i16, nation: i16, slot_count: i16) -> i16 {
    let scored_count = slot_count as usize;
    assert!(
        scored_count <= MOST_CARGO_SLOTS,
        "{ROUTINE} scores {scored_count} cargo slots, past the {MOST_CARGO_SLOTS} its lists hold"
    );
    let goods_values = game.goods_values.get(nation as usize).unwrap_or_else(|| {
        panic!("{ROUTINE} reads the goods values of nation {nation}, past the European ones")
    });
    let mut slots = [0; MOST_CARGO_SLOTS];
    let mut values = [0; MOST_CARGO_SLOTS];
    for slot in 0..slot_count {
        let goods = get_cargo(&game.units, loser, slot);
        let amount = get_cargo_amount(&game.units, loser, slot);
        slots[slot as usize] = slot;
        values[slot as usize] = i16::from(goods_values[goods as usize]).wrapping_mul(amount);
    }
    sort_16x16(slot_count, &mut slots, &mut values);
    slots[scored_count - 1]
}

fn unit_record(game: &Game, unit: i16) -> &Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"))
}
