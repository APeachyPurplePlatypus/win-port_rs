//! The ported routines for prices in Europe, the removal of a trade route, and some small
//! ones about buildings, orders and the computer's strategies give the same results as the
//! original ones.

use colonization_rules::colony_facts::{food_box_size, top_building};
use colonization_rules::current::set_europe;
use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::market::{market_price_fall, market_price_rise};
use colonization_rules::route::{dest_name, kill_dest, route_remove, set_dest};
use colonization_rules::strategy::clear_strategy_row;
use colonization_rules::unit_facts::clear_selected_orders;
use original_check::{assert_matches_original, pattern_byte};

const NATION_RECORD_BYTES: usize = 316;
const NATION_PRICES_OFFSET: usize = 76;
const UNIT_RECORD_BYTES: usize = 28;
const UNIT_KIND_OFFSET: usize = 2;
const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
const UNIT_ORDERS_OFFSET: usize = 8;
const UNIT_ROUTE_AND_STOP_OFFSET: usize = 23;
const UNIT_TYPE_HOLDS_OFFSET: usize = 7;
const BUILDING_GREATER_OFFSET: usize = 4;
const PLAN_RECORD_BYTES: usize = 4;
const ROUTE_RECORD_BYTES: usize = 74;
const HEADER_SELECTED_UNIT_OFFSET: usize = 18;
const HEADER_TURN_NATION_OFFSET: usize = 20;
const HEADER_UNIT_COUNT_OFFSET: usize = 28;
const HEADER_TRADE_ROUTE_COUNT_OFFSET: usize = 32;

/// Match `oracle/groups/trade_routes.c`.
const PRICE_NATION_PATTERN_SALT: usize = 179;
const ORDERED_UNIT_PATTERN_SALT: usize = 181;
const STRATEGY_PATTERN_SALT: usize = 191;
const REMOVED_ROUTE_PATTERN_SALT: usize = 193;
const GOODS_KIND_COUNT: i16 = 16;
const BUILDING_COUNT: usize = 42;
const ORDERED_UNIT_COUNT: usize = 8;
const ROUTED_UNIT_COUNT: usize = 8;
const UNIT_TYPE_COUNT: usize = 24;
const NOT_STORED: i16 = -9;
const NO_BUILDING: i8 = -1;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

/// Each European power as the current one; every kind of goods, two before the first and
/// some past the last, which reach other bytes of the power's record; and prices at both
/// ends of a signed byte and around nothing.
fn assert_price_routine_matches(routine: &str, ported_routine: fn(&mut Game, i16)) {
    const PRICES: [i8; 6] = [-128, -1, 0, 1, 2, 127];

    let mut patterned_game = Game::blank();
    for (index, nation) in patterned_game.nations.iter_mut().enumerate() {
        for (offset, byte) in nation.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * NATION_RECORD_BYTES + offset,
                PRICE_NATION_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..patterned_game.nations.len() {
        for goods in -2..=18 {
            for price in PRICES {
                extend_with_i16s(&mut oracle_input, &[nation as i16, goods, i16::from(price)]);
                let mut game = patterned_game.clone();
                if (0..GOODS_KIND_COUNT).contains(&goods) {
                    game.nations[nation].0[NATION_PRICES_OFFSET + goods as usize] = price as u8;
                }
                set_europe(&mut game, nation as i16);
                ported_routine(&mut game, goods);
                ported_results.extend(game.nations.iter().flat_map(|nation| nation.0));
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn market_price_fall_matches_the_original() {
    assert_price_routine_matches("market_price_fall", market_price_fall);
}

#[test]
fn market_price_rise_matches_the_original() {
    assert_price_routine_matches("market_price_rise", market_price_rise);
}

/// Every building, where none can be built up, where they stand in lines of three, and
/// where one line runs backwards through the table.
///
/// Left out: buildings built up in a ring, which neither program leaves, and a negative
/// building, whose record the port refuses to read before the table.
#[test]
fn top_building_matches_the_original() {
    let single_buildings = [NO_BUILDING; BUILDING_COUNT];
    let lines_of_three: [i8; BUILDING_COUNT] = std::array::from_fn(|building| {
        if building % 3 == 2 {
            NO_BUILDING
        } else {
            building as i8 + 1
        }
    });
    let a_line_backwards: [i8; BUILDING_COUNT] = std::array::from_fn(|building| {
        if building == 0 {
            NO_BUILDING
        } else {
            building as i8 - 1
        }
    });

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for greater_buildings in [single_buildings, lines_of_three, a_line_backwards] {
        let mut game = Game::blank();
        for (building, greater_building) in greater_buildings.into_iter().enumerate() {
            game.buildings[building].0[BUILDING_GREATER_OFFSET] = greater_building as u8;
        }
        for building in 0..BUILDING_COUNT as i16 {
            oracle_input.extend(greater_buildings.map(|greater| greater as u8));
            extend_with_i16s(&mut oracle_input, &[building]);
            extend_with_i16s(&mut ported_results, &[top_building(&game, building)]);
        }
    }
    assert_matches_original("top_building", &oracle_input, &ported_results);
}

/// The original stores two of the measures only where it is handed a place for them; the
/// port always gives all three, and each is compared where the original stored it.
#[test]
fn food_box_size_matches_the_original() {
    let food_box = food_box_size();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for is_first_place_given in [false, true] {
        for is_second_place_given in [false, true] {
            extend_with_i16s(
                &mut oracle_input,
                &[
                    i16::from(is_first_place_given),
                    i16::from(is_second_place_given),
                ],
            );
            let stored_in_first = if is_first_place_given {
                food_box.span
            } else {
                NOT_STORED
            };
            let stored_in_second = if is_second_place_given {
                food_box.cell
            } else {
                NOT_STORED
            };
            extend_with_i16s(
                &mut ported_results,
                &[food_box.food_to_fill, stored_in_first, stored_in_second],
            );
        }
    }
    assert_matches_original("food_box_size", &oracle_input, &ported_results);
}

/// Each of the first units as the one the player is giving orders to.
///
/// Left out: "no unit", whose record the port refuses to write before the table.
#[test]
fn clear_selected_orders_matches_the_original() {
    let mut patterned_game = Game::blank();
    for (index, unit) in patterned_game.units.records[..ORDERED_UNIT_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in unit.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * UNIT_RECORD_BYTES + offset,
                ORDERED_UNIT_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for selected_unit in 0..ORDERED_UNIT_COUNT as i16 {
        extend_with_i16s(&mut oracle_input, &[selected_unit]);
        let mut game = patterned_game.clone();
        set_header_i16(&mut game, HEADER_SELECTED_UNIT_OFFSET, selected_unit);
        clear_selected_orders(&mut game);
        let reported_units = &game.units.records[..ORDERED_UNIT_COUNT];
        ported_results.extend(reported_units.iter().flat_map(|unit| unit.0));
    }
    assert_matches_original("clear_selected_orders", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "clear_selected_orders")]
fn orders_of_no_unit_are_not_cleared() {
    const NO_UNIT: i16 = -1;

    let mut game = Game::blank();
    set_header_i16(&mut game, HEADER_SELECTED_UNIT_OFFSET, NO_UNIT);
    clear_selected_orders(&mut game);
}

/// Each European power's strategies emptied among the others'.
///
/// Left out: nations that are not European, whose strategies the port refuses to write
/// outside the table.
#[test]
fn clear_strategy_row_matches_the_original() {
    const EUROPEAN_NATION_COUNT: i16 = 4;

    let mut patterned_game = Game::blank();
    for (index, strategy) in patterned_game.strategies.iter_mut().enumerate() {
        for (offset, byte) in strategy.0.iter_mut().enumerate() {
            *byte = pattern_byte(index * PLAN_RECORD_BYTES + offset, STRATEGY_PATTERN_SALT);
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        extend_with_i16s(&mut oracle_input, &[nation]);
        let mut game = patterned_game.clone();
        clear_strategy_row(&mut game.strategies, nation);
        ported_results.extend(game.strategies.iter().flat_map(|strategy| strategy.0));
    }
    assert_matches_original("clear_strategy_row", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "clear_strategy_row")]
fn strategies_of_a_nation_past_the_table_are_not_cleared() {
    const FIRST_NATIVE_NATION: i16 = 4;

    let mut game = Game::blank();
    clear_strategy_row(&mut game.strategies, FIRST_NATIVE_NATION);
}

/// A unit's owner and flags, its kind, its orders and the byte its route and stop share.
type RoutedUnit = (u8, u8, u8, u8);

const WAGON_TRAIN: u8 = 10;
const CARAVEL: u8 = 13;
const MERCHANTMAN: u8 = 14;
const FRIGATE: u8 = 17;
const COLONIST: u8 = 0;
const NO_ORDERS: u8 = 0;
const SENTRY: u8 = 1;
const TRADE_ROUTE: u8 = 2;

/// Carriers of two nations on every route from none to the eleventh, at different stops,
/// following their route and not, with other flags beside the owner; and units that carry
/// nothing.
const ROUTED_UNIT_SETS: [[RoutedUnit; ROUTED_UNIT_COUNT]; 3] = [
    [
        (0, MERCHANTMAN, TRADE_ROUTE, 0x00),
        (0, MERCHANTMAN, TRADE_ROUTE, 0x21),
        (0, WAGON_TRAIN, SENTRY, 0x32),
        (0x10, CARAVEL, TRADE_ROUTE, 0x13),
        (1, FRIGATE, TRADE_ROUTE, 0x41),
        (1, WAGON_TRAIN, NO_ORDERS, 0x02),
        (0, COLONIST, TRADE_ROUTE, 0x51),
        (0, MERCHANTMAN, NO_ORDERS, 0x64),
    ],
    [
        (1, CARAVEL, TRADE_ROUTE, 0x7b),
        (1, CARAVEL, SENTRY, 0xf5),
        (0xf1, WAGON_TRAIN, TRADE_ROUTE, 0x86),
        (1, COLONIST, NO_ORDERS, 0x05),
        (0, FRIGATE, TRADE_ROUTE, 0x06),
        (1, MERCHANTMAN, TRADE_ROUTE, 0x0a),
        (1, MERCHANTMAN, TRADE_ROUTE, 0x09),
        (1, WAGON_TRAIN, TRADE_ROUTE, 0xc7),
    ],
    [
        (0, WAGON_TRAIN, TRADE_ROUTE, 0x18),
        (1, WAGON_TRAIN, TRADE_ROUTE, 0x28),
        (0, CARAVEL, TRADE_ROUTE, 0x39),
        (1, CARAVEL, TRADE_ROUTE, 0x47),
        (0, MERCHANTMAN, SENTRY, 0x0f),
        (1, MERCHANTMAN, SENTRY, 0x0e),
        (0, FRIGATE, TRADE_ROUTE, 0x93),
        (1, FRIGATE, TRADE_ROUTE, 0xa4),
    ],
];

/// Each set of units, with all, some and none of them counted, either nation on turn and
/// tables of unit types in which only ships and wagon trains carry or every kind does;
/// from one route to a full table, removing the first, the last and those between.
///
/// Left out: a route that is not among those counted, a count past the table, and a count
/// of units past the table, where the original reads and writes outside its tables and the
/// port refuses to.
#[test]
fn route_remove_matches_the_original() {
    const UNIT_COUNTS: [i16; 3] = [0, 5, 8];
    const ROUTE_COUNTS: [i16; 4] = [1, 2, 7, 12];
    const HOLDS_OF_CARRIERS: [(u8, u8); 7] = [
        (WAGON_TRAIN, 2),
        (CARAVEL, 2),
        (MERCHANTMAN, 4),
        (15, 6),
        (16, 2),
        (FRIGATE, 4),
        (18, 6),
    ];

    let mut only_carriers_hold = [0u8; UNIT_TYPE_COUNT];
    for (kind, holds) in HOLDS_OF_CARRIERS {
        only_carriers_hold[kind as usize] = holds;
    }
    let every_kind_holds = [1u8; UNIT_TYPE_COUNT];

    let mut patterned_game = Game::blank();
    for (index, route) in patterned_game.routes.iter_mut().enumerate() {
        for (offset, byte) in route.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * ROUTE_RECORD_BYTES + offset,
                REMOVED_ROUTE_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for units in ROUTED_UNIT_SETS {
        for holds in [only_carriers_hold, every_kind_holds] {
            for nation_on_turn in [0, 1] {
                for unit_count in UNIT_COUNTS {
                    for route_count in ROUTE_COUNTS {
                        for route in 0..route_count {
                            extend_with_i16s(
                                &mut oracle_input,
                                &[nation_on_turn, unit_count, route_count, route],
                            );
                            for (owner_and_flags, kind, orders, route_and_stop) in units {
                                oracle_input.extend([
                                    owner_and_flags,
                                    kind,
                                    orders,
                                    route_and_stop,
                                ]);
                            }
                            oracle_input.extend(holds);

                            let mut game = patterned_game.clone();
                            set_header_i16(&mut game, HEADER_TURN_NATION_OFFSET, nation_on_turn);
                            set_header_i16(&mut game, HEADER_UNIT_COUNT_OFFSET, unit_count);
                            set_header_i16(&mut game, HEADER_TRADE_ROUTE_COUNT_OFFSET, route_count);
                            for (record, unit) in game.units.records.iter_mut().zip(units) {
                                let (owner_and_flags, kind, orders, route_and_stop) = unit;
                                record.0[UNIT_OWNER_AND_FLAGS_OFFSET] = owner_and_flags;
                                record.0[UNIT_KIND_OFFSET] = kind;
                                record.0[UNIT_ORDERS_OFFSET] = orders;
                                record.0[UNIT_ROUTE_AND_STOP_OFFSET] = route_and_stop;
                            }
                            for (unit_type, holds_of_kind) in game.unit_types.iter_mut().zip(holds)
                            {
                                unit_type.0[UNIT_TYPE_HOLDS_OFFSET] = holds_of_kind;
                            }
                            route_remove(&mut game, route);
                            for record in &game.units.records[..ROUTED_UNIT_COUNT] {
                                ported_results.push(record.0[UNIT_ORDERS_OFFSET]);
                                ported_results.push(record.0[UNIT_ROUTE_AND_STOP_OFFSET]);
                            }
                            ported_results.extend(game.routes.iter().flat_map(|route| route.0));
                            extend_with_i16s(
                                &mut ported_results,
                                &[game.header.trade_route_count()],
                            );
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("route_remove", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "route_remove")]
fn a_route_is_not_moved_down_from_past_the_table() {
    const ROUTES_THE_TABLE_HOLDS: i16 = 12;

    let mut game = Game::blank();
    set_header_i16(
        &mut game,
        HEADER_TRADE_ROUTE_COUNT_OFFSET,
        ROUTES_THE_TABLE_HOLDS + 1,
    );
    route_remove(&mut game, ROUTES_THE_TABLE_HOLDS - 1);
}

/// Each set of units, with all, some and none of them counted, either nation on turn and
/// both tables of unit types; on the first route, one between and the last, with no stops,
/// one, the four a route holds and one more than it holds; removing the first stop, those
/// between, the last, one past the last and the one before the first, whose move lands on
/// the route's name and on the count of stops itself.
///
/// Left out: a count of units past the table, and routes whose stops, by the count given or
/// by the count the first move leaves, run past the table of routes, where the original
/// reads and writes outside its tables and the port refuses to.
#[test]
fn kill_dest_matches_the_original() {
    const UNIT_COUNTS: [i16; 3] = [0, 5, 8];
    const ROUTES: [i16; 3] = [0, 3, 11];
    const STOP_COUNTS: [i16; 6] = [0, 1, 2, 3, 4, 5];
    const STOPS: [i16; 7] = [-1, 0, 1, 2, 3, 4, 6];
    const ROUTE_STOP_COUNT_OFFSET: usize = 33;
    const ROUTE_STOPS_OFFSET: usize = 34;
    const ROUTE_STOP_BYTES: usize = 10;
    const LAST_BYTE_OF_FIRST_STOP: usize = ROUTE_STOPS_OFFSET + ROUTE_STOP_BYTES - 1;
    const ROUTE_TABLE_BYTES: usize = 12 * ROUTE_RECORD_BYTES;
    const HOLDS_OF_CARRIERS: [(u8, u8); 7] = [
        (WAGON_TRAIN, 2),
        (CARAVEL, 2),
        (MERCHANTMAN, 4),
        (15, 6),
        (16, 2),
        (FRIGATE, 4),
        (18, 6),
    ];

    let mut only_carriers_hold = [0u8; UNIT_TYPE_COUNT];
    for (kind, holds) in HOLDS_OF_CARRIERS {
        only_carriers_hold[kind as usize] = holds;
    }
    let every_kind_holds = [1u8; UNIT_TYPE_COUNT];

    let mut patterned_game = Game::blank();
    for (index, route) in patterned_game.routes.iter_mut().enumerate() {
        for (offset, byte) in route.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * ROUTE_RECORD_BYTES + offset,
                REMOVED_ROUTE_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for units in ROUTED_UNIT_SETS {
        for holds in [only_carriers_hold, every_kind_holds] {
            for nation_on_turn in [0, 1] {
                for unit_count in UNIT_COUNTS {
                    for route in ROUTES {
                        for stop_count in STOP_COUNTS {
                            for stop in STOPS {
                                let count_after_first_move = if stop < 0 && stop_count > 0 {
                                    patterned_game.routes[route as usize].0[LAST_BYTE_OF_FIRST_STOP]
                                } else {
                                    stop_count as u8
                                };
                                let end_of_stops_read = route as usize * ROUTE_RECORD_BYTES
                                    + ROUTE_STOPS_OFFSET
                                    + usize::from(count_after_first_move) * ROUTE_STOP_BYTES;
                                if end_of_stops_read > ROUTE_TABLE_BYTES {
                                    continue;
                                }
                                extend_with_i16s(
                                    &mut oracle_input,
                                    &[nation_on_turn, unit_count, route, stop_count, stop],
                                );
                                for (owner_and_flags, kind, orders, route_and_stop) in units {
                                    oracle_input.extend([
                                        owner_and_flags,
                                        kind,
                                        orders,
                                        route_and_stop,
                                    ]);
                                }
                                oracle_input.extend(holds);

                                let mut game = patterned_game.clone();
                                set_header_i16(
                                    &mut game,
                                    HEADER_TURN_NATION_OFFSET,
                                    nation_on_turn,
                                );
                                set_header_i16(&mut game, HEADER_UNIT_COUNT_OFFSET, unit_count);
                                for (record, unit) in game.units.records.iter_mut().zip(units) {
                                    let (owner_and_flags, kind, orders, route_and_stop) = unit;
                                    record.0[UNIT_OWNER_AND_FLAGS_OFFSET] = owner_and_flags;
                                    record.0[UNIT_KIND_OFFSET] = kind;
                                    record.0[UNIT_ORDERS_OFFSET] = orders;
                                    record.0[UNIT_ROUTE_AND_STOP_OFFSET] = route_and_stop;
                                }
                                for (unit_type, holds_of_kind) in
                                    game.unit_types.iter_mut().zip(holds)
                                {
                                    unit_type.0[UNIT_TYPE_HOLDS_OFFSET] = holds_of_kind;
                                }
                                set_dest(&mut game, route);
                                game.routes[route as usize].0[ROUTE_STOP_COUNT_OFFSET] =
                                    stop_count as u8;
                                kill_dest(&mut game, stop);
                                for record in &game.units.records[..ROUTED_UNIT_COUNT] {
                                    ported_results.push(record.0[UNIT_ROUTE_AND_STOP_OFFSET]);
                                }
                                ported_results.extend(game.routes.iter().flat_map(|route| route.0));
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("kill_dest", &oracle_input, &ported_results);
}

/// The first route, one between and the last; each stop a route holds, the one before the
/// first and the one after the last; a stop in Europe under each nation on turn, and stops
/// at the first colony, the last, and colonies whose names differ in each letter.
///
/// Left out: a stop that names no colony of the table and a nation on turn that is no
/// European power, where the original reads past its tables and the port refuses to; a test
/// below shows the refusal.
#[test]
fn dest_name_matches_the_original() {
    const ROUTES: [i16; 3] = [0, 5, 11];
    const STOPS: [i16; 6] = [-1, 0, 1, 2, 3, 4];
    const EUROPE: i16 = 0x3e7;
    const COLONIES: [i16; 6] = [EUROPE, 0, 1, 26, 30, 47];
    const NATION_NAMES: [i16; 4] = [3, 0, 7, 5];
    const NATION_TEXT_COUNT: i16 = 8;
    const NAME_LETTER_COUNT: usize = 26;
    const NAME_ANSWER_BYTES: usize = 8;
    const NAMED_COLONY_PATTERN_SALT: usize = 61;
    const COLONY_RECORD_BYTES: usize = 202;
    const COLONY_NAME_OFFSET: usize = 2;
    const ROUTE_STOPS_OFFSET: i32 = 34;
    const ROUTE_STOP_BYTES: i32 = 10;
    const ROUTES_THE_TABLE_HOLDS: i32 = 12;

    let mut patterned_game = Game::blank();
    for (index, route) in patterned_game.routes.iter_mut().enumerate() {
        for (offset, byte) in route.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * ROUTE_RECORD_BYTES + offset,
                REMOVED_ROUTE_PATTERN_SALT,
            );
        }
    }
    for (index, colony) in patterned_game.colonies.iter_mut().enumerate() {
        for (offset, byte) in colony.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * COLONY_RECORD_BYTES + offset,
                NAMED_COLONY_PATTERN_SALT,
            );
        }
        colony.0[COLONY_NAME_OFFSET..COLONY_NAME_OFFSET + 3].copy_from_slice(&[
            b'A' + (index % NAME_LETTER_COUNT) as u8,
            b'a' + (index / NAME_LETTER_COUNT) as u8,
            0,
        ]);
    }
    let nation_texts = (0..NATION_TEXT_COUNT as u8)
        .flat_map(|number| [b'N', b'0' + number, 0])
        .collect();
    patterned_game.text_pool.heap = Heap::locked_over(nation_texts);
    patterned_game.text_pool.count = NATION_TEXT_COUNT;
    patterned_game.data_words.home_ports = NATION_NAMES;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for route in ROUTES {
        for stop in STOPS {
            let stop_position = i32::from(route) * ROUTE_RECORD_BYTES as i32
                + ROUTE_STOPS_OFFSET
                + i32::from(stop) * ROUTE_STOP_BYTES;
            if stop_position + 2 > ROUTES_THE_TABLE_HOLDS * ROUTE_RECORD_BYTES as i32 {
                continue;
            }
            for colony in COLONIES {
                for nation_on_turn in 0..4 {
                    extend_with_i16s(&mut oracle_input, &[route, stop, colony, nation_on_turn]);
                    extend_with_i16s(&mut oracle_input, &NATION_NAMES);
                    let mut game = patterned_game.clone();
                    let record = stop_position as usize / ROUTE_RECORD_BYTES;
                    let offset = stop_position as usize % ROUTE_RECORD_BYTES;
                    game.routes[record].0[offset..offset + 2]
                        .copy_from_slice(&colony.to_le_bytes());
                    set_header_i16(&mut game, HEADER_TURN_NATION_OFFSET, nation_on_turn);
                    set_dest(&mut game, route);
                    let mut answer = [0u8; NAME_ANSWER_BYTES];
                    let name = dest_name(&game, stop);
                    answer[..name.len()].copy_from_slice(name);
                    ported_results.extend(answer);
                }
            }
        }
    }
    assert_matches_original("dest_name", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "dest_name reads the name of colony 48, and the table holds 48")]
fn a_stop_at_a_colony_past_the_table_has_no_name() {
    const FIRST_STOP_OFFSET: usize = 34;

    let mut game = Game::blank();
    game.routes[0].0[FIRST_STOP_OFFSET] = 48;
    dest_name(&game, 0);
}
