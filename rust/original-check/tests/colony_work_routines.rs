//! The routines about a colony's buildings, what construction costs, how far colonists have
//! been taught, a trade stop's orders and where ships in transit are drawn give the same
//! results as the original ones.

use colonization_rules::colony::COLONY_RECORD_BYTES;
use colonization_rules::colony_facts::{colony_has_building, get_production_cost, reset_colony};
use colonization_rules::game::Game;
use colonization_rules::map::map_check;
use colonization_rules::route::{get_num_orders, set_dest, set_route, StopOrders};
use colonization_rules::teaching::{get_progress, set_progress};
use colonization_rules::transit::get_transit_loc;
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/colony_work.c`.
const PATTERNED_COLONY_COUNT: usize = 4;
const COLONY_WORK_PATTERN_SALT: usize = 71;
const BUILDING_PATTERN_SALT: usize = 73;
const UNIT_TYPE_COST_PATTERN_SALT: usize = 79;
const NOT_SET: i16 = 0x5a5a;

const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_BUILDING_BITS_OFFSET: usize = 132;
const BUILDING_RECORD_BYTES: usize = 12;
const UNIT_TYPE_RECORD_BYTES: usize = 14;
const STOP_ORDER_COUNTS_OFFSET: usize = 2;
const BITS_PER_BYTE: usize = 8;

const EVERY_I16: std::ops::RangeInclusive<i16> = i16::MIN..=i16::MAX;
const EVERY_BYTE: std::ops::RangeInclusive<i16> = 0..=255;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn game_with_patterned_colonies() -> Game {
    let mut game = Game::blank();
    for (colony, record) in game.colonies[..PATTERNED_COLONY_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            let position = colony * COLONY_RECORD_BYTES + offset;
            *byte = pattern_byte(position, COLONY_WORK_PATTERN_SALT);
        }
    }
    game
}

fn patterned_colony_bytes(game: &Game) -> Vec<u8> {
    game.colonies[..PATTERNED_COLONY_COUNT]
        .iter()
        .flat_map(|colony| colony.0)
        .collect()
}

/// Each patterned colony with every building number, in range or not, whose bit lies inside
/// the patterned records, and negative numbers: the routine checks only for a negative one.
///
/// Left out: building numbers whose bit lies past the patterned records.
#[test]
fn colony_has_building_matches_the_original() {
    let game = game_with_patterned_colonies();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony in 0..PATTERNED_COLONY_COUNT {
        let bytes_from_building_bits =
            (PATTERNED_COLONY_COUNT - colony) * COLONY_RECORD_BYTES - COLONY_BUILDING_BITS_OFFSET;
        let buildings_inside = (bytes_from_building_bits * BITS_PER_BYTE) as i16;
        for building in (-3..buildings_inside).chain([i16::MIN]) {
            extend_with_i16s(&mut oracle_input, &[colony as i16, building]);
            let found = colony_has_building(&game, colony as i16, building);
            extend_with_i16s(&mut ported_results, &[found]);
        }
    }
    assert_matches_original("colony_has_building", &oracle_input, &ported_results);
}

fn game_with_patterned_costs() -> Game {
    let mut game = Game::blank();
    for (index, building) in game.buildings.iter_mut().enumerate() {
        for (offset, byte) in building.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * BUILDING_RECORD_BYTES + offset,
                BUILDING_PATTERN_SALT,
            );
        }
    }
    for (index, unit_type) in game.unit_types.iter_mut().enumerate() {
        for (offset, byte) in unit_type.0.iter_mut().enumerate() {
            let position = index * UNIT_TYPE_RECORD_BYTES + offset;
            *byte = pattern_byte(position, UNIT_TYPE_COST_PATTERN_SALT);
        }
    }
    game
}

const UNIT_TYPE_HAMMERS_OFFSET: usize = 9;

fn set_hammers_of_every_unit_type(game: &mut Game, hammers_byte: u8) {
    for unit_type in game.unit_types.iter_mut() {
        unit_type.0[UNIT_TYPE_HAMMERS_OFFSET] = hammers_byte;
    }
}

/// Every 16-bit construction item over patterned cost tables, then every unit that can be
/// built with every hammers byte its kind can hold, which covers the two raised costs: a
/// byte of 0 or 1 gives fewer than 39 hammers, and nothing gives 39 to 51.
///
/// Nothing is left out for width: a unit's hammers are a byte times 32 and tools a byte
/// times ten, both inside 16 bits.
#[test]
fn get_production_cost_matches_the_original() {
    const HAMMERS_BYTE_FOR_EVERY_ITEM: u8 = 3;
    const UNIT_ITEMS: std::ops::RangeInclusive<i16> = 42..=48;

    let every_item = EVERY_I16.map(|item| (item, HAMMERS_BYTE_FOR_EVERY_ITEM));
    let every_unit_cost =
        UNIT_ITEMS.flat_map(|item| EVERY_BYTE.map(move |hammers_byte| (item, hammers_byte as u8)));

    let mut game = game_with_patterned_costs();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (item, hammers_byte) in every_item.chain(every_unit_cost) {
        extend_with_i16s(&mut oracle_input, &[item, i16::from(hammers_byte)]);
        set_hammers_of_every_unit_type(&mut game, hammers_byte);
        let cost = get_production_cost(&game, item);
        extend_with_i16s(
            &mut ported_results,
            &[cost.hammers, cost.tools, cost.hammers],
        );
    }
    assert_matches_original("get_production_cost", &oracle_input, &ported_results);
}

const TAUGHT_COLONY_RECORDS: [usize; 2] = [0, 2];
/// Populations below, at and above the colonist numbers tried, and both signed extremes.
const POPULATIONS: [i16; 7] = [-128, -1, 0, 1, 5, 32, 127];

/// Colonists from well below zero to past the 32 a colony keeps progress for; with each
/// population every one is either inside or outside the colony.
///
/// Nothing is left out: a negative colonist reads earlier bytes of the same patterned
/// record, and nothing here can overflow.
#[test]
fn get_progress_matches_the_original() {
    const COLONISTS: std::ops::RangeInclusive<i16> = -40..=40;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony_record in TAUGHT_COLONY_RECORDS {
        for population in POPULATIONS {
            let mut game = game_with_patterned_colonies();
            game.colonies[colony_record].0[COLONY_POPULATION_OFFSET] = population as u8;
            game.current.colony_record = colony_record;
            for colonist in COLONISTS {
                extend_with_i16s(
                    &mut oracle_input,
                    &[colony_record as i16, population, colonist],
                );
                extend_with_i16s(&mut ported_results, &[get_progress(&game, colonist)]);
            }
        }
    }
    assert_matches_original("get_progress", &oracle_input, &ported_results);
}

/// Even and odd colonists inside and outside the colony, with progress below zero, inside
/// the range, at the cap and far above it.
///
/// Nothing is left out for width: only the low byte of the shifted progress is stored, and
/// it is the same at 16 and at 32 bits.
#[test]
fn set_progress_matches_the_original() {
    const COLONISTS: std::ops::RangeInclusive<i16> = -4..=34;
    const PROGRESSES: [i16; 12] = [i16::MIN, -17, -16, -1, 0, 1, 7, 14, 15, 16, 255, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony_record in TAUGHT_COLONY_RECORDS {
        for population in POPULATIONS {
            for colonist in COLONISTS {
                for progress in PROGRESSES {
                    extend_with_i16s(
                        &mut oracle_input,
                        &[colony_record as i16, population, colonist, progress],
                    );
                    let mut game = game_with_patterned_colonies();
                    game.colonies[colony_record].0[COLONY_POPULATION_OFFSET] = population as u8;
                    game.current.colony_record = colony_record;
                    set_progress(&mut game, colonist, progress);
                    ported_results.extend(patterned_colony_bytes(&game));
                }
            }
        }
    }
    assert_matches_original("set_progress", &oracle_input, &ported_results);
}

/// Every stop of every route with every byte its order counts can hold, asked for each list
/// with arguments that are zero and that are not.
#[test]
fn get_num_orders_matches_the_original() {
    const ROUTE_COUNT: i16 = 12;
    const STOPS_PER_ROUTE: i16 = 4;
    const ARGUMENTS: [i16; 4] = [0, 1, -1, 256];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for route in 0..ROUTE_COUNT {
        for stop in 0..STOPS_PER_ROUTE {
            let mut game = Game::blank();
            set_dest(&mut game, route);
            set_route(&mut game, stop);
            let counts_position =
                usize::from(game.current.route_stop_position) + STOP_ORDER_COUNTS_OFFSET;
            let route_record_bytes = game.routes[0].0.len();
            for counts_byte in EVERY_BYTE {
                game.routes[counts_position / route_record_bytes].0
                    [counts_position % route_record_bytes] = counts_byte as u8;
                for argument in ARGUMENTS {
                    extend_with_i16s(&mut oracle_input, &[route, stop, counts_byte, argument]);
                    let orders = if argument != 0 {
                        StopOrders::HighHalf
                    } else {
                        StopOrders::LowHalf
                    };
                    extend_with_i16s(&mut ported_results, &[get_num_orders(&game, orders)]);
                }
            }
        }
    }
    assert_matches_original("get_num_orders", &oracle_input, &ported_results);
}

#[test]
fn map_check_matches_the_original() {
    let unused_case_bytes = [0u8; 3];
    let mut ported_results = Vec::new();
    for _ in unused_case_bytes {
        extend_with_i16s(&mut ported_results, &[map_check()]);
    }
    assert_matches_original("map_check", &unused_case_bytes, &ported_results);
}

/// `reset_colony` takes nothing and changes nothing, so the comparison can only show that
/// both return: each side answers a case's one byte after its call.
#[test]
fn reset_colony_matches_the_original() {
    let markers = [0x5a, 0xa5];
    let mut ported_results = Vec::new();
    for marker in markers {
        reset_colony();
        ported_results.push(marker);
    }
    assert_matches_original("reset_colony", &markers, &ported_results);
}

/// Ship numbers through all four tiers and below zero, with lanes, quarter-size counts and
/// gaps of each sign.
///
/// Nothing is left out for width: with these values every product and sum stays far inside
/// 16 bits.
#[test]
fn get_transit_loc_matches_the_original() {
    const SHIP_NUMBERS: std::ops::RangeInclusive<i16> = -3..=24;
    const LANE_STARTS: [i16; 4] = [0, 7, 100, -20];
    const QUARTER_SIZE_SHIP_COUNTS: [i16; 5] = [-1, 0, 1, 5, 12];
    const FULL_SIZE_GAPS: [i16; 4] = [0, 3, -2, 40];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for ship_number in SHIP_NUMBERS {
        for lane_start in LANE_STARTS {
            for quarter_size_ship_count in QUARTER_SIZE_SHIP_COUNTS {
                for full_size_gap in FULL_SIZE_GAPS {
                    extend_with_i16s(
                        &mut oracle_input,
                        &[
                            ship_number,
                            lane_start,
                            quarter_size_ship_count,
                            full_size_gap,
                        ],
                    );
                    let location = get_transit_loc(
                        ship_number,
                        lane_start,
                        quarter_size_ship_count,
                        full_size_gap,
                    );
                    extend_with_i16s(
                        &mut ported_results,
                        &[
                            location.tier,
                            location.x,
                            location.sprite.unwrap_or(NOT_SET),
                            location.width,
                            location.size,
                        ],
                    );
                }
            }
        }
    }
    assert_matches_original("get_transit_loc", &oracle_input, &ported_results);
}
