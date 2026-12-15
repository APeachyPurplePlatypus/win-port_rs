//! A change of the crown's tax on the current power, and the colonists' answer to a raise:
//! they may throw goods into the harbour and boycott them rather than pay.

use std::cell::RefCell;

use crate::arithmetic::min_int_1048_db44;
use crate::colony::{self, Colony};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::message_arguments::{
    expand_text_template, popup_say, set_name_slot_1048_de36, set_text_arg_char_1048_de8f,
    set_text_arg_i_1048_db6a,
};
use crate::music::new_mood;
use crate::nation::{
    is_played_by_a_person, Nation, BOYCOTTED_GOODS_OFFSET, TAX_OFFSET, TRADE_AMOUNT_OFFSET,
};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_running::{popup_run_thunk_1048_de13, KING_TRIBE};
use crate::popup_text::PopupFonts;
use crate::record::{
    field_position, table_byte, table_byte_mut, table_i16, table_i32, write_table_i16,
    write_table_i32,
};
use crate::shared_host::SharedHost;
use crate::sound::sound_play;
use crate::text::{append_text, say_string, space_string, terminated_text, TERMINATOR};
use crate::text_dialogs::{ask_text_resource, popm, show_plain_dialog_1048_dde3};
use crate::text_reader::{text_get, text_open};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "raise_taxes";

const GOODS_COUNT: usize = 16;
const FOOD: usize = 0;
const HORSES: usize = 8;
const TOOLS: usize = 14;
const MUSKETS: usize = 15;

const HIGHEST_TAX: i16 = 75;
/// The amount of goods traded in Europe that weighs one in the choice of goods to dump.
const AMOUNT_PER_WEIGHT: i32 = 100;
const MOST_GOODS_DUMPED: i16 = 100;

const TAX_POPUP_BYTES: u16 = 0x800;
const LINE_BYTES: usize = 0x50;
const PLAIN_DIALOG: i16 = 0;
const TAX_OPTIONS_TEXT: &[u8] = b"TAXOPTIONS";
const TEA_PARTY_TEXT: &[u8] = b"TEAPARTY";
const PAY_ITEM: i16 = 0;
const DUMP_ITEM: i16 = 1;
/// The popup's answer when the colonists dump the goods: the second item, counted from 1.
const GOODS_DUMPED: i16 = 2;
const TEA_PARTY_FIGURE: i16 = 1;

const SOUND_OF_MEETING_THE_KING: u16 = 0x3e;
const SOUND_OF_THE_TEA_PARTY: u16 = 0x56;
const MOOD_OF_A_CUT: i16 = 2;

const CHANGE_ARGUMENT: i16 = 0;
const RATE_ARGUMENT: i16 = 1;
const AMOUNT_ARGUMENT: i16 = 0;
const GOODS_SLOT: i16 = 0;
const COLONY_SLOT: i16 = 1;
const POWER_SLOT: i16 = 2;
const DUMPED_GOODS_SLOT: i16 = 3;

/// The goods a colony of the power holds most of, and how much.
#[derive(Clone, Copy)]
struct LargestStock {
    colony: i16,
    amount: i16,
}

/// The text a raise is told with, and the goods the colonists of a colony may dump.
#[derive(Clone, Copy)]
struct Offer<'key> {
    key: &'key [u8],
    colony: i16,
    goods: usize,
}

/// The original's `raise_taxes`: changes the current power's tax by `change`, a cut going
/// no lower than nought and a raise no higher than 75, and tells a person of the change
/// with the text `key`. A person told of a raise may instead have the colonists dump up to
/// 100 of the goods a colony of theirs holds most of: the raise is then taken back and the
/// goods boycotted.
#[allow(clippy::too_many_arguments)]
pub fn raise_taxes(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    key: &[u8],
    change: i16,
    fonts: PopupFonts,
) {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        TAX_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    change_taxes(game, host, controls, report, &mut popup, key, change, fonts);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

#[allow(clippy::too_many_arguments)]
fn change_taxes(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    key: &[u8],
    change: i16,
    fonts: PopupFonts,
) {
    let change = change_tax_rate(game, change);
    if change == 0 || !is_played_by_a_person(&game.nation_texts, game.current.nation, ROUTINE) {
        return;
    }
    let boycotted_goods = boycotted_goods(game);
    let largest_stocks = largest_stocks(game, boycotted_goods);
    let goods_to_dump = goods_to_dump(game, &largest_stocks, boycotted_goods);
    let rate = tax_rate(game);
    let arguments = &mut game.message_arguments;
    set_text_arg_i_1048_db6a(arguments, CHANGE_ARGUMENT, change.wrapping_abs());
    set_text_arg_char_1048_de8f(arguments, RATE_ARGUMENT, rate);
    let offered_goods =
        goods_to_dump.filter(|goods| change >= 0 && !is_boycotted(boycotted_goods, *goods));
    let Some(goods) = offered_goods else {
        announce_change(game, host, controls, report, key, change, fonts);
        return;
    };
    let colony = largest_stocks[goods].colony;
    let offer = Offer { key, colony, goods };
    let answer = offer_to_dump_goods(game, host, controls, report, popup, offer, fonts);
    if answer == GOODS_DUMPED {
        dump_goods(game, host, controls, report, colony, goods, change, fonts);
    }
}

fn tax_position(game: &Game) -> i32 {
    field_position::<Nation>(game.current.nation, TAX_OFFSET)
}

fn tax_rate(game: &Game) -> i8 {
    table_byte(&game.nations, tax_position(game), ROUTINE) as i8
}

fn set_tax_rate(game: &mut Game, rate: i8) {
    let position = tax_position(game);
    *table_byte_mut(&mut game.nations, position, ROUTINE) = rate as u8;
}

/// Changes the tax, a cut going no lower than nought and the rate no higher than 75, both
/// compared in bytes, and gives the change made.
fn change_tax_rate(game: &mut Game, change: i16) -> i16 {
    let rate = tax_rate(game);
    let mut change = change;
    if change < 0 && rate < change.wrapping_neg() as i8 {
        change = i16::from(rate).wrapping_neg();
    }
    let rate = rate.wrapping_add(change as i8);
    if i16::from(rate) > HIGHEST_TAX {
        let excess = i16::from(rate) - HIGHEST_TAX;
        set_tax_rate(game, HIGHEST_TAX as i8);
        return change.wrapping_sub(excess);
    }
    set_tax_rate(game, rate);
    change
}

fn boycotted_goods(game: &Game) -> u16 {
    let position = field_position::<Nation>(game.current.nation, BOYCOTTED_GOODS_OFFSET);
    table_i16(&game.nations, position, ROUTINE) as u16
}

fn is_boycotted(boycotted_goods: u16, goods: usize) -> bool {
    boycotted_goods & 1 << goods != 0
}

fn stock_position(colony: i16, goods: usize) -> i32 {
    field_position::<Colony>(colony, colony::STOCK_OFFSET) + 2 * goods as i32
}

/// For each goods not boycotted, the port of the current power that holds most of it,
/// the first such port where several hold as much.
fn largest_stocks(game: &Game, boycotted_goods: u16) -> [LargestStock; GOODS_COUNT] {
    let mut largest = [LargestStock {
        colony: -1,
        amount: 0,
    }; GOODS_COUNT];
    let power = game.current.nation as u8;
    for colony in 0..game.header.colony_count() {
        let record = record_of(game, colony);
        if record.nation() != power || !record.is_port() {
            continue;
        }
        for (goods, stock) in largest.iter_mut().enumerate() {
            if is_boycotted(boycotted_goods, goods) {
                continue;
            }
            let amount = table_i16(&game.colonies, stock_position(colony, goods), ROUTINE);
            if amount > stock.amount {
                *stock = LargestStock { colony, amount };
            }
        }
    }
    largest
}

fn record_of(game: &Game, colony: i16) -> Colony {
    *game.colonies.get(colony as usize).unwrap_or_else(|| {
        panic!(
            "{ROUTINE} reads colony {colony} of a table that holds {}",
            game.colonies.len()
        )
    })
}

/// How much each goods weighs in the choice of goods to dump: a hundredth of what the
/// power has traded of it in Europe, quartered for horses and muskets and halved for food
/// and tools.
fn goods_weights(game: &Game) -> [i16; GOODS_COUNT] {
    let mut weights = std::array::from_fn(|goods| {
        let position =
            field_position::<Nation>(game.current.nation, TRADE_AMOUNT_OFFSET) + 4 * goods as i32;
        let traded = table_i32(&game.nations, position, ROUTINE);
        (traded.wrapping_abs() / AMOUNT_PER_WEIGHT) as i16
    });
    weights[MUSKETS] >>= 2;
    weights[HORSES] >>= 2;
    weights[TOOLS] >>= 1;
    weights[FOOD] >>= 1;
    weights
}

/// The goods held whose weights, taken off the sum of the weights of all the goods held in
/// order, bring it to nought or below: always the last goods held of any weight.
fn goods_to_dump(
    game: &Game,
    largest_stocks: &[LargestStock; GOODS_COUNT],
    boycotted_goods: u16,
) -> Option<usize> {
    let weights = goods_weights(game);
    let is_held = |goods: usize| largest_stocks[goods].amount != 0;
    let mut weight_left: i32 = (0..GOODS_COUNT)
        .filter(|goods| !is_boycotted(boycotted_goods, *goods) && is_held(*goods))
        .map(|goods| i32::from(weights[goods]))
        .sum();
    (0..GOODS_COUNT)
        .filter(|goods| is_held(*goods))
        .find(|goods| {
            weight_left -= i32::from(weights[*goods]);
            weight_left <= 0
        })
}

/// Tells of the change in a plain message from the crown, with music for a cut and the
/// king's sound for a raise.
fn announce_change(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    key: &[u8],
    change: i16,
    fonts: PopupFonts,
) {
    if change < 0 {
        play_the_mood_of_a_cut(game, host);
    } else {
        sound_play(game, host, SOUND_OF_MEETING_THE_KING);
    }
    game.popup_tribe = KING_TRIBE;
    ask_text_resource(game, host, controls, report, key, fonts);
}

fn play_the_mood_of_a_cut(game: &mut Game, host: &mut (impl CdPlayer + SoundPlayer + TickClock)) {
    let shared = RefCell::new(host);
    new_mood(
        game,
        &mut SharedHost(&shared),
        &mut SharedHost(&shared),
        MOOD_OF_A_CUT,
    );
}

fn colony_name(game: &Game, colony: i16) -> Vec<u8> {
    let record = record_of(game, colony);
    terminated_text(&record.0, colony::NAME_OFFSET, ROUTINE).to_vec()
}

/// Asks whether the colonists pay or dump the goods, the colony and the goods named in the
/// second choice. Gives the answer.
#[allow(clippy::too_many_arguments)]
fn offer_to_dump_goods(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    offer: Offer,
    fonts: PopupFonts,
) -> i16 {
    let Offer { key, colony, goods } = offer;
    let mut line = [TERMINATOR; LINE_BYTES];
    append_text(&mut line, &colony_name(game, colony), ROUTINE);
    space_string(&mut line);
    say_string(&mut line, &game.text_pool, game.goods_name_words[goods]);
    let colony_and_goods = terminated_text(&line, 0, ROUTINE);
    set_name_slot_1048_de36(
        &mut game.message_arguments,
        DUMPED_GOODS_SLOT,
        colony_and_goods,
    );
    game.popup_tribe = KING_TRIBE;
    show_plain_dialog_1048_dde3(
        game,
        host,
        controls,
        report,
        popup,
        key,
        PLAIN_DIALOG,
        fonts,
    );
    text_open(&mut game.text_reader, host, Some(TAX_OPTIONS_TEXT));
    let pay = text_get(&mut game.text_reader).to_vec();
    let font = popup.font;
    popup_item(host, popup, &font, &pay, PAY_ITEM);
    text_get(&mut game.text_reader);
    let mut template = game.text_reader.line;
    expand_text_template(game, &mut template, &mut line);
    game.text_reader.line = template;
    popup_item(
        host,
        popup,
        &font,
        terminated_text(&line, 0, ROUTINE),
        DUMP_ITEM,
    );
    sound_play(game, host, SOUND_OF_MEETING_THE_KING);
    popup_run_thunk_1048_de13(game, host, controls, popup, report)
}

/// The colonists dump up to 100 of the goods, which the colony's bells count; the raise
/// is taken back and the goods boycotted.
#[allow(clippy::too_many_arguments)]
fn dump_goods(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony: i16,
    goods: usize,
    change: i16,
    fonts: PopupFonts,
) {
    set_tax_rate(game, tax_rate(game).wrapping_sub(change as i8));
    let stock = stock_position(colony, goods);
    let held = table_i16(&game.colonies, stock, ROUTINE);
    let dumped = min_int_1048_db44(held, MOST_GOODS_DUMPED);
    write_table_i16(
        &mut game.colonies,
        stock,
        held.wrapping_sub(dumped),
        ROUTINE,
    );
    let bells = field_position::<Colony>(colony, colony::BELLS_OFFSET);
    let rung = table_i32(&game.colonies, bells, ROUTINE).wrapping_add(i32::from(dumped));
    write_table_i32(&mut game.colonies, bells, rung, ROUTINE);

    set_text_arg_i_1048_db6a(&mut game.message_arguments, AMOUNT_ARGUMENT, dumped);
    popup_say(game, GOODS_SLOT, game.goods_name_words[goods]);
    let name = colony_name(game, colony);
    set_name_slot_1048_de36(&mut game.message_arguments, COLONY_SLOT, &name);
    let power = game.current.nation as usize;
    popup_say(game, POWER_SLOT, game.data_words.home_ports[power]);
    sound_play(game, host, SOUND_OF_THE_TEA_PARTY);
    popm(
        game,
        host,
        controls,
        report,
        TEA_PARTY_TEXT,
        TEA_PARTY_FIGURE,
        fonts,
    );

    let position = field_position::<Nation>(game.current.nation, BOYCOTTED_GOODS_OFFSET);
    let boycotted = boycotted_goods(game) | 1 << goods;
    write_table_i16(&mut game.nations, position, boycotted as i16, ROUTINE);
}
