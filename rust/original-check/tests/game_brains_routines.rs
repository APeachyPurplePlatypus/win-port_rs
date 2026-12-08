//! The record of the routines that take the game through its turns changes as in the
//! original.
//!
//! The C reconstruction the oracle is built from calls a checkpoint of its own after it
//! writes the record's step; the oracle links a stand-in that does nothing, as the 1995
//! program has no such call.

use colonization_rules::game::Game;
use colonization_rules::game_brains::{
    game_brains_init, game_brains_next_unit_turn, game_brains_reset, game_brains_unit_goto_xy,
    GameBrains,
};
use colonization_rules::unit::UNIT_RECORD_BYTES;
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/game_brains.c`.
const GOODS_VALUE_PATTERN_SALT: usize = 89;
const ORDERED_UNIT_PATTERN_SALT: usize = 97;
const ORDERED_UNIT_COUNT: usize = 8;
const NOT_SET: i16 = 0x5a5a;

const POWER_COUNT: usize = 4;
const GOODS_KIND_COUNT: usize = 16;
const NATION_PRICES_OFFSET: usize = 76;
const HEADER_SELECTED_UNIT_OFFSET: usize = 18;
const HEADER_GAME_IN_PROGRESS_OFFSET: usize = 66;

/// Records whose numbers all differ, are all set, and are all what the routines write.
const BRAINS: [GameBrains; 3] = [
    GameBrains {
        first_number: 11,
        step: 12,
        phase: 13,
        awaiting_human: 14,
        nation: 15,
        unit_held: 16,
    },
    GameBrains {
        first_number: -1,
        step: 0,
        phase: 100,
        awaiting_human: 0,
        nation: 0,
        unit_held: -1,
    },
    GameBrains {
        first_number: 0x1234,
        step: -2,
        phase: 0,
        awaiting_human: 1,
        nation: 3,
        unit_held: 0x7fff,
    },
];

fn extend_with_brains(bytes: &mut Vec<u8>, brains: &GameBrains) {
    for number in [
        brains.first_number,
        brains.step,
        brains.phase,
        brains.awaiting_human,
        brains.nation,
        brains.unit_held,
    ] {
        bytes.extend(number.to_le_bytes());
    }
}

fn assert_record_routine_matches(routine: &str, ported_routine: fn(&mut GameBrains)) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut brains in BRAINS {
        extend_with_brains(&mut oracle_input, &brains);
        ported_routine(&mut brains);
        extend_with_brains(&mut ported_results, &brains);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn game_brains_reset_matches_the_original() {
    assert_record_routine_matches("GameBrains_Reset", game_brains_reset);
}

#[test]
fn game_brains_next_unit_turn_matches_the_original() {
    assert_record_routine_matches("GameBrains_NextUnitTurn", game_brains_next_unit_turn);
}

/// Every price a signed byte holds, for one power and kind of goods or another, in a game
/// that was loaded, with other prices that differ from power to power and from kind to
/// kind; and games that were not loaded, whose goods keep what they were worth.
#[test]
fn game_brains_init_matches_the_original() {
    const LOADED_MARKS: [i16; 3] = [1, -1, 0x7f];

    let mut cases = Vec::new();
    for price in i8::MIN..=i8::MAX {
        let place = price as u8 as usize;
        let mut prices = [[0i8; GOODS_KIND_COUNT]; POWER_COUNT];
        for (power, prices_of_power) in prices.iter_mut().enumerate() {
            for (goods, price_of_goods) in prices_of_power.iter_mut().enumerate() {
                *price_of_goods = (power * 40 + goods * 3 + place) as i8;
            }
        }
        prices[place % POWER_COUNT][place % GOODS_KIND_COUNT] = price;
        cases.push((
            BRAINS[place % BRAINS.len()],
            LOADED_MARKS[place % 3],
            prices,
        ));
    }
    for brains in BRAINS {
        cases.push((brains, 0, [[9; GOODS_KIND_COUNT]; POWER_COUNT]));
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (brains, loaded_mark, prices) in cases {
        extend_with_brains(&mut oracle_input, &brains);
        oracle_input.extend(loaded_mark.to_le_bytes());
        for prices_of_power in prices {
            oracle_input.extend(prices_of_power.map(|price| price as u8));
        }

        let mut game = Game::blank();
        game.brains = brains;
        game.is_loaded = loaded_mark != 0;
        for (nation, prices_of_power) in game.nations.iter_mut().zip(prices) {
            for (goods, price) in prices_of_power.into_iter().enumerate() {
                nation.0[NATION_PRICES_OFFSET + goods] = price as u8;
            }
        }
        game.goods_values = std::array::from_fn(|power| {
            std::array::from_fn(|goods| {
                pattern_byte(power * GOODS_KIND_COUNT + goods, GOODS_VALUE_PATTERN_SALT)
            })
        });
        game.header.0[HEADER_GAME_IN_PROGRESS_OFFSET..HEADER_GAME_IN_PROGRESS_OFFSET + 2]
            .copy_from_slice(&NOT_SET.to_le_bytes());
        game.current.nation = NOT_SET;

        game_brains_init(&mut game);

        extend_with_brains(&mut ported_results, &game.brains);
        ported_results.extend(
            &game.header.0[HEADER_GAME_IN_PROGRESS_OFFSET..HEADER_GAME_IN_PROGRESS_OFFSET + 2],
        );
        ported_results.extend(game.current.nation.to_le_bytes());
        ported_results.extend(game.goods_values.as_flattened());
    }
    assert_matches_original("GameBrains_Init", &oracle_input, &ported_results);
}

/// Each of the first units given orders to go to squares of which only the low byte is
/// kept, from each state of the record.
#[test]
fn game_brains_unit_goto_xy_matches_the_original() {
    const SQUARES: [(i16, i16); 4] = [(0, 0), (57, 71), (0x1fe, 0x203), (-1, -2)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for brains in BRAINS {
        for selected_unit in 0..ORDERED_UNIT_COUNT as i16 {
            for (x, y) in SQUARES {
                extend_with_brains(&mut oracle_input, &brains);
                for number in [selected_unit, x, y] {
                    oracle_input.extend(number.to_le_bytes());
                }

                let mut game = Game::blank();
                game.brains = brains;
                game.header.0[HEADER_SELECTED_UNIT_OFFSET..HEADER_SELECTED_UNIT_OFFSET + 2]
                    .copy_from_slice(&selected_unit.to_le_bytes());
                let units = &mut game.units.records[..ORDERED_UNIT_COUNT];
                for (unit_index, unit) in units.iter_mut().enumerate() {
                    for (offset, byte) in unit.0.iter_mut().enumerate() {
                        *byte = pattern_byte(
                            unit_index * UNIT_RECORD_BYTES + offset,
                            ORDERED_UNIT_PATTERN_SALT,
                        );
                    }
                }

                let result = game_brains_unit_goto_xy(&mut game, x, y);

                ported_results.extend(result.to_le_bytes());
                extend_with_brains(&mut ported_results, &game.brains);
                for unit in &game.units.records[..ORDERED_UNIT_COUNT] {
                    ported_results.extend(unit.0);
                }
            }
        }
    }
    assert_matches_original("GameBrains_UnitGotoXY", &oracle_input, &ported_results);
}
