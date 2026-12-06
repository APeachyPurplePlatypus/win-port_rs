//! What the current European power's home market pays for goods and what it charges.

use crate::game::Game;
use crate::goods::{Goods, SPREAD_OFFSET};
use crate::nation::{Nation, PRICES_OFFSET};
use crate::record::{field_position, table_byte};

const LOWEST_PRICE: i16 = 0;
/// The market pays this much less than its price byte for goods sold to it.
const BID_DISCOUNT: i16 = 1;

/// The original's `europe_bid_price`: what the current European power's market pays for a
/// kind of goods, never below nothing. The goods number is not checked: one past the goods
/// reads another byte of the nation table as a price.
pub fn europe_bid_price(game: &Game, goods: i16) -> i16 {
    let bid = market_price(game, goods, "europe_bid_price") - BID_DISCOUNT;
    bid.max(LOWEST_PRICE)
}

/// The original's `europe_ask_price`: what the current European power's market charges for a
/// kind of goods, never below nothing. The goods number is not checked.
pub fn europe_ask_price(game: &Game, goods: i16) -> i16 {
    const READER: &str = "europe_ask_price";
    let spread_position = field_position::<Goods>(goods, SPREAD_OFFSET);
    let spread = table_byte(&game.goods, spread_position, READER) as i8;
    let ask = i16::from(spread) + market_price(game, goods, READER);
    ask.max(LOWEST_PRICE)
}

fn market_price(game: &Game, goods: i16, reader: &str) -> i16 {
    let first_price = field_position::<Nation>(game.current.nation, PRICES_OFFSET);
    let price_position = first_price + i32::from(goods);
    i16::from(table_byte(&game.nations, price_position, reader) as i8)
}
