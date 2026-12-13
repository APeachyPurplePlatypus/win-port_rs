//! What Europe's market pays for goods and what it asks for them.

use crate::arithmetic::max_int_1048_dd61;
use crate::game::Game;
use crate::nation::{is_played_by_a_person, Nation, PRICES_OFFSET};
use crate::record::{field_position, table_byte, table_byte_mut, Record};

pub const GOODS_TRADE_RECORD_BYTES: usize = 10;
pub const GOODS_KIND_COUNT: usize = 16;

/// Signed bytes: the lowest and the highest of the goods' prices at the start of the game.
pub const STARTING_PRICE_LOW_OFFSET: usize = 0;
pub const STARTING_PRICE_HIGH_OFFSET: usize = 1;
/// Signed bytes: the least and the most the goods' price may be.
pub const LEAST_PRICE_OFFSET: usize = 2;
pub const MOST_PRICE_OFFSET: usize = 3;
/// A signed byte: how much more Europe asks for the goods than their price.
const SPREAD_OFFSET: usize = 4;
/// Signed bytes: the hundreds of pressure that raise the price by one, and that lower it.
pub const RISE_OFFSET: usize = 5;
pub const FALL_OFFSET: usize = 6;
/// A signed byte: the pressure the goods' price gains every turn.
pub const DRIFT_OFFSET: usize = 7;
/// The nine bytes the game's files give, in the order the files list them: the starting
/// prices, the least and the most price, the spread, the rise and the fall, the drift and
/// the shift.
pub const LOADED_TRADE_OFFSETS: std::ops::Range<usize> = 0..9;
/// An unsigned byte: how many times an amount traded is doubled for its effect on prices.
pub const PRICE_EFFECT_SHIFT_OFFSET: usize = 8;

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

const DIFFICULTY_WITH_NO_ADJUSTMENT: i16 = 2;
/// The adjustment is a number of sixteen-hundredths of the amount for each level.
const SIXTEENTHS_SHIFT: u32 = 4;
const PERCENT_SCALE: i16 = 100;

/// The original's `cargo_diff_adjust`: how much the level of difficulty adds to the effect an
/// amount of goods traded in Europe has on prices. For the current nation, when a person
/// plays it, that is 16% of the amount for each level above the middle one and as much less
/// for each level below; for any other nation it is that of the easiest level.
///
/// The product is kept in 16 bits before it is divided.
pub fn cargo_diff_adjust(game: &Game, amount: i16) -> i16 {
    let is_players_nation =
        is_played_by_a_person(&game.nation_texts, game.current.nation, "cargo_diff_adjust");
    let difficulty = if is_players_nation {
        i16::from(game.header.difficulty())
    } else {
        0
    };
    let sixteenths = (difficulty - DIFFICULTY_WITH_NO_ADJUSTMENT) << SIXTEENTHS_SHIFT;
    sixteenths.wrapping_mul(amount) / PERCENT_SCALE
}

fn set_price_for_current_nation(game: &mut Game, goods: i16, price: i16, routine: &str) {
    let first_price = field_position::<Nation>(game.current.nation, PRICES_OFFSET);
    let position = first_price + i32::from(goods);
    *table_byte_mut(&mut game.nations, position, routine) = price as u8;
}

/// The original's `market_price_fall`: lowers the price the current European power gets
/// for the goods by one, never below nothing.
pub fn market_price_fall(game: &mut Game, goods: i16) {
    const ROUTINE: &str = "market_price_fall";

    let price = price_for_current_nation(game, goods, ROUTINE);
    let lowered_price = max_int_1048_dd61(LOWEST_PRICE, price.wrapping_sub(1));
    set_price_for_current_nation(game, goods, lowered_price, ROUTINE);
}

/// The original's `market_price_rise`: raises the price the current European power gets
/// for the goods by one. The price is a signed byte and nothing stops it at the top.
pub fn market_price_rise(game: &mut Game, goods: i16) {
    const ROUTINE: &str = "market_price_rise";

    let price = price_for_current_nation(game, goods, ROUTINE);
    set_price_for_current_nation(game, goods, price.wrapping_add(1), ROUTINE);
}
