//! The goods table: how the price of each kind of goods behaves in a European market.
//!
//! The game fills the table from its own files when it starts, so it holds no values here.

use crate::record::Record;

pub const GOODS_RECORD_BYTES: usize = 10;
/// How many kinds of goods the game trades.
pub const GOODS_COUNT: usize = 16;

/// How far the price to buy the goods stands above the market's price byte, as a signed byte.
pub const SPREAD_OFFSET: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Goods(pub [u8; GOODS_RECORD_BYTES]);

impl Record for Goods {
    const BYTE_COUNT: usize = GOODS_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Goods {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Goods {
    pub const BLANK: Goods = Goods([0; GOODS_RECORD_BYTES]);
}

pub type GoodsTable = [Goods; GOODS_COUNT];
