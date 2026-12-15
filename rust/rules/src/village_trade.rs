//! Trading with a native village: a unit sells it one cargo and buys one back, with a
//! haggle over each.

use crate::arithmetic::{max_int_1030_ead6, max_ptr_1030_f4a6, min_int_1030_eb20, sort_16x16};
use crate::cargo::{get_cargo, get_cargo_amount, stow_cargo, unload_cargo};
use crate::control_chain::Controls;
use crate::diplomacy::get_treaty;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::{popup_say, set_text_arg_l_1030_ec2f};
use crate::music::set_mood;
use crate::nation::{is_played_by_a_person, Nation, GOLD_OFFSET};
use crate::native_trade::indian_supply_and_demand;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1030_ebe7;
use crate::popup_text::PopupFonts;
use crate::random::{rand_range, random_activate};
use crate::record::{field_position, table_i16, write_table_i16, write_table_i32};
use crate::screen_titles::word_of;
use crate::settlement::{Settlement, ANGER_ENTRY_BYTES, ANGER_OFFSET};
use crate::text::{say_number, say_string, space_string, strings, terminated_text, TERMINATOR};
use crate::text_dialogs::{popi, show_plain_dialog_1030_ebb7};
use crate::treasury::check_gold;
use crate::tribe::{piss_factor, pissed};
use crate::tribe_alarm::piss_off;
use crate::unit::HOLD_OFFSET;
use crate::unit_facts::{is_ship, unit_record};
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "tribe_trade";

const TRADE_POPUP_BYTES: u16 = 0x800;
const LINE_BYTES: usize = 0x50;
const PLAIN_DIALOG: i16 = 0;
const GOODS_KINDS: usize = 16;

const FOOD: i16 = 0;
const SILVER: i16 = 7;
const HORSES: i16 = 8;
const RUM: i16 = 9;
const COATS: i16 = 12;
const TRADE_GOODS: i16 = 13;
const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;

/// The units whose index the original mistakes for the goods it means (B4).
const UNIT_TAKEN_FOR_MUSKETS: i16 = MUSKETS;
const UNIT_TAKEN_FOR_HORSES: i16 = HORSES;

/// Tunes for trading, and the two empires' own.
const TRADING_MOOD: i16 = 5;
const FIRST_EMPIRE: i16 = 0;
const FIRST_EMPIRE_MOOD: i16 = 7;
const SECOND_EMPIRE: i16 = 1;
const SECOND_EMPIRE_MOOD: i16 = 6;
const ONE_IN_FOUR: i16 = 3;

/// Where a wagon train keeps whether it has loaded at a trading stop.
const TRADE_LOADED_OFFSET: usize = HOLD_OFFSET + 4;

const NO_GOODS: i8 = -1;
const HAGGLE_REFUSED: i8 = -2;
const NO_GOODS_PICKED: i16 = -1;

const MISC_NOTHING: usize = 32;
const MISC_WAGONS: usize = 41;
const MISC_HOLDS: usize = 42;
const NOTHING_ITEM: i16 = 0x63;
const NOTHING_ANSWERED: i16 = 0;

/// The answers of the trading popups.
const ACCEPTED: i16 = 1;
const HAGGLED: i16 = 2;
const GIVEN: i16 = 3;

/// Tension at which a computer player gives its cargo away.
const TENSION_FOR_A_GIFT: i16 = 50;
/// The treaty bit of a power that has met the tribe.
const MET_THE_TRIBE: i16 = 0x40;
/// A full load, after which a settlement's anger at the power is wiped out.
const FULL_LOAD: i16 = 100;
const PERCENT: i32 = 100;
const ARMING_STEP: i16 = 25;
const ARMING_TWICE: i16 = 50;

/// The most-wanted goods the village will name.
const NAMED_GOODS: i16 = 3;

/// The original's `tribe_trade`: a unit trades with the village and tribe that are current,
/// for `nation`. A negative nation only works out the village's prices and stops. The
/// second argument is never read, as in the original.
#[allow(clippy::too_many_arguments)]
pub fn tribe_trade(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    _settlement: i16,
    nation: i16,
    tribe_nation: i16,
    fonts: PopupFonts,
) {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        TRADE_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let is_human = nation >= 0 && is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    let trade = Trade {
        unit_index,
        nation,
        tribe_nation,
        is_human,
    };
    let mut orders = prepare_village_prices(game, host, trade);
    if nation >= 0 {
        trade_cargo(
            game,
            host,
            controls,
            report,
            &mut popup,
            trade,
            &mut orders,
            fonts,
        );
        let anger = settlement_anger(game, nation);
        set_settlement_anger(game, nation, max_int_1030_ead6(0, anger));
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

/// The unit trading, the power it trades for, the tribe's nation number, and whether a
/// person plays the power.
#[derive(Clone, Copy)]
struct Trade {
    unit_index: i16,
    nation: i16,
    tribe_nation: i16,
    is_human: bool,
}

/// The goods in the order of what the village asks for them, and in the order of what it
/// pays for them, lowest first.
struct GoodsOrders {
    by_asked: [i16; GOODS_KINDS],
    by_paid: [i16; GOODS_KINDS],
}

/// One cargo the unit offers: its slot, goods and amount.
#[derive(Clone, Copy)]
struct Cargo {
    slot: i16,
    goods: i16,
    amount: i16,
}

/// What the unit brings to sell.
enum Offer {
    Nothing,
    Cargo(Cargo),
    Declined,
}

/// How the sale went: whether the trade goes on to buying.
enum Sale {
    GoesOn { can_buy: bool },
    Ended,
}

/// Plays the trading tunes, clears a wagon train's loaded mark and works out the village's
/// prices: it never pays for food, and pays nothing for the three goods it asks most for,
/// the one of them that is food named as coats instead.
fn prepare_village_prices(
    game: &mut Game,
    host: &mut (impl SystemControls + TickClock),
    trade: Trade,
) -> GoodsOrders {
    if trade.is_human && rand_range(&mut game.random, 0, ONE_IN_FOUR) == 0 {
        play_trading_tunes(game);
    }
    let unit = &mut game.units.records[trade.unit_index as usize];
    if !is_ship(unit.kind()) {
        unit.0[TRADE_LOADED_OFFSET] = 0;
    }
    let identity: [i16; GOODS_KINDS] = std::array::from_fn(|goods| goods as i16);
    let mut orders = GoodsOrders {
        by_asked: identity,
        by_paid: identity,
    };
    random_activate(&mut game.random, host);
    indian_supply_and_demand(game);
    let prices = &mut game.village_prices;
    let asked_for_food = prices.asked[FOOD as usize];
    prices.asked[FOOD as usize] = 0;
    if prices.asked[TRADE_GOODS as usize] < asked_for_food {
        prices.paid[FOOD as usize] = 0;
    }
    sort_16x16(GOODS_KINDS as i16, &mut orders.by_asked, &mut prices.asked);
    for place in GOODS_KINDS - NAMED_GOODS as usize..GOODS_KINDS {
        prices.paid[orders.by_asked[place] as usize] = 0;
        if orders.by_asked[place] == FOOD {
            orders.by_asked[place] = COATS;
        }
    }
    orders
}

fn play_trading_tunes(game: &mut Game) {
    set_mood(game, TRADING_MOOD);
    if game.current.tribe_requested == FIRST_EMPIRE {
        set_mood(game, FIRST_EMPIRE_MOOD);
    }
    if game.current.tribe_requested == SECOND_EMPIRE {
        set_mood(game, SECOND_EMPIRE_MOOD);
    }
}

/// Sells the village one cargo and buys one from it.
#[allow(clippy::too_many_arguments)]
fn trade_cargo(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    trade: Trade,
    orders: &mut GoodsOrders,
    fonts: PopupFonts,
) {
    let offer = pick_cargo_to_sell(game, host, controls, report, popup, trade, fonts);
    let tension = pissed(&game.tribes, game.current.tribe_requested, trade.nation);
    let sold_goods = match offer {
        Offer::Declined => return,
        Offer::Nothing => NO_GOODS_PICKED,
        Offer::Cargo(cargo) => {
            let can_buy = match sell(
                game, host, controls, report, trade, orders, cargo, tension, fonts,
            ) {
                Sale::Ended => return,
                Sale::GoesOn { can_buy } => can_buy,
            };
            if !can_buy {
                return;
            }
            cargo.goods
        }
    };
    if !has_room_for_cargo(game, trade.unit_index) {
        return;
    }
    buy(
        game, host, controls, report, trade, orders, sold_goods, fonts,
    );
}

/// The cargo the unit offers: its only one, or with more, the one a person picks or one at
/// random for a computer player. A slot past the unit's cargo offers nothing.
fn pick_cargo_to_sell(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    trade: Trade,
    fonts: PopupFonts,
) -> Offer {
    let unit_index = trade.unit_index;
    let cargo_count = i16::from(unit_record(game, unit_index).cargo_count());
    if cargo_count == 0 {
        return Offer::Nothing;
    }
    let mut slot = 0;
    if cargo_count > 1 {
        if !trade.is_human {
            slot = rand_range(&mut game.random, 0, cargo_count - 1);
        } else {
            let answer = ask_which_cargo(game, host, controls, report, popup, trade, fonts);
            if answer == NOTHING_ANSWERED || answer == NOTHING_ITEM {
                return Offer::Declined;
            }
            slot = answer - 1;
        }
    }
    let goods = get_cargo(&game.units, unit_index, slot);
    if goods < 0 {
        return Offer::Nothing;
    }
    Offer::Cargo(Cargo {
        slot,
        goods,
        amount: get_cargo_amount(&game.units, unit_index, slot),
    })
}

/// Asks a person which cargo to sell, each listed as its amount and goods, numbered from
/// one, and "Nothing". Gives the item picked.
fn ask_which_cargo(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    trade: Trade,
    fonts: PopupFonts,
) -> i16 {
    let unit_index = trade.unit_index;
    show_plain_dialog_1030_ebb7(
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
    let cargo_count = i16::from(unit_record(game, unit_index).cargo_count());
    for slot in 0..cargo_count {
        let goods = get_cargo(&game.units, unit_index, slot);
        let amount = get_cargo_amount(&game.units, unit_index, slot);
        let mut line = [TERMINATOR; LINE_BYTES];
        say_number(&mut line, amount);
        space_string(&mut line);
        say_string(&mut line, &game.text_pool, goods_name(game, goods));
        popup_item(
            host,
            popup,
            &font,
            terminated_text(&line, 0, ROUTINE),
            slot + 1,
        );
    }
    let nothing = strings(&game.text_pool, game.misc_words[MISC_NOTHING]).to_vec();
    popup_item(host, popup, &font, &nothing, NOTHING_ITEM);
    popup_run_thunk_1030_ebe7(game, host, controls, popup, report).wrapping_sub(1)
}

/// Sells the cargo: refused by a person's village for goods it does not take, and
/// otherwise priced and haggled over.
#[allow(clippy::too_many_arguments)]
fn sell(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: Trade,
    orders: &mut GoodsOrders,
    cargo: Cargo,
    tension: i16,
    fonts: PopupFonts,
) -> Sale {
    if trade.is_human && refuses_cargo(game, cargo.goods) {
        name_goods_wanted_instead(game, orders, cargo.goods);
        popi(
            game,
            host,
            controls,
            report,
            b"BADCARGO",
            tribe(game),
            fonts,
        );
        return Sale::Ended;
    }
    if trade.is_human && i16::from(village(game).refused_goods()) == cargo.goods {
        popup_say(game, 0, goods_name(game, cargo.goods));
        popi(
            game,
            host,
            controls,
            report,
            b"BADHAGGLE1",
            tribe(game),
            fonts,
        );
        return Sale::Ended;
    }
    let mut haggle = price_the_cargo(game, cargo, tension);
    let value_word = word_of(&game.data_words.values, haggle.tier, ROUTINE);
    popup_say(game, 0, value_word);
    popup_say(game, 1, goods_name(game, cargo.goods));
    let mut round = 0;
    loop {
        set_text_argument(game, 0, i32::from(haggle.price));
        set_text_argument(game, 1, i32::from(haggle.limit));
        let answer = match trade.is_human {
            true => {
                let message = numbered_message(b"TRADE", round);
                popi(game, host, controls, report, &message, tribe(game), fonts)
            }
            false if tension >= TENSION_FOR_A_GIFT => GIVEN,
            false => ACCEPTED,
        };
        let can_buy = match answer {
            ACCEPTED => {
                take_the_price(game, host, controls, report, trade, cargo, &haggle, fonts);
                true
            }
            HAGGLED => {
                if ask_more(game, cargo, &mut haggle) {
                    round = 1;
                    continue;
                }
                refuse_to_pay_more(game, host, controls, report, trade, cargo, &haggle, fonts);
                false
            }
            GIVEN if round == 0 => {
                give_the_cargo(
                    game,
                    host,
                    controls,
                    report,
                    trade,
                    cargo,
                    &mut haggle,
                    fonts,
                );
                true
            }
            _ => false,
        };
        return Sale::GoesOn { can_buy };
    }
}

/// Whether a person's village will not take the goods: the goods it last bought or sold,
/// or any it pays nothing for.
fn refuses_cargo(game: &Game, goods: i16) -> bool {
    let settlement = village(game);
    i16::from(settlement.sold_goods()) == goods
        || i16::from(settlement.bought_goods()) == goods
        || paid_for(game, goods) == 0
}

/// Names the goods refused, then the three goods the village pays most for apart from
/// those it last bought and sold.
fn name_goods_wanted_instead(game: &mut Game, orders: &mut GoodsOrders, goods: i16) {
    popup_say(game, 0, goods_name(game, goods));
    sort_goods_by_paid(game, orders);
    name_three_goods_paid_most_for(game, orders, 1);
}

fn sort_goods_by_paid(game: &mut Game, orders: &mut GoodsOrders) {
    let settlement = *village(game);
    for goods in [settlement.sold_goods(), settlement.bought_goods()] {
        if goods >= 0 {
            game.village_prices.paid[goods as usize] = 0;
        }
    }
    sort_16x16(
        GOODS_KINDS as i16,
        &mut orders.by_paid,
        &mut game.village_prices.paid,
    );
}

fn name_three_goods_paid_most_for(game: &mut Game, orders: &GoodsOrders, first_slot: i16) {
    for (slot, place) in (first_slot..).zip((GOODS_KINDS - 3..GOODS_KINDS).rev()) {
        popup_say(game, slot, goods_name(game, orders.by_paid[place]));
    }
}

/// Where a haggle over a sale stands: what the village offers, the most it might pay,
/// how far its patience goes, what it knocks off for its tension, and how good it calls
/// the offer.
struct Haggle {
    price: i16,
    limit: i16,
    mood: i16,
    discount: i16,
    tier: i16,
}

/// What the village first offers for the cargo, from what it pays for the goods, a margin
/// that moves with the goods and the difficulty, a random roll and the tribe's tension.
fn price_the_cargo(game: &mut Game, cargo: Cargo, tension: i16) -> Haggle {
    let paid = paid_for(game, cargo.goods);
    let roll = rand_range(&mut game.random, 1, 5);
    let bonus = goods_bonus(game, cargo.goods);
    let mut discount = piss_factor(tension).wrapping_mul(2);
    if cargo.goods == MUSKETS || cargo.goods == HORSES {
        discount = 0;
    }
    if paid >= 20 {
        discount >>= 1;
    }
    let difficulty = i16::from(game.header.difficulty());
    let margin = (4i16)
        .wrapping_sub(difficulty)
        .wrapping_add(bonus)
        .wrapping_add(roll)
        .wrapping_sub(discount)
        .wrapping_mul(2);
    let mut price = max_int_1030_ead6(0, paid.wrapping_mul(margin));
    price = price.wrapping_add(roll.wrapping_mul(5));
    price = share_of(price, cargo.amount);
    price = max_int_1030_ead6(1, price / 2);
    let liking = paid.wrapping_add(4).wrapping_sub(discount);
    let tier = min_int_1030_eb20(liking / 10, 3);
    let mood = (liking >> 2)
        .wrapping_add(rand_range(&mut game.random, 0, 1))
        .wrapping_sub(4);
    let limit = (paid.wrapping_add(1) << 2).wrapping_add(price);
    Haggle {
        price,
        limit,
        mood,
        discount,
        tier,
    }
}

/// How much more the goods are worth to the village: a little more for goods past horses
/// and for tools, less at random for trade goods, and for muskets and horses what the
/// tribe still lacks.
fn goods_bonus(game: &mut Game, goods: i16) -> i16 {
    let tribe_record = game.tribes[game.current.tribe_record];
    let mut bonus: i16 = 6;
    if goods > HORSES {
        bonus += 1;
    }
    if goods == TRADE_GOODS {
        bonus -= rand_range(&mut game.random, 0, 7);
    }
    if goods == MUSKETS {
        bonus = bonus.wrapping_add(12 - i16::from(tribe_record.muskets()));
    }
    if goods == HORSES {
        bonus = bonus.wrapping_add(10 - i16::from(tribe_record.horse_herds()));
    }
    if goods == TOOLS {
        bonus += 1;
    }
    bonus
}

/// Raises the offer after a person asks for more, while the village's patience holds and a
/// roll beats the difficulty. Gives whether it did.
fn ask_more(game: &mut Game, cargo: Cargo, haggle: &mut Haggle) -> bool {
    if haggle.mood <= 0 {
        return false;
    }
    let difficulty = i16::from(game.header.difficulty());
    if rand_range(&mut game.random, 1, haggle.mood.wrapping_mul(8)) <= difficulty {
        return false;
    }
    haggle.mood -= 1;
    let paid = paid_for(game, cargo.goods);
    let lowest = (paid >> 1).wrapping_add(1);
    let highest = paid.wrapping_mul(2).wrapping_add(1);
    let bump = rand_range(&mut game.random, lowest, highest);
    let bump = max_int_1030_ead6(1, bump.wrapping_mul(cargo.amount) / 100);
    haggle.price = haggle.price.wrapping_add(bump);
    if haggle.price >= haggle.limit {
        haggle.limit = haggle.price.wrapping_add(10);
    }
    true
}

/// The village refuses this goods from now on and is angered; a power that has met the
/// tribe is told so.
#[allow(clippy::too_many_arguments)]
fn refuse_to_pay_more(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: Trade,
    cargo: Cargo,
    haggle: &Haggle,
    fonts: PopupFonts,
) {
    village_mut(game).set_refused_goods(cargo.goods as i8);
    let anger = (haggle.discount >> 1).wrapping_add(1);
    piss_off(
        game,
        host,
        controls,
        report,
        tribe(game),
        trade.nation,
        anger,
        fonts,
    );
    if has_met_the_tribe(game, trade) {
        popi(
            game,
            host,
            controls,
            report,
            b"BADHAGGLE0",
            tribe(game),
            fonts,
        );
    }
}

/// The cargo is sold at the price offered: the power is paid, the tribe's stock grows,
/// a pleased village calms down, and muskets and horses arm the tribe.
#[allow(clippy::too_many_arguments)]
fn take_the_price(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: Trade,
    cargo: Cargo,
    haggle: &Haggle,
    fonts: PopupFonts,
) {
    unload_cargo(game, trade.unit_index, cargo.slot);
    add_to_gold(game, trade.nation, i32::from(haggle.price));
    change_tribe_stock(game, cargo.goods, game.found_cargo_amount);
    village_mut(game).set_refused_goods(NO_GOODS);
    if haggle.mood > 0 {
        let calming = 0i16.wrapping_sub(haggle.mood.wrapping_mul(2));
        piss_off(
            game,
            host,
            controls,
            report,
            tribe(game),
            trade.nation,
            calming,
            fonts,
        );
        calm_settlement(game, trade.nation, game.found_cargo_amount);
    }
    note_goods_sold(game, trade.unit_index, cargo.goods);
    let tribe_record = &mut game.tribes[game.current.tribe_record];
    if cargo.goods == MUSKETS {
        let muskets = tribe_record
            .muskets()
            .wrapping_add(arming_steps(cargo.amount));
        tribe_record.set_muskets(muskets);
    }
    if cargo.goods == HORSES {
        tribe_record.set_horses(tribe_record.horses().wrapping_add(cargo.amount >> 2));
        let herds = tribe_record
            .horse_herds()
            .wrapping_add(arming_steps(cargo.amount));
        tribe_record.set_horse_herds(herds);
    }
}

/// One step for 25 of the goods and another for 50.
fn arming_steps(amount: i16) -> i8 {
    i8::from(amount >= ARMING_STEP) + i8::from(amount >= ARMING_TWICE)
}

/// The cargo is given away, which calms the village twice as much as a sale.
#[allow(clippy::too_many_arguments)]
fn give_the_cargo(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: Trade,
    cargo: Cargo,
    haggle: &mut Haggle,
    fonts: PopupFonts,
) {
    unload_cargo(game, trade.unit_index, cargo.slot);
    village_mut(game).set_refused_goods(NO_GOODS);
    note_goods_sold(game, trade.unit_index, cargo.goods);
    if haggle.mood >= 0 {
        haggle.mood = haggle.mood.wrapping_add(1);
        let calming = 0i16.wrapping_sub(haggle.mood.wrapping_mul(4));
        piss_off(
            game,
            host,
            controls,
            report,
            tribe(game),
            trade.nation,
            calming,
            fonts,
        );
        calm_settlement(game, trade.nation, game.found_cargo_amount.wrapping_mul(2));
    }
    let given_amount = game.found_cargo_amount;
    let tribe_record = &mut game.tribes[game.current.tribe_record];
    if cargo.goods == MUSKETS {
        tribe_record.set_muskets(tribe_record.muskets().wrapping_add(1));
    }
    if cargo.goods == HORSES {
        tribe_record.set_horses(tribe_record.horses().wrapping_add(given_amount >> 2));
        tribe_record.set_horse_herds(tribe_record.horse_herds().wrapping_add(1));
    }
}

/// Notes the goods as the last the village bought.
fn note_goods_sold(game: &mut Game, unit_index: i16, goods: i16) {
    // BUG(1995) B4: the unit's index is tested where the goods were meant, so units 15 and
    // 8 clear the mark instead of setting it.
    let sold = match unit_index != UNIT_TAKEN_FOR_MUSKETS && unit_index != UNIT_TAKEN_FOR_HORSES {
        true => goods as i8,
        false => NO_GOODS,
    };
    village_mut(game).set_sold_goods(sold);
}

/// The settlement's anger at the power falls by `calming`, not below nought, and goes
/// entirely for a full load.
fn calm_settlement(game: &mut Game, nation: i16, calming: i16) {
    let anger = settlement_anger(game, nation).wrapping_sub(calming);
    set_settlement_anger(game, nation, max_int_1030_ead6(0, anger));
    if game.found_cargo_amount == FULL_LOAD {
        set_settlement_anger(game, nation, 0);
    }
}

/// Whether the unit has a hold left for what it buys.
fn has_room_for_cargo(game: &Game, unit_index: i16) -> bool {
    let unit = unit_record(game, unit_index);
    let holds = unit_type_byte(&game.unit_types, unit.kind(), HOLDS_OFFSET, ROUTINE);
    i16::from(holds) - i16::from(unit.cargo_count()) >= 1
}

/// Buys one of the goods the village asks most for: the village names what it would like
/// brought, refuses to trade with a person it last refused to haggle with, and has nothing
/// to say to a unit that brought nothing.
#[allow(clippy::too_many_arguments)]
fn buy(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: Trade,
    orders: &mut GoodsOrders,
    sold_goods: i16,
    fonts: PopupFonts,
) {
    sort_goods_by_paid(game, orders);
    let is_among_two_most_paid_for = sold_goods == orders.by_paid[GOODS_KINDS - 1]
        || sold_goods == orders.by_paid[GOODS_KINDS - 2];
    if !is_among_two_most_paid_for {
        name_three_goods_paid_most_for(game, orders, 0);
        if trade.is_human {
            popi(game, host, controls, report, b"BRING", tribe(game), fonts);
        }
    }
    if trade.is_human && village(game).refused_goods() == HAGGLE_REFUSED {
        popi(
            game,
            host,
            controls,
            report,
            b"BADHAGGLE3",
            tribe(game),
            fonts,
        );
        return;
    }
    if sold_goods < 0 {
        if trade.is_human {
            popi(game, host, controls, report, b"DEFICIT", tribe(game), fonts);
        }
        return;
    }
    let places_offered = name_goods_for_sale(game, orders);
    let answer = match trade.is_human {
        true => popi(
            game,
            host,
            controls,
            report,
            b"BUYWHICH",
            tribe(game),
            fonts,
        ),
        false => goods_worth_most_to(game, orders, trade.nation),
    };
    if !(1..=3).contains(&answer) {
        return;
    }
    let place = places_offered[(answer - 1) as usize];
    let goods = orders.by_asked[place];
    haggle_over_purchase(game, host, controls, report, trade, place, goods, fonts);
}

/// Names the three goods the village asks most for that it sells: not muskets, food, tools
/// or trade goods. Gives where each lies in the order of what the village asks.
fn name_goods_for_sale(game: &mut Game, orders: &GoodsOrders) -> [usize; 3] {
    let mut places = [0; 3];
    let mut named_count = 0;
    for place in (0..GOODS_KINDS).rev() {
        if named_count == places.len() {
            break;
        }
        let goods = orders.by_asked[place];
        if [MUSKETS, FOOD, TOOLS, TRADE_GOODS].contains(&goods) {
            continue;
        }
        popup_say(game, named_count as i16, goods_name(game, goods));
        places[named_count] = place;
        named_count += 1;
    }
    places
}

/// The answer a computer player gives: which of the three goods the village asks most for
/// is worth most to its power, counted from one, the first of equals. The goods the
/// village does not sell are weighed too.
fn goods_worth_most_to(game: &Game, orders: &GoodsOrders, nation: i16) -> i16 {
    let values = &game.goods_values[nation as usize];
    let mut answer = 1;
    let mut best = -9999;
    for rank in 0..3 {
        let goods = orders.by_asked[GOODS_KINDS - 1 - rank];
        let value = i16::from(values[goods as usize]);
        if value > best {
            best = value;
            answer = rank as i16 + 1;
        }
    }
    answer
}

/// Prices the goods and lets a person haggle the price down; a computer player takes the
/// first price.
#[allow(clippy::too_many_arguments)]
fn haggle_over_purchase(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: Trade,
    place: usize,
    goods: i16,
    fonts: PopupFonts,
) {
    let is_ship_buying = is_ship(unit_record(game, trade.unit_index).kind());
    if is_ship_buying {
        game.found_cargo_amount >>= 2;
    }
    let mut price = price_asked(game, trade.nation, place, goods);
    popup_say(game, 0, goods_name(game, goods));
    set_text_argument(game, 2, i32::from(game.found_cargo_amount));
    let gold = check_gold(&game.nations, trade.nation);
    set_text_arg_l_1030_ec2f(&mut game.message_arguments, 3, gold);
    let carrier = match is_ship_buying {
        true => game.misc_words[MISC_HOLDS],
        false => game.misc_words[MISC_WAGONS],
    };
    popup_say(game, 1, carrier);
    let mut round = 0;
    loop {
        let limit = *max_ptr_1030_f4a6(&10, &(price >> 1));
        let step = *max_ptr_1030_f4a6(&1, &(price >> 2));
        set_text_argument(game, 0, i32::from(price));
        set_text_argument(game, 1, i32::from(limit));
        let answer = match trade.is_human {
            true => {
                let message = numbered_message(b"BUY", round);
                popi(game, host, controls, report, &message, tribe(game), fonts)
            }
            false => ACCEPTED,
        };
        let is_haggle_going_on = match answer {
            ACCEPTED => {
                pay_for_goods(game, host, controls, report, trade, goods, price, fonts);
                false
            }
            HAGGLED => haggle_down(
                game, host, controls, report, trade, place, &mut price, step, fonts,
            ),
            _ => false,
        };
        if !is_haggle_going_on {
            return;
        }
        round = 1;
    }
}

/// What the village first asks: 200, more for goods past silver from a less advanced
/// tribe, more for goods the power values, more at random, less for what the village has
/// plenty of, more for its tension, scaled to the load, with a random amount more for the
/// difficulty, and never below 50.
fn price_asked(game: &mut Game, nation: i16, place: usize, goods: i16) -> i16 {
    let difficulty = i16::from(game.header.difficulty());
    let tribe_record = game.tribes[game.current.tribe_record];
    let mut price: i16 = 200;
    if goods >= HORSES {
        let level = i16::from(tribe_record.level());
        price = price.wrapping_add((4i16).wrapping_sub(level).wrapping_mul(50));
    }
    if goods >= SILVER {
        let value = i16::from(game.goods_values[nation as usize][goods as usize]);
        price = price.wrapping_add(value.wrapping_mul(difficulty * 2 + 15));
    }
    price = price.wrapping_add(rand_range(&mut game.random, 0, price));
    price = price.wrapping_sub(game.village_prices.asked[place].wrapping_mul(4));
    let tension = pissed(&game.tribes, game.current.tribe_requested, nation);
    price = price.wrapping_add(tension.wrapping_mul(4));
    price = share_of(price, game.found_cargo_amount);
    let roll = rand_range(&mut game.random, 0, 2);
    price = price.wrapping_add(difficulty.wrapping_add(roll).wrapping_mul(10));
    max_int_1030_ead6(50, price)
}

/// The power pays for the goods if it has the gold, and the village calms a little;
/// without the gold the village is annoyed.
#[allow(clippy::too_many_arguments)]
fn pay_for_goods(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: Trade,
    goods: i16,
    price: i16,
    fonts: PopupFonts,
) {
    let gold = check_gold(&game.nations, trade.nation);
    if i32::from(price) > gold {
        set_text_argument(game, 0, gold);
        if trade.is_human {
            popi(
                game,
                host,
                controls,
                report,
                b"NOTENOUGH",
                tribe(game),
                fonts,
            );
        }
        piss_off(
            game,
            host,
            controls,
            report,
            tribe(game),
            trade.nation,
            1,
            fonts,
        );
        return;
    }
    add_to_gold(game, trade.nation, -i32::from(price));
    let bought = match goods {
        RUM => NO_GOODS,
        _ => goods as i8,
    };
    village_mut(game).set_bought_goods(bought);
    let amount = game.found_cargo_amount;
    change_tribe_stock(game, goods, 0i16.wrapping_sub(amount));
    stow_cargo(game, trade.unit_index, goods, amount);
    let calming = rand_range(&mut game.random, 0, price / 25 + 1);
    piss_off(
        game,
        host,
        controls,
        report,
        tribe(game),
        trade.nation,
        -calming,
        fonts,
    );
}

/// Knocks a step off the price when it is above 10 and a roll beats the difficulty, which
/// may annoy the village; otherwise the village is angered and, with a power that has met
/// the tribe, refuses to haggle from now on. Gives whether the haggle goes on.
#[allow(clippy::too_many_arguments)]
fn haggle_down(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: Trade,
    place: usize,
    price: &mut i16,
    step: i16,
    fonts: PopupFonts,
) -> bool {
    let difficulty = i16::from(game.header.difficulty());
    let patience = game.village_prices.asked[place] / 25 + 8;
    let roll = rand_range(&mut game.random, 0, patience);
    if *price > 10 && difficulty + 1 < roll {
        *price = max_int_1030_ead6(10, price.wrapping_sub(step));
        if rand_range(&mut game.random, 1, 8 - difficulty) == 1 {
            piss_off(
                game,
                host,
                controls,
                report,
                tribe(game),
                trade.nation,
                1,
                fonts,
            );
        }
        return has_met_the_tribe(game, trade);
    }
    piss_off(
        game,
        host,
        controls,
        report,
        tribe(game),
        trade.nation,
        2,
        fonts,
    );
    if has_met_the_tribe(game, trade) {
        village_mut(game).set_refused_goods(HAGGLE_REFUSED);
        popi(
            game,
            host,
            controls,
            report,
            b"BADHAGGLE2",
            tribe(game),
            fonts,
        );
    }
    false
}

fn has_met_the_tribe(game: &Game, trade: Trade) -> bool {
    get_treaty(
        &game.nations,
        &game.tribes,
        trade.nation,
        trade.tribe_nation,
    ) & MET_THE_TRIBE
        != 0
}

/// A message's name with the round of the haggle, 0 or 1, after it.
fn numbered_message(name: &[u8], round: u8) -> Vec<u8> {
    let mut message = name.to_vec();
    message.push(b'0' + round);
    message
}

/// The share of a price a load of `amount` is worth, in hundredths, kept in 16 bits.
fn share_of(price: i16, amount: i16) -> i16 {
    (i32::from(price) * i32::from(amount) / PERCENT) as i16
}

fn set_text_argument(game: &mut Game, index: usize, number: i32) {
    game.message_arguments.numbers[index] = number;
}

fn add_to_gold(game: &mut Game, nation: i16, amount: i32) {
    let gold = check_gold(&game.nations, nation).wrapping_add(amount);
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    write_table_i32(&mut game.nations, position, gold, ROUTINE);
}

fn change_tribe_stock(game: &mut Game, goods: i16, change: i16) {
    let tribe_record = &mut game.tribes[game.current.tribe_record];
    let drift = tribe_record
        .goods_drift(goods as usize)
        .wrapping_add(change);
    tribe_record.set_goods_drift(goods as usize, drift);
}

fn settlement_anger_position(game: &Game, nation: i16) -> i32 {
    let settlement = game.current.settlement_record as i16;
    field_position::<Settlement>(settlement, ANGER_OFFSET) + i32::from(nation) * ANGER_ENTRY_BYTES
}

fn settlement_anger(game: &Game, nation: i16) -> i16 {
    let position = settlement_anger_position(game, nation);
    table_i16(&game.settlements, position, ROUTINE)
}

fn set_settlement_anger(game: &mut Game, nation: i16, anger: i16) {
    let position = settlement_anger_position(game, nation);
    write_table_i16(&mut game.settlements, position, anger, ROUTINE);
}

fn paid_for(game: &Game, goods: i16) -> i16 {
    game.village_prices.paid[goods as usize]
}

fn goods_name(game: &Game, goods: i16) -> i16 {
    word_of(&game.goods_name_words, goods, ROUTINE)
}

fn tribe(game: &Game) -> i16 {
    game.current.tribe_requested
}

fn village(game: &Game) -> &Settlement {
    &game.settlements[game.current.settlement_record]
}

fn village_mut(game: &mut Game) -> &mut Settlement {
    &mut game.settlements[game.current.settlement_record]
}
