//! What buying and selling goods in Europe does to every power's market and to the trading
//! power's own records of its trade.

use crate::arithmetic::{min_int_1048_db44, shift_left_in_sixteen_bits};
use crate::cargo::{stow_cargo, unload_cargo};
use crate::game::Game;
use crate::market::{
    cargo_diff_adjust, europe_ask_price, europe_bid_price, GoodsTrade, PRICE_EFFECT_SHIFT_OFFSET,
};
use crate::nation::{
    Nation, EUROPEAN_NATION_COUNT, PRICE_PRESSURE_OFFSET, SOLD_AMOUNT_OFFSET, TAX_OFFSET,
    TRADE_AMOUNT_OFFSET, TRADE_GOLD_OFFSET,
};
use crate::record::{
    field_position, table_byte, table_i16, table_i32, write_table_i16, write_table_i32,
};
use crate::treasury::subtract_gold;

const NETHERLANDS: i16 = 3;
const PRESSURE_ENTRY_BYTES: i32 = 2;
const TOTAL_ENTRY_BYTES: i32 = 4;
const WHOLE_PERCENT: i32 = 100;

/// The original's `traffic_to_europe`: records that the current European power sold an
/// amount of goods in Europe. Every power's market feels the sale, the Netherlands' by two
/// thirds as much; the seller's totals for the goods rise by the amount and by the proceeds
/// after tax.
pub fn traffic_to_europe(game: &mut Game, goods: i16, amount: i16) {
    const ROUTINE: &str = "traffic_to_europe";

    let price_effect = price_effect_of_trading(game, goods, amount, ROUTINE);
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        let effect_on_nation = if nation == NETHERLANDS {
            price_effect.wrapping_mul(2) / 3
        } else {
            price_effect
        };
        add_to_price_pressure(game, nation, goods, effect_on_nation, ROUTINE);
    }
    add_to_traded_amounts(game, goods, i32::from(amount), ROUTINE);

    let gross = europe_bid_price(game, goods).wrapping_mul(amount);
    let tax_position = field_position::<Nation>(game.current.nation, TAX_OFFSET);
    let tax_percent = table_byte(&game.nations, tax_position, ROUTINE) as i8;
    let kept_percent = WHOLE_PERCENT - i32::from(tax_percent);
    let net = i32::from(gross).wrapping_mul(kept_percent) / WHOLE_PERCENT;
    add_to_current_nation_total(game, TRADE_GOLD_OFFSET, goods, net, ROUTINE);
}

/// The original's `traffic_from_europe`: records that the current European power bought an
/// amount of goods in Europe. Every power's market feels the purchase alike; the buyer's
/// totals for the goods fall by the amount and by what Europe asked for it.
pub fn traffic_from_europe(game: &mut Game, goods: i16, amount: i16) {
    const ROUTINE: &str = "traffic_from_europe";

    let price_effect = price_effect_of_trading(game, goods, amount, ROUTINE);
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        add_to_price_pressure(game, nation, goods, price_effect.wrapping_neg(), ROUTINE);
    }
    add_to_traded_amounts(game, goods, i32::from(amount).wrapping_neg(), ROUTINE);

    let cost = amount.wrapping_mul(europe_ask_price(game, goods));
    let lost_gold = i32::from(cost).wrapping_neg();
    add_to_current_nation_total(game, TRADE_GOLD_OFFSET, goods, lost_gold, ROUTINE);
}

/// How hard trading an amount of the goods pushes on prices: the adjustment for the level
/// of difficulty, and the amount scaled as the game's files say for that kind of goods.
fn price_effect_of_trading(game: &Game, goods: i16, amount: i16, routine: &str) -> i16 {
    let shift_position = field_position::<GoodsTrade>(goods, PRICE_EFFECT_SHIFT_OFFSET);
    let shift = table_byte(&game.goods_trade, shift_position, routine);
    let scaled_amount = shift_left_in_sixteen_bits(amount as u16, i16::from(shift)) as i16;
    cargo_diff_adjust(game, amount).wrapping_add(scaled_amount)
}

fn add_to_price_pressure(game: &mut Game, nation: i16, goods: i16, change: i16, routine: &str) {
    let position = field_position::<Nation>(nation, PRICE_PRESSURE_OFFSET)
        + i32::from(goods) * PRESSURE_ENTRY_BYTES;
    let pressure = table_i16(&game.nations, position, routine);
    write_table_i16(
        &mut game.nations,
        position,
        pressure.wrapping_add(change),
        routine,
    );
}

fn add_to_traded_amounts(game: &mut Game, goods: i16, change: i32, routine: &str) {
    add_to_current_nation_total(game, TRADE_AMOUNT_OFFSET, goods, change, routine);
    add_to_current_nation_total(game, SOLD_AMOUNT_OFFSET, goods, change, routine);
}

fn add_to_current_nation_total(
    game: &mut Game,
    totals_offset: usize,
    goods: i16,
    change: i32,
    routine: &str,
) {
    let position = field_position::<Nation>(game.current.nation, totals_offset)
        + i32::from(goods) * TOTAL_ENTRY_BYTES;
    let total = table_i32(&game.nations, position, routine);
    write_table_i32(
        &mut game.nations,
        position,
        total.wrapping_add(change),
        routine,
    );
}

const MOST_BOUGHT_AT_ONCE: i16 = 100;

/// The original's `cargo_from_europe`: the current European power buys goods in Europe, a
/// hundred at most, and a unit takes them aboard. The power pays whether or not the unit
/// has room. Returns what was paid.
pub fn cargo_from_europe(game: &mut Game, unit_index: i16, goods: i16, wanted_amount: i16) -> i16 {
    let amount = min_int_1048_db44(wanted_amount, MOST_BOUGHT_AT_ONCE);
    let cost = amount.wrapping_mul(europe_ask_price(game, goods));
    subtract_gold(&mut game.nations, game.current.nation, i32::from(cost));
    traffic_from_europe(game, goods, amount);
    stow_cargo(game, unit_index, goods, amount);
    cost
}

/// The original's `purchase_available`: whether a kind of unit can be bought in Europe.
/// Every kind can.
pub fn purchase_available(_kind: i16) -> bool {
    true
}

/// The original's `cargo_to_europe`: the current European power sells what one of a unit's
/// cargo slots holds in Europe, no more than `most_sold`; the rest is loaded back aboard.
/// Returns the price fetched, or `None` for an unused slot.
///
/// For an unused slot the original returns a value it never set: `None` here.
pub fn cargo_to_europe(game: &mut Game, unit_index: i16, slot: i16, most_sold: i16) -> Option<i16> {
    let goods = unload_cargo(game, unit_index, slot);
    if goods < 0 {
        return None;
    }
    let amount_unloaded = game.found_cargo_amount;
    if amount_unloaded > most_sold {
        stow_cargo(
            game,
            unit_index,
            goods,
            amount_unloaded.wrapping_sub(most_sold),
        );
        game.found_cargo_amount = most_sold;
    }
    let price = europe_bid_price(game, goods).wrapping_mul(game.found_cargo_amount);
    traffic_to_europe(game, goods, game.found_cargo_amount);
    Some(price)
}
