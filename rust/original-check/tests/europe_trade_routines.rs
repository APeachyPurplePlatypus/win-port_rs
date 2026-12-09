//! What trading in Europe does to the markets, the ranking of the European powers, the custom
//! house's goods, the pictures already shown, and where a unit waiting on the docks is drawn
//! give the same results as the original routines.

use colonization_rules::colony::COLONY_RECORD_BYTES;
use colonization_rules::custom_house::{custom_sell, custom_set};
use colonization_rules::docks::get_unit_loc;
use colonization_rules::europe_trade::{
    cargo_from_europe, cargo_to_europe, traffic_from_europe, traffic_to_europe,
};
use colonization_rules::game::Game;
use colonization_rules::nation::{NationControl, NATION_RECORD_BYTES};
use colonization_rules::ranking::set_ranks;
use colonization_rules::woodcut::{woodcut_get, woodcut_set};
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/europe_trade.c`.
const NATION_PATTERN_SALT: usize = 191;
const COLONY_PATTERN_SALT: usize = 193;
const GAME_PATTERN_SALT: usize = 197;
const PATTERNED_COLONY_COUNT: usize = 4;
const NOT_SET: i16 = 0x5a5a;

const HEADER_DIFFICULTY_OFFSET: usize = 38;
const HEADER_WOODCUTS_SEEN_OFFSET: usize = 138;
const NATION_TAX_OFFSET: usize = 1;
const NATION_GOLD_OFFSET: usize = 42;
const NATION_PRICES_OFFSET: usize = 76;
const GOODS_SPREAD_OFFSET: usize = 4;
const GOODS_SHIFT_OFFSET: usize = 8;
const COLONY_CUSTOM_HOUSE_GOODS_OFFSET: usize = 138;
const BITS_PER_BYTE: i16 = 8;

const EUROPEAN_NATION_COUNT: usize = 4;
const HUMAN: i8 = 0;
const DIFFICULTY_WITH_NO_ADJUSTMENT: i32 = 2;
const SIXTEENTHS_PER_LEVEL: i32 = 16;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn fits_sixteen_bits(value: i32) -> bool {
    i16::try_from(value).is_ok()
}

#[derive(Clone, Copy)]
struct TradeCase {
    goods: i16,
    amount: i16,
    nation: i16,
    difficulty: u8,
    shift: u8,
    tax: i8,
    price: i8,
    spread: i8,
    controls: [i8; EUROPEAN_NATION_COUNT],
}

impl TradeCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(
            &mut input,
            &[
                self.goods,
                self.amount,
                self.nation,
                i16::from(self.difficulty),
                i16::from(self.shift),
                i16::from(self.tax),
                i16::from(self.price),
                i16::from(self.spread),
            ],
        );
        extend_with_i16s(&mut input, &self.controls.map(i16::from));
        input
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        for (nation, record) in game.nations.iter_mut().enumerate() {
            for (offset, byte) in record.0.iter_mut().enumerate() {
                *byte = pattern_byte(nation * NATION_RECORD_BYTES + offset, NATION_PATTERN_SALT);
            }
        }
        let goods = self.goods as usize;
        let trader = &mut game.nations[self.nation as usize];
        trader.0[NATION_TAX_OFFSET] = self.tax as u8;
        trader.0[NATION_PRICES_OFFSET + goods] = self.price as u8;
        game.goods_trade[goods].0[GOODS_SHIFT_OFFSET] = self.shift;
        game.goods_trade[goods].0[GOODS_SPREAD_OFFSET] = self.spread as u8;
        game.header.0[HEADER_DIFFICULTY_OFFSET] = self.difficulty;
        game.current.nation = self.nation;
        for (nation_text, control) in game.nation_texts.iter_mut().zip(self.controls) {
            nation_text.set_control(NationControl(control));
        }
        game
    }

    /// The adjustment for the level of difficulty before its division by a hundred.
    fn difficulty_product(&self) -> i32 {
        let is_played_by_a_person = self.controls[self.nation as usize] == HUMAN;
        let level = if is_played_by_a_person {
            i32::from(self.difficulty)
        } else {
            0
        };
        (level - DIFFICULTY_WITH_NO_ADJUSTMENT) * SIXTEENTHS_PER_LEVEL * i32::from(self.amount)
    }

    fn price_effect(&self) -> i32 {
        let shifted_amount = i64::from(self.amount) << (self.shift & 31);
        let Ok(shifted_amount) = i32::try_from(shifted_amount) else {
            return i32::MAX;
        };
        (self.difficulty_product() / 100).saturating_add(shifted_amount)
    }

    fn sale_is_the_same_at_both_widths(&self) -> bool {
        let bid = (i32::from(self.price) - 1).max(0);
        fits_sixteen_bits(self.difficulty_product())
            && fits_sixteen_bits(self.price_effect().saturating_mul(2))
            && fits_sixteen_bits(bid * i32::from(self.amount))
    }

    fn purchase_is_the_same_at_both_widths(&self) -> bool {
        let ask = (i32::from(self.price) + i32::from(self.spread)).max(0);
        fits_sixteen_bits(self.difficulty_product())
            && fits_sixteen_bits(ask * i32::from(self.amount))
    }
}

/// Two families of trades. The first is about the pressure on prices: the first, a middle
/// and the last kind of goods, amounts each way, each nation trading, three levels of
/// difficulty, shifts from none to the largest byte, with a person or the computer playing
/// the trader. The second is about the gold: tax rates from below nothing to the largest
/// signed byte, and prices and spreads on each side of where the bid and the ask stop at
/// nothing.
fn trade_cases() -> Vec<TradeCase> {
    const GOODS: [i16; 3] = [0, 7, 15];
    const AMOUNTS: [i16; 7] = [-100, -1, 0, 1, 50, 100, 300];
    const DIFFICULTIES: [u8; 3] = [0, 2, 4];
    const SHIFTS: [u8; 8] = [0, 1, 2, 5, 15, 16, 31, 255];
    const CONTROLS: [[i8; EUROPEAN_NATION_COUNT]; 2] = [[0, 1, 0, 0], [1, 0, 2, 1]];
    const TAXES: [i8; 6] = [0, 7, 50, 100, -20, 127];
    const PRICES: [i8; 5] = [-3, 0, 1, 19, 100];
    const SPREADS: [i8; 3] = [0, 2, -5];
    const USUAL: TradeCase = TradeCase {
        goods: 0,
        amount: 0,
        nation: 0,
        difficulty: 2,
        shift: 1,
        tax: 7,
        price: 19,
        spread: 2,
        controls: CONTROLS[0],
    };

    let mut cases = Vec::new();
    for goods in GOODS {
        for amount in AMOUNTS {
            for nation in 0..EUROPEAN_NATION_COUNT as i16 {
                let traded = TradeCase {
                    goods,
                    amount,
                    nation,
                    ..USUAL
                };
                for difficulty in DIFFICULTIES {
                    for shift in SHIFTS {
                        cases.extend(CONTROLS.map(|controls| TradeCase {
                            difficulty,
                            shift,
                            controls,
                            ..traded
                        }));
                    }
                }
                for tax in TAXES {
                    for price in PRICES {
                        cases.extend(SPREADS.map(|spread| TradeCase {
                            tax,
                            price,
                            spread,
                            ..traded
                        }));
                    }
                }
            }
        }
    }
    cases
}

fn assert_trades_match(
    routine: &str,
    record_trade: fn(&mut Game, i16, i16),
    is_the_same_at_both_widths: fn(&TradeCase) -> bool,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for trade in trade_cases().into_iter().filter(is_the_same_at_both_widths) {
        oracle_input.extend(trade.oracle_input());
        let mut game = trade.game();
        record_trade(&mut game, trade.goods, trade.amount);
        for nation in &game.nations {
            ported_results.extend(nation.0);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Left out: trades where the adjustment for difficulty, twice the pressure on prices, or
/// the bid times the amount does not fit 16 bits, because the original divides each of them
/// afterwards and the oracle's wider `int` gives a different quotient.
#[test]
fn traffic_to_europe_matches_the_original() {
    assert_trades_match(
        "traffic_to_europe",
        traffic_to_europe,
        TradeCase::sale_is_the_same_at_both_widths,
    );
}

/// Left out: trades where the adjustment for difficulty does not fit 16 bits before its
/// division, or the ask times the amount does not, which the original widens to 32 bits
/// only after it has wrapped. Pressure that passes 16 bits is kept: it is only added.
#[test]
fn traffic_from_europe_matches_the_original() {
    assert_trades_match(
        "traffic_from_europe",
        traffic_from_europe,
        TradeCase::purchase_is_the_same_at_both_widths,
    );
}

/// Every trade of `trade_cases`, its amount being the amount wanted, for a unit whose kind
/// has no cargo slot and one whose kind has two. The buyer starts with gold that pays for
/// some of the purchases and not for others.
///
/// Left out: what `traffic_from_europe` leaves out, judged by the amount bought, which is a
/// hundred at most.
#[test]
fn cargo_from_europe_matches_the_original() {
    const BUYING_UNIT: i16 = 2;
    const BUYING_UNIT_KIND: u8 = 14;
    const MOST_BOUGHT_AT_ONCE: i16 = 100;
    const GOLD_BEFORE_BUYING: i32 = 5000;
    const UNIT_KIND_OFFSET: usize = 2;
    const UNIT_TYPE_HOLDS_OFFSET: usize = 7;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for trade in trade_cases() {
        let purchase = TradeCase {
            amount: trade.amount.min(MOST_BOUGHT_AT_ONCE),
            ..trade
        };
        if !purchase.purchase_is_the_same_at_both_widths() {
            continue;
        }
        for slots_of_kind in [0u8, 2] {
            oracle_input.extend(trade.oracle_input());
            extend_with_i16s(&mut oracle_input, &[i16::from(slots_of_kind)]);

            let mut game = trade.game();
            game.nations[trade.nation as usize].0[NATION_GOLD_OFFSET..][..4]
                .copy_from_slice(&GOLD_BEFORE_BUYING.to_le_bytes());
            game.units.records[BUYING_UNIT as usize].0[UNIT_KIND_OFFSET] = BUYING_UNIT_KIND;
            game.unit_types[usize::from(BUYING_UNIT_KIND)].0[UNIT_TYPE_HOLDS_OFFSET] =
                slots_of_kind;
            let cost = cargo_from_europe(&mut game, BUYING_UNIT, trade.goods, trade.amount);
            extend_with_i16s(&mut ported_results, &[cost]);
            for nation in &game.nations {
                ported_results.extend(nation.0);
            }
            ported_results.extend(game.units.records[BUYING_UNIT as usize].0);
        }
    }
    assert_matches_original("cargo_from_europe", &oracle_input, &ported_results);
}

/// How the selling unit's hold is set up for a sale: which slot is sold, how many are used,
/// what every slot holds, and how many slots the unit's kind has.
struct HoldForSale {
    slot: i16,
    slot_count: u8,
    amount_held: u8,
    slots_of_kind: u8,
}

/// An unused slot; a slot past the last one used; the only slot used; and a full hold
/// with nowhere and with somewhere to put back what is not sold.
const HOLDS_FOR_SALE: [HoldForSale; 5] = [
    HoldForSale {
        slot: 0,
        slot_count: 0,
        amount_held: 60,
        slots_of_kind: 4,
    },
    HoldForSale {
        slot: 2,
        slot_count: 2,
        amount_held: 60,
        slots_of_kind: 4,
    },
    HoldForSale {
        slot: 0,
        slot_count: 1,
        amount_held: 60,
        slots_of_kind: 0,
    },
    HoldForSale {
        slot: 1,
        slot_count: 3,
        amount_held: 255,
        slots_of_kind: 3,
    },
    HoldForSale {
        slot: 2,
        slot_count: 3,
        amount_held: 100,
        slots_of_kind: 6,
    },
];

const SELLING_UNIT: i16 = 2;
const SELLING_UNIT_KIND: u8 = 14;

/// Adds a sale of what a slot of the selling unit holds, offered at most `offer.amount`, to
/// the oracle's input and the port's results, unless the sale is one that is left out.
fn extend_with_sale(
    oracle_input: &mut Vec<u8>,
    ported_results: &mut Vec<u8>,
    offer: &TradeCase,
    hold: &HoldForSale,
) {
    const GOODS_BITS: u8 = 4;
    const UNIT_KIND_OFFSET: usize = 2;
    const UNIT_CARGO_COUNT_OFFSET: usize = 12;
    const UNIT_CARGO_OFFSET: usize = 13;
    const UNIT_CARGO_BYTES: usize = 3;
    const UNIT_HOLD_OFFSET: usize = 16;
    const UNIT_HOLD_BYTES: usize = 6;
    const UNIT_TYPE_HOLDS_OFFSET: usize = 7;

    let sale = TradeCase {
        amount: offer.amount.min(i16::from(hold.amount_held)),
        ..*offer
    };
    if !sale.sale_is_the_same_at_both_widths() {
        return;
    }
    oracle_input.extend(offer.oracle_input());
    extend_with_i16s(
        oracle_input,
        &[
            hold.slot,
            i16::from(hold.slot_count),
            i16::from(hold.amount_held),
            i16::from(hold.slots_of_kind),
        ],
    );

    let mut game = offer.game();
    let goods_in_both_halves = (offer.goods as u8) | (offer.goods as u8) << GOODS_BITS;
    let unit = &mut game.units.records[SELLING_UNIT as usize].0;
    unit[UNIT_KIND_OFFSET] = SELLING_UNIT_KIND;
    unit[UNIT_CARGO_COUNT_OFFSET] = hold.slot_count;
    unit[UNIT_CARGO_OFFSET..][..UNIT_CARGO_BYTES].fill(goods_in_both_halves);
    unit[UNIT_HOLD_OFFSET..][..UNIT_HOLD_BYTES].fill(hold.amount_held);
    game.unit_types[usize::from(SELLING_UNIT_KIND)].0[UNIT_TYPE_HOLDS_OFFSET] = hold.slots_of_kind;
    game.found_cargo_amount = NOT_SET;
    let price = cargo_to_europe(&mut game, SELLING_UNIT, hold.slot, offer.amount);
    extend_with_i16s(
        ported_results,
        &[price.unwrap_or(NOT_SET), game.found_cargo_amount],
    );
    for nation in &game.nations {
        ported_results.extend(nation.0);
    }
    ported_results.extend(game.units.records[SELLING_UNIT as usize].0);
}

/// One in every few trades of `trade_cases`, against each of `HOLDS_FOR_SALE`, the most sold
/// being the trade's amount and being exactly what the slot holds.
///
/// Left out: what `traffic_to_europe` leaves out, judged by the amount really sold, and
/// trades where the bid times that amount does not fit 16 bits, because the original keeps
/// the price in 16 bits and the oracle does not.
#[test]
fn cargo_to_europe_matches_the_original() {
    const TRADES_SKIPPED_BETWEEN_CASES: usize = 11;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for trade in trade_cases()
        .into_iter()
        .step_by(TRADES_SKIPPED_BETWEEN_CASES)
    {
        for hold in &HOLDS_FOR_SALE {
            for most_sold in [trade.amount, i16::from(hold.amount_held)] {
                let offer = TradeCase {
                    amount: most_sold,
                    ..trade
                };
                extend_with_sale(&mut oracle_input, &mut ported_results, &offer, hold);
            }
        }
    }
    assert_matches_original("cargo_to_europe", &oracle_input, &ported_results);
}

/// Every unit number from before the first to past the second row and the extremes, with
/// row starts of both signs. Nothing is left out for width: the routine only multiplies and
/// adds after its comparisons.
#[test]
fn get_unit_loc_matches_the_original() {
    const ROW_STARTS: [i16; 5] = [0, 7, 100, -20, i16::MAX];

    let unit_numbers = (-3..=12).chain([i16::MIN, i16::MAX]);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_number in unit_numbers {
        for row_start in ROW_STARTS {
            extend_with_i16s(&mut oracle_input, &[unit_number, row_start]);
            let location = get_unit_loc(unit_number, row_start);
            extend_with_i16s(
                &mut ported_results,
                &[
                    location.row,
                    location.x,
                    location.y.unwrap_or(NOT_SET),
                    location.width,
                    location.height,
                ],
            );
        }
    }
    assert_matches_original("get_unit_loc", &oracle_input, &ported_results);
}

/// Every picture number whose bit is inside the game's record: the 32 pictures, and the
/// numbers below them back to the record's first bit, with four arrangements of the
/// pictures shown.
///
/// Left out: numbers past the last picture and before the record, which the port refuses.
#[test]
fn woodcut_get_matches_the_original() {
    const SHOWN: [[u8; 4]; 4] = [
        [0; 4],
        [0xff; 4],
        [0x01, 0x80, 0x55, 0xaa],
        [0xa5, 0x3c, 0x00, 0xf1],
    ];
    const LAST_PICTURE: i16 = 32;

    let first_number_in_record = 1 - HEADER_WOODCUTS_SEEN_OFFSET as i16 * BITS_PER_BYTE;
    let mut game = Game::blank();
    for (offset, byte) in game.header.0.iter_mut().enumerate() {
        *byte = pattern_byte(offset, GAME_PATTERN_SALT);
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for shown in SHOWN {
        game.header.0[HEADER_WOODCUTS_SEEN_OFFSET..].copy_from_slice(&shown);
        for picture_number in first_number_in_record..=LAST_PICTURE {
            extend_with_i16s(&mut oracle_input, &[picture_number]);
            oracle_input.extend(shown);
            extend_with_i16s(&mut ported_results, &[woodcut_get(&game, picture_number)]);
        }
    }
    assert_matches_original("woodcut_get", &oracle_input, &ported_results);
}

/// Every picture number whose bit is inside the game's record, noted as shown, as shown by
/// other non-zero numbers of both signs, and as not shown, with four arrangements of the pictures shown
/// beforehand.
///
/// Left out: numbers past the last picture and before the record, which the port refuses.
#[test]
fn woodcut_set_matches_the_original() {
    const SHOWN: [[u8; 4]; 4] = [
        [0; 4],
        [0xff; 4],
        [0x01, 0x80, 0x55, 0xaa],
        [0xa5, 0x3c, 0x00, 0xf1],
    ];
    const LAST_PICTURE: i16 = 32;

    let first_number_in_record = 1 - HEADER_WOODCUTS_SEEN_OFFSET as i16 * BITS_PER_BYTE;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for shown in SHOWN {
        for picture_number in first_number_in_record..=LAST_PICTURE {
            for is_shown in [1, 0x100, -1, 0] {
                extend_with_i16s(&mut oracle_input, &[picture_number, is_shown]);
                oracle_input.extend(shown);
                let mut game = Game::blank();
                for (offset, byte) in game.header.0.iter_mut().enumerate() {
                    *byte = pattern_byte(offset, GAME_PATTERN_SALT);
                }
                game.header.0[HEADER_WOODCUTS_SEEN_OFFSET..].copy_from_slice(&shown);
                woodcut_set(&mut game, picture_number, is_shown);
                ported_results.extend(game.header.0);
            }
        }
    }
    assert_matches_original("woodcut_set", &oracle_input, &ported_results);
}

fn game_with_patterned_colonies() -> Game {
    let mut game = Game::blank();
    for (colony, record) in game.colonies[..PATTERNED_COLONY_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            *byte = pattern_byte(colony * COLONY_RECORD_BYTES + offset, COLONY_PATTERN_SALT);
        }
    }
    game
}

/// The goods numbers whose bit is inside the patterned colonies when `colony` is current.
fn goods_numbers_inside_the_colonies(colony: usize) -> std::ops::Range<i16> {
    let bytes_before = colony * COLONY_RECORD_BYTES + COLONY_CUSTOM_HOUSE_GOODS_OFFSET;
    let bytes_from = PATTERNED_COLONY_COUNT * COLONY_RECORD_BYTES - bytes_before;
    -(bytes_before as i16 * BITS_PER_BYTE)..bytes_from as i16 * BITS_PER_BYTE
}

/// Each patterned colony as the current one, with every goods number whose bit is inside
/// those colonies: the sixteen kinds of goods and the numbers before and past them.
///
/// Left out: numbers whose bit is outside the patterned colonies.
#[test]
fn custom_sell_matches_the_original() {
    let mut game = game_with_patterned_colonies();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony in 0..PATTERNED_COLONY_COUNT {
        game.current.colony_record = colony;
        for goods in goods_numbers_inside_the_colonies(colony) {
            extend_with_i16s(&mut oracle_input, &[colony as i16, goods]);
            extend_with_i16s(&mut ported_results, &[custom_sell(&game, goods)]);
        }
    }
    assert_matches_original("custom_sell", &oracle_input, &ported_results);
}

/// Each patterned colony as the current one, with the sixteen kinds of goods, the numbers
/// around them and the first and last numbers inside the patterned colonies, sold, sold with
/// another non-zero value, and not sold.
///
/// Left out: numbers whose bit is outside the patterned colonies.
#[test]
fn custom_set_matches_the_original() {
    const IS_SOLD_VALUES: [i16; 3] = [0, 1, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony in 0..PATTERNED_COLONY_COUNT {
        let inside = goods_numbers_inside_the_colonies(colony);
        let goods_numbers = (-20..=40).chain([inside.start, inside.end - 1]);
        for goods in goods_numbers {
            for is_sold in IS_SOLD_VALUES {
                extend_with_i16s(&mut oracle_input, &[colony as i16, goods, is_sold]);
                let mut game = game_with_patterned_colonies();
                game.current.colony_record = colony;
                custom_set(&mut game, goods, is_sold != 0);
                for record in &game.colonies[..PATTERNED_COLONY_COUNT] {
                    ported_results.extend(record.0);
                }
            }
        }
    }
    assert_matches_original("custom_set", &oracle_input, &ported_results);
}

/// What one nation's score is made from.
#[derive(Clone, Copy, PartialEq)]
struct Strength {
    population: u8,
    colony_count: u8,
    military_power: u16,
    gold: i32,
}

/// Every mix of no, some and the most colonists and colonies, three military powers, and
/// gold below nothing, just short of a point, worth a few points and worth many.
fn strengths() -> Vec<Strength> {
    const POPULATIONS: [u8; 3] = [0, 10, 255];
    const COLONY_COUNTS: [u8; 3] = [0, 5, 255];
    const MILITARY_POWERS: [u16; 3] = [0, 40, 20000];
    const GOLD: [i32; 4] = [-250, 99, 1050, 1_000_000];

    let mut strengths = Vec::new();
    for population in POPULATIONS {
        for colony_count in COLONY_COUNTS {
            for military_power in MILITARY_POWERS {
                strengths.extend(GOLD.map(|gold| Strength {
                    population,
                    colony_count,
                    military_power,
                    gold,
                }));
            }
        }
    }
    strengths
}

/// Nations that differ only in gold, on each side of every amount where a point of score is
/// won, below nothing and above.
fn strengths_in_gold_alone() -> Vec<Strength> {
    const GOLD: [i32; 14] = [
        -250, -200, -199, -100, -99, -1, 0, 99, 100, 101, 199, 200, 10_099, 10_100,
    ];

    GOLD.map(|gold| Strength {
        population: 0,
        colony_count: 0,
        military_power: 0,
        gold,
    })
    .to_vec()
}

/// Every pair of strengths for the first two nations, with the other two taking strengths
/// that move through the list at other paces, so that every order of the four comes up, and
/// ties between two, three and all four; once with every mix of strengths and once with
/// nations that differ only in gold.
///
/// Left out: military power from 32768, which the original reads as negative and the
/// oracle's wider `int` does not; and gold or scores past 16 bits, which the original cuts
/// short before it compares them.
#[test]
fn set_ranks_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for strengths in [strengths(), strengths_in_gold_alone()] {
        for nations in foursomes_of(&strengths) {
            extend_with_i16s(&mut oracle_input, &nations.map(|s| i16::from(s.population)));
            extend_with_i16s(
                &mut oracle_input,
                &nations.map(|s| i16::from(s.colony_count)),
            );
            extend_with_i16s(&mut oracle_input, &nations.map(|s| s.military_power as i16));
            for strength in nations {
                oracle_input.extend(strength.gold.to_le_bytes());
            }

            let mut game = Game::blank();
            game.standings.nations_by_rank = [NOT_SET; EUROPEAN_NATION_COUNT];
            game.standings.ranks = [NOT_SET as u16; EUROPEAN_NATION_COUNT];
            for (nation, strength) in nations.into_iter().enumerate() {
                game.standings.populations[nation] = strength.population;
                game.standings.colony_counts[nation] = strength.colony_count;
                game.standings.military_powers[nation] = strength.military_power;
                game.nations[nation].0[NATION_GOLD_OFFSET..NATION_GOLD_OFFSET + 4]
                    .copy_from_slice(&strength.gold.to_le_bytes());
            }
            set_ranks(&mut game);
            extend_with_i16s(&mut ported_results, &game.standings.nations_by_rank);
            extend_with_i16s(
                &mut ported_results,
                &game.standings.ranks.map(|rank| rank as i16),
            );
        }
    }
    assert_matches_original("set_ranks", &oracle_input, &ported_results);
}

/// Every pair from the list for the first two places, with the other two places moving
/// through the list at other paces.
fn foursomes_of(strengths: &[Strength]) -> Vec<[Strength; EUROPEAN_NATION_COUNT]> {
    let count = strengths.len();
    let mut foursomes = Vec::new();
    for first in 0..count {
        for second in 0..count {
            let third = (first * 7 + second * 3) % count;
            let fourth = (first + second * 5 + 1) % count;
            foursomes.push([first, second, third, fourth].map(|index| strengths[index]));
        }
    }
    foursomes
}
