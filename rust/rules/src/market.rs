//! What Europe's market pays for goods and what it asks for them.

use crate::arithmetic::max_int_1048_dd61;
use crate::game::Game;
use crate::nation::{Nation, PRICES_OFFSET};
use crate::record::{field_position, table_byte, Record};

pub const GOODS_TRADE_RECORD_BYTES: usize = 10;
pub const GOODS_KIND_COUNT: usize = 16;

/// A signed byte: how much more Europe asks for the goods than their price.
const SPREAD_OFFSET: usize = 4;

/// The numbers the game's files give for trading one kind of goods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoodsTrade(pub [u8; GOODS_TRADE_RECORD_BYTES]);

impl Record for GoodsTrade {
    const BYTE_COUNT: usize = GOODS_TRADE_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl GoodsTrade {
    pub const BLANK: GoodsTrade = GoodsTrade([0; GOODS_TRADE_RECORD_BYTES]);
}

pub type GoodsTradeTable = [GoodsTrade; GOODS_KIND_COUNT];

const LOWEST_PRICE: i16 = 0;
const BID_BELOW_PRICE: i16 = 1;

/// The original's `europe_bid_price`: what Europe pays the current European power for one
/// unit of the goods: one below their price, and never less than nothing.
pub fn europe_bid_price(game: &Game, goods: i16) -> i16 {
    let price = price_for_current_nation(game, goods, "europe_bid_price");
    max_int_1048_dd61(LOWEST_PRICE, price - BID_BELOW_PRICE)
}

/// The original's `europe_ask_price`: what Europe asks of the current European power for one
/// unit of the goods: their price and the spread for that kind, and never less than nothing.
pub fn europe_ask_price(game: &Game, goods: i16) -> i16 {
    const ROUTINE: &str = "europe_ask_price";

    let price = price_for_current_nation(game, goods, ROUTINE);
    let spread_position = field_position::<GoodsTrade>(goods, SPREAD_OFFSET);
    let spread = table_byte(&game.goods_trade, spread_position, ROUTINE) as i8;
    max_int_1048_dd61(LOWEST_PRICE, i16::from(spread) + price)
}

/// The price byte the current European power keeps for the goods. The goods number is not
/// checked: one past the kinds of goods reads whatever follows the prices in the nation table.
fn price_for_current_nation(game: &Game, goods: i16, routine: &str) -> i16 {
    let first_price = field_position::<Nation>(game.current.nation, PRICES_OFFSET);
    let price = table_byte(&game.nations, first_price + i32::from(goods), routine) as i8;
    i16::from(price)
}
