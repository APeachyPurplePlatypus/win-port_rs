//! A person's unit trading its cargo at another power's colony.

use crate::arithmetic::{max_int_1020_a887, min_int_1020_a8ad};
use crate::cargo::{get_cargo, get_cargo_amount, set_cargo, set_cargo_amount, unload_cargo};
use crate::cargo_dumping::cargo_line;
use crate::colony::STOCK_OFFSET;
use crate::control_chain::Controls;
use crate::diplomacy::get_treaty;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::{popup_say, set_text_arg_i_1020_a926};
use crate::nation::{
    has_father, is_played_by_a_person, Nation, EUROPEAN_NATION_COUNT, GOLD_OFFSET, TAX_OFFSET,
};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1020_a903;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_i32, write_table_i32};
use crate::text::{strings, terminated_text};
use crate::text_dialogs::{
    show_plain_dialog_1020_a8d3, show_text_dialog_1020_aa02, text_dialog_sel_b0,
};
use crate::text_reader::great;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "foreign_cargo";
const TRADE_POPUP_BYTES: u16 = 0x800;
const PLAIN_DIALOG: i16 = 0;
const MISC_NOTHING: usize = 32;
/// The item that trades nothing. Every other item's id is its cargo slot.
const NOTHING_ITEM: i16 = 0x63;
/// The popup answers with the id of the item picked and one more.
const ANSWER_ABOVE_ID: i16 = 1;
/// What the routine gives, whatever happened.
const TRADE_HANDLED: i16 = 1;

/// A treaty's bit for powers at peace, who may trade.
const AT_PEACE: i16 = 0x40;
/// A treaty's bit that halves the price before independence.
const PRICE_HALVED: i16 = 2;
const JAN_DE_WITT: i16 = 4;
const LEADER_TEXTS: &[u8] = b"LEADER2";
const LEADER_SLOT: i16 = 0;

const GOODS_COUNT: i16 = 16;
const FOOD: i16 = 0;
const LUMBER: i16 = 5;
const HORSES: i16 = 8;
const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;
const BYTES_OF_A_STOCK_ENTRY: usize = 2;

const PERCENT: i16 = 100;
const LEAST_RANDOM_CUT: i16 = 10;
const RANDOM_CUT_PER_LEVEL: i16 = 12;
const FIXED_CUT_ABOVE_LEVEL: i16 = 5;
const LEAST_PRICE: i16 = 1;
const MOST_GOODS_OFFERED: i16 = 100;
/// After independence, arms bought from a colony bring at least this many of its goods.
const LEAST_OFFERED_FOR_ARMS: i16 = 50;
const NO_OFFER: i16 = -1;

const SWAP_ANSWER: i16 = 1;
const LAST_DEALING_ANSWER: i16 = 2;

const THE_OFFERED_GOODS: i16 = 0;
const THE_HELD_GOODS: i16 = 1;
const THE_PRICE: i16 = 2;

/// The original's `foreign_cargo`: offers a person's unit a trade for the goods in one of
/// its holds at the current colony, another power's: its goods for the colony's, or for
/// gold. Powers at war, or a power without Jan de Witt, do not trade. Gives 1.
pub fn foreign_cargo(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    fonts: PopupFonts,
) -> i16 {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        TRADE_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    trade(game, host, controls, &mut popup, report, unit, fonts);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    TRADE_HANDLED
}

/// The two sides of a trade.
struct Traders {
    unit: i16,
    nation: i16,
    owner: i16,
}

fn trade(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
    unit: i16,
    fonts: PopupFonts,
) {
    let traders = Traders {
        unit,
        nation: i16::from(game.units.records[unit as usize].owner_nation()),
        owner: i16::from(game.colonies[game.current.colony_record].nation()),
    };
    if !is_played_by_a_person(&game.nation_texts, traders.nation, ROUTINE) {
        return;
    }
    if !may_trade(game, host, controls, report, &traders, fonts) {
        return;
    }
    let Some(slot) = slot_to_trade(game, host, controls, popup, report, unit, fonts) else {
        return;
    };
    offer_a_deal(game, host, controls, report, &traders, slot, fonts);
}

/// Whether the powers trade at all, telling the person why not: they are at war, the
/// trader's power lacks Jan de Witt, or the unit carries nothing.
fn may_trade(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    traders: &Traders,
    fonts: PopupFonts,
) -> bool {
    let treaty = get_treaty(&game.nations, &game.tribes, traders.nation, traders.owner);
    if treaty & AT_PEACE == 0 {
        show_text_dialog_1020_aa02(game, host, controls, report, b"TRADEATWAR", fonts);
        return false;
    }
    if !has_father(&game.nations, traders.nation, JAN_DE_WITT) {
        great(
            &mut game.text_reader,
            &mut game.message_arguments,
            host,
            LEADER_SLOT,
            LEADER_TEXTS,
            traders.owner,
        );
        let name = b"TRADEMERCANTILISM";
        text_dialog_sel_b0(game, host, controls, report, name, traders.owner, fonts);
        return false;
    }
    if game.units.records[traders.unit as usize].cargo_count() == 0 {
        let name = b"TRADENOCARGO";
        text_dialog_sel_b0(game, host, controls, report, name, traders.owner, fonts);
        return false;
    }
    true
}

/// The cargo slot to trade: the only one, or the one the person picks, if any.
fn slot_to_trade(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
    unit: i16,
    fonts: PopupFonts,
) -> Option<i16> {
    let slot_count = i16::from(game.units.records[unit as usize].cargo_count());
    if slot_count <= 1 {
        return Some(0);
    }
    show_plain_dialog_1020_a8d3(
        game,
        host,
        controls,
        report,
        popup,
        b"TRADEWHICH",
        PLAIN_DIALOG,
        fonts,
    );
    let font = popup.font;
    for slot in 0..slot_count {
        let line = cargo_line(game, unit, slot);
        popup_item(host, popup, &font, terminated_text(&line, 0, ROUTINE), slot);
    }
    let nothing = strings(&game.text_pool, game.misc_words[MISC_NOTHING]);
    popup_item(host, popup, &font, nothing, NOTHING_ITEM);
    let choice = popup_run_thunk_1020_a903(game, host, controls, popup, report)
        .wrapping_sub(ANSWER_ABOVE_ID);
    (choice >= 0 && choice != NOTHING_ITEM).then_some(choice)
}

/// What the colony offers for a hold: the goods it would give and how many, and what they
/// are worth.
struct Offer {
    goods: i16,
    amount: i16,
    worth: i16,
}

fn offer_a_deal(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    traders: &Traders,
    slot: i16,
    fonts: PopupFonts,
) {
    let held_goods = get_cargo(&game.units, traders.unit, slot);
    let held_amount = get_cargo_amount(&game.units, traders.unit, slot);
    let worth = goods_worth(game, traders.owner, held_goods).wrapping_mul(held_amount);
    let price = price_offered(game, traders, worth);
    let Some(offer) = best_offer(game, traders.owner, held_goods, worth) else {
        let held_name = goods_name(game, held_goods);
        popup_say(game, THE_OFFERED_GOODS, held_name);
        set_text_arg_i_1020_a926(&mut game.message_arguments, THE_OFFERED_GOODS, held_amount);
        let name = b"TRADENOWANT";
        text_dialog_sel_b0(game, host, controls, report, name, traders.owner, fonts);
        return;
    };
    let held_name = goods_name(game, held_goods);
    popup_say(game, THE_HELD_GOODS, held_name);
    set_text_arg_i_1020_a926(&mut game.message_arguments, THE_HELD_GOODS, held_amount);
    let offered_name = goods_name(game, offer.goods);
    popup_say(game, THE_OFFERED_GOODS, offered_name);
    let arguments = &mut game.message_arguments;
    set_text_arg_i_1020_a926(arguments, THE_OFFERED_GOODS, offer.amount);
    set_text_arg_i_1020_a926(arguments, THE_PRICE, price);
    let name = b"TRADEWITH";
    let choice = text_dialog_sel_b0(game, host, controls, report, name, traders.owner, fonts);
    if choice > LAST_DEALING_ANSWER {
        return;
    }
    if choice == SWAP_ANSWER {
        set_cargo(&mut game.units, traders.unit, slot, offer.goods);
        set_cargo_amount(&mut game.units, traders.unit, slot, offer.amount);
    } else {
        unload_cargo(game, traders.unit, slot);
        add_to_gold(game, traders.nation, price);
    }
    let stock = colony_stock(game, held_goods).wrapping_add(held_amount);
    set_colony_stock(game, held_goods, stock);
}

/// The gold offered for goods worth `worth` to the colony's power: less that power's tax,
/// halved by a treaty before independence, and cut by a random part, or a fixed one when
/// trading with the intervening power after independence; never below one.
fn price_offered(game: &mut Game, traders: &Traders, worth: i16) -> i16 {
    let is_independent = game.header.is_independence_declared();
    let tax = i16::from(nation_byte(game, traders.owner, TAX_OFFSET) as i8);
    // BUG(1995) B112: the tax and the cut are worked out in 16 bits and wrap.
    let mut price = worth.wrapping_sub(tax.wrapping_mul(worth) / PERCENT);
    let treaty = get_treaty(&game.nations, &game.tribes, traders.nation, traders.owner);
    if !is_independent && treaty & PRICE_HALVED != 0 {
        price >>= 1;
    }
    let level = i16::from(game.header.difficulty());
    let cut = if !is_independent || game.header.intervention_nation() != traders.owner {
        let most_cut = level
            .wrapping_mul(RANDOM_CUT_PER_LEVEL)
            .wrapping_add(RANDOM_CUT_PER_LEVEL);
        rand_range(&mut game.random, LEAST_RANDOM_CUT, most_cut)
    } else {
        level.wrapping_add(FIXED_CUT_ABOVE_LEVEL)
    };
    price = price.wrapping_sub(cut.wrapping_mul(price) / PERCENT);
    max_int_1020_a887(LEAST_PRICE, price)
}

/// The colony's dearest offer of its other goods for a hold worth `worth`, if it has any it
/// will part with. Before independence it keeps its food, lumber, tools and muskets; after
/// it, arms bring a fixed amount from the intervening power and a least amount from any
/// other, whatever the colony holds.
fn best_offer(game: &Game, owner: i16, held_goods: i16, worth: i16) -> Option<Offer> {
    let is_independent = game.header.is_independence_declared();
    let is_selling_arms = held_goods == MUSKETS || held_goods == HORSES;
    let mut best = Offer {
        goods: NO_OFFER,
        amount: 0,
        worth: NO_OFFER,
    };
    for goods in 0..GOODS_COUNT {
        let is_kept = matches!(goods, MUSKETS | TOOLS | FOOD | LUMBER);
        if (!is_independent && is_kept) || goods == held_goods {
            continue;
        }
        let mut amount = min_int_1020_a8ad(MOST_GOODS_OFFERED, colony_stock(game, goods));
        if is_independent && is_selling_arms {
            amount = if game.header.intervention_nation() == owner {
                MOST_GOODS_OFFERED
            } else {
                max_int_1020_a887(amount, LEAST_OFFERED_FOR_ARMS)
            };
        }
        let each_worth = goods_worth(game, owner, goods);
        let mut offer_worth = each_worth.wrapping_mul(amount);
        while offer_worth > worth {
            assert!(
                each_worth != 0,
                "{ROUTINE} cuts an offer of goods {goods} worth nothing below a hold worth {worth}, \
                 which never ends"
            );
            amount = amount.wrapping_sub(1);
            offer_worth = offer_worth.wrapping_sub(each_worth);
        }
        if amount <= 0 {
            continue;
        }
        if offer_worth > best.worth {
            best = Offer {
                goods,
                amount,
                worth: offer_worth,
            };
        }
    }
    (best.worth >= 0).then_some(best)
}

fn goods_worth(game: &Game, owner: i16, goods: i16) -> i16 {
    let worths = usize::try_from(owner)
        .ok()
        .and_then(|owner| game.goods_values.get(owner))
        .unwrap_or_else(|| {
            panic!("{ROUTINE} reads the goods values of nation {owner}, past the European ones")
        });
    i16::from(worths[goods_index(goods)])
}

fn goods_name(game: &Game, goods: i16) -> i16 {
    game.goods_name_words[goods_index(goods)]
}

fn goods_index(goods: i16) -> usize {
    usize::try_from(goods)
        .ok()
        .filter(|goods| *goods < GOODS_COUNT as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads goods {goods}, outside the sixteen"))
}

fn colony_stock(game: &Game, goods: i16) -> i16 {
    let at = stock_position(goods);
    let record = &game.colonies[game.current.colony_record].0;
    i16::from_le_bytes([record[at], record[at + 1]])
}

fn set_colony_stock(game: &mut Game, goods: i16, stock: i16) {
    let at = stock_position(goods);
    let record = &mut game.colonies[game.current.colony_record].0;
    record[at..at + BYTES_OF_A_STOCK_ENTRY].copy_from_slice(&stock.to_le_bytes());
}

fn stock_position(goods: i16) -> usize {
    STOCK_OFFSET + goods_index(goods) * BYTES_OF_A_STOCK_ENTRY
}

fn nation_byte(game: &Game, nation: i16, offset: usize) -> u8 {
    usize::try_from(nation)
        .ok()
        .filter(|nation| *nation < usize::from(EUROPEAN_NATION_COUNT))
        .map(|nation| game.nations[nation].0[offset])
        .unwrap_or_else(|| panic!("{ROUTINE} reads nation {nation}, past the European powers"))
}

/// Adds the price to the power's gold as the original does, with no limit.
fn add_to_gold(game: &mut Game, nation: i16, price: i16) {
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    let gold = table_i32(&game.nations, position, ROUTINE).wrapping_add(i32::from(price));
    write_table_i32(&mut game.nations, position, gold, ROUTINE);
}
