//! The routines that give Europe's prices for goods give the same results as the original
//! ones.

use colonization_rules::game::Game;
use colonization_rules::market::{europe_ask_price, europe_bid_price, GOODS_KIND_COUNT};
use colonization_rules::nation::{EUROPEAN_NATION_COUNT, NATION_RECORD_BYTES};
use original_check::{assert_matches_original, pattern_byte, NATION_PATTERN_SALT};

const NATION_PRICES_OFFSET: usize = 76;
const GOODS_SPREAD_OFFSET: usize = 4;

const EVERY_BYTE: std::ops::RangeInclusive<i16> = 0..=255;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn game_with_patterned_nations() -> Game {
    let mut game = Game::blank();
    for (nation, record) in game.nations.iter_mut().enumerate() {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            *byte = pattern_byte(nation * NATION_RECORD_BYTES + offset, NATION_PATTERN_SALT);
        }
    }
    game
}

/// Every goods number, in range or not, whose price byte lies inside the nation table, for
/// each European power: the routine does not check the number, so each reads a byte of the
/// patterned table, which holds prices above one, one, nothing and negative ones.
///
/// Left out: goods numbers that read outside the nation table, which the port refuses.
/// Nothing is left out for width: a price is one signed byte.
#[test]
fn europe_bid_price_matches_the_original() {
    let nation_table_bytes = (usize::from(EUROPEAN_NATION_COUNT) * NATION_RECORD_BYTES) as i16;

    let mut game = game_with_patterned_nations();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        let first_price = nation * NATION_RECORD_BYTES as i16 + NATION_PRICES_OFFSET as i16;
        for goods in -first_price..nation_table_bytes - first_price {
            extend_with_i16s(&mut oracle_input, &[nation, goods]);
            game.current.nation = nation;
            extend_with_i16s(&mut ported_results, &[europe_bid_price(&game, goods)]);
        }
    }
    assert_matches_original("europe_bid_price", &oracle_input, &ported_results);
}

struct AskPriceCase {
    nation: i16,
    goods: i16,
    price_byte: i16,
    spread_byte: i16,
}

impl AskPriceCase {
    fn oracle_input(&self) -> [i16; 4] {
        [self.nation, self.goods, self.price_byte, self.spread_byte]
    }

    fn ported_result(&self) -> i16 {
        let mut game = Game::blank();
        game.nations[self.nation as usize].0[NATION_PRICES_OFFSET + self.goods as usize] =
            self.price_byte as u8;
        game.goods_trade[self.goods as usize].0[GOODS_SPREAD_OFFSET] = self.spread_byte as u8;
        game.current.nation = self.nation;
        europe_ask_price(&game, self.goods)
    }
}

/// Every price byte with every spread byte for one power and one kind of goods, then every
/// power and every kind of goods with prices and spreads of each sign.
///
/// Left out: goods numbers past the kinds of goods, where the original reads its spread
/// from whatever follows the goods table and the port refuses. Nothing is left out for
/// width: the sum of two signed bytes fits 16 bits.
fn ask_price_cases() -> Vec<AskPriceCase> {
    const NATION_FOR_EVERY_BYTE: i16 = 2;
    const GOODS_FOR_EVERY_BYTE: i16 = 7;
    const BYTES_OF_EACH_SIGN: [i16; 6] = [0, 1, 19, 127, 128, 255];

    let mut cases = Vec::new();
    for price_byte in EVERY_BYTE {
        for spread_byte in EVERY_BYTE {
            cases.push(AskPriceCase {
                nation: NATION_FOR_EVERY_BYTE,
                goods: GOODS_FOR_EVERY_BYTE,
                price_byte,
                spread_byte,
            });
        }
    }
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        for goods in 0..GOODS_KIND_COUNT as i16 {
            for price_byte in BYTES_OF_EACH_SIGN {
                for spread_byte in BYTES_OF_EACH_SIGN {
                    cases.push(AskPriceCase {
                        nation,
                        goods,
                        price_byte,
                        spread_byte,
                    });
                }
            }
        }
    }
    cases
}

#[test]
fn europe_ask_price_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in ask_price_cases() {
        extend_with_i16s(&mut oracle_input, &case.oracle_input());
        extend_with_i16s(&mut ported_results, &[case.ported_result()]);
    }
    assert_matches_original("europe_ask_price", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "europe_bid_price reads byte -1")]
fn a_price_before_the_nation_table_is_refused() {
    let mut game = Game::blank();
    game.current.nation = 0;
    europe_bid_price(&game, -(NATION_PRICES_OFFSET as i16) - 1);
}

#[test]
#[should_panic(expected = "europe_ask_price reads byte 164")]
fn a_spread_past_the_goods_table_is_refused() {
    europe_ask_price(&Game::blank(), GOODS_KIND_COUNT as i16);
}
