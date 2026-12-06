//! The routines about European market prices, what a colony has built or is building, its
//! colonists' progress and rebel feeling, its fields, and a European power's wish for another
//! colony give the same results as the original ones.

use colonization_rules::building::Building;
use colonization_rules::colony::Colony;
use colonization_rules::colony_facts::BUILDING_COUNT;
use colonization_rules::colony_fields::{field_index, ColonyFieldOffsets, FIELD_OFFSET_ENTRIES};
use colonization_rules::colony_people::{colony_rebel, get_progress, set_progress};
use colonization_rules::colony_production::{
    base_building, building_of_job, colony_has_building, get_production_cost,
    JOB_WITH_BUILDING_COUNT,
};
use colonization_rules::europe_prices::{europe_ask_price, europe_bid_price};
use colonization_rules::expansion::{build_another_colony, LeaderTraits, NationCensus};
use colonization_rules::game::Game;
use colonization_rules::nation::Nation;
use colonization_rules::record::{field_position, table_byte_mut, Record};
use colonization_rules::unit_type::UnitType;
use original_check::{assert_matches_original, pattern_byte, NATION_PATTERN_SALT};

const COLONY_NATION_OFFSET: usize = 26;
const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_BELLS_OFFSET: usize = 194;
const COLONY_BELLS_NEEDED_OFFSET: usize = 198;
const NATION_FATHER_BYTE_ASKED_ABOUT_OFFSET: usize = 9;
const NATION_PRICES_OFFSET: usize = 76;
const GOODS_SPREAD_OFFSET: usize = 4;
const BUILDING_LEVEL_BELOW_OFFSET: usize = 3;
const BUILDING_TOOLS_OFFSET: usize = 7;
const BUILDING_HAMMERS_OFFSET: usize = 10;
const UNIT_TYPE_HAMMERS_OFFSET: usize = 9;
const UNIT_TYPE_TOOLS_OFFSET: usize = 10;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;
const LEADER_SECOND_TRAIT_OFFSET: usize = 1;

/// These match `oracle/groups/colony_economy.c`.
const COLONY_PATTERN_SALT: usize = 149;
const BUILDING_PATTERN_SALT: usize = 67;
const GOODS_PATTERN_SALT: usize = 29;
const UNIT_TYPE_PATTERN_SALT: usize = 149;
/// How many colony records a `set_progress` case fills and reports.
const REPORTED_COLONY_COUNT: usize = 4;

const EVERY_BYTE: std::ops::RangeInclusive<i16> = 0..=255;
const EVERY_I16: std::ops::RangeInclusive<i16> = i16::MIN..=i16::MAX;
const EUROPEAN_NATIONS: std::ops::Range<i16> = 0..4;
const REAL_GOODS: std::ops::Range<i16> = 0..16;
/// Bytes on both sides of every sign change and at both ends.
const TELLING_BYTES: [i16; 6] = [0x00, 0x01, 0x02, 0x7f, 0x80, 0xff];

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn fill_with_pattern<R: Record + AsMut<[u8]>>(table: &mut [R], salt: usize) {
    for (record_index, record) in table.iter_mut().enumerate() {
        for (offset, byte) in record.as_mut().iter_mut().enumerate() {
            *byte = pattern_byte(record_index * R::BYTE_COUNT + offset, salt);
        }
    }
}

/// Numbers that look arbitrary and are the same on every run.
struct RepeatableNumbers(u32);

impl RepeatableNumbers {
    fn next_below(&mut self, limit: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % limit
    }
}

fn game_with_market_patterns() -> Game {
    let mut game = Game::blank();
    fill_with_pattern(&mut game.nations, NATION_PATTERN_SALT);
    fill_with_pattern(&mut game.goods, GOODS_PATTERN_SALT);
    game
}

/// Runs `price_of` with one byte of the nation table replaced, as the oracle's runner does.
fn price_with_price_byte(
    game: &mut Game,
    nation: i16,
    goods: i16,
    price_byte: i16,
    price_of: fn(&Game, i16) -> i16,
) -> i16 {
    let position = field_position::<Nation>(nation, NATION_PRICES_OFFSET) + i32::from(goods);
    let pattern_price = *table_byte_mut(&mut game.nations, position, "the test");
    *table_byte_mut(&mut game.nations, position, "the test") = price_byte as u8;
    game.current.nation = nation;
    let price = price_of(game, goods);
    *table_byte_mut(&mut game.nations, position, "the test") = pattern_price;
    price
}

/// Every price byte for every goods of every European power, and for the second power every
/// goods number that reads a byte of the nation table. Left out: goods numbers and powers
/// that read outside the nation table, which the port refuses. No result leaves 16 bits.
#[test]
fn europe_bid_price_matches_the_original() {
    /// With the second power current, the goods numbers from the first byte of the nation
    /// table to its last.
    const GOODS_REACHING_THE_NATION_TABLE: std::ops::Range<i16> = -392..872;

    let mut cases = Vec::new();
    for nation in EUROPEAN_NATIONS {
        for goods in REAL_GOODS {
            for price_byte in EVERY_BYTE {
                cases.push([nation, goods, price_byte]);
            }
        }
    }
    for goods in GOODS_REACHING_THE_NATION_TABLE {
        for price_byte in TELLING_BYTES {
            cases.push([1, goods, price_byte]);
        }
    }

    let mut game = game_with_market_patterns();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for [nation, goods, price_byte] in cases {
        extend_with_i16s(&mut oracle_input, &[nation, goods, price_byte]);
        let price = price_with_price_byte(&mut game, nation, goods, price_byte, europe_bid_price);
        extend_with_i16s(&mut ported_results, &[price]);
    }
    assert_matches_original("europe_bid_price", &oracle_input, &ported_results);
}

/// Every price byte with every spread byte for one goods of one power, and telling bytes of
/// both for every goods of every European power. Left out: goods numbers that are not goods,
/// which read outside the goods table, and powers outside the nation table; the port refuses
/// both. No result leaves 16 bits.
#[test]
fn europe_ask_price_matches_the_original() {
    let mut cases = Vec::new();
    for price_byte in EVERY_BYTE {
        for spread_byte in EVERY_BYTE {
            cases.push([2, 5, price_byte, spread_byte]);
        }
    }
    for nation in EUROPEAN_NATIONS {
        for goods in REAL_GOODS {
            for price_byte in TELLING_BYTES {
                for spread_byte in TELLING_BYTES {
                    cases.push([nation, goods, price_byte, spread_byte]);
                }
            }
        }
    }

    let mut game = game_with_market_patterns();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for [nation, goods, price_byte, spread_byte] in cases {
        extend_with_i16s(&mut oracle_input, &[nation, goods, price_byte, spread_byte]);

        let pattern_spread = game.goods[goods as usize].0[GOODS_SPREAD_OFFSET];
        game.goods[goods as usize].0[GOODS_SPREAD_OFFSET] = spread_byte as u8;
        let price = price_with_price_byte(&mut game, nation, goods, price_byte, europe_ask_price);
        game.goods[goods as usize].0[GOODS_SPREAD_OFFSET] = pattern_spread;
        extend_with_i16s(&mut ported_results, &[price]);
    }
    assert_matches_original("europe_ask_price", &oracle_input, &ported_results);
}

struct ColonyRebelCase {
    colony_record: usize,
    bells: i32,
    bells_needed: i32,
    owner: u8,
    father_byte: u8,
}

const REBEL_PERCENT_FROM_THE_FATHER: i32 = 20;

/// Whether the 1995 program and the oracle agree on a case: the bells times 100 must fit 32
/// bits (past that the oracle's C is undefined), and the percentage, with the father's 20
/// added, must fit the 16 bits the 1995 program keeps of it.
fn is_rebel_case_the_same_at_both_widths(bells: i32, bells_needed: i32) -> bool {
    let Some(bells_in_percent) = bells.checked_mul(100) else {
        return false;
    };
    if bells_needed <= 0 {
        return true;
    }
    let percent = bells_in_percent / bells_needed;
    let sixteen_bits = i32::from(i16::MIN)..=i32::from(i16::MAX) - REBEL_PERCENT_FROM_THE_FATHER;
    sixteen_bits.contains(&percent)
}

fn colony_rebel_cases() -> Vec<ColonyRebelCase> {
    const COLONY_RECORDS: [usize; 3] = [0, 5, 47];
    const BELLS: [i32; 16] = [
        0,
        1,
        -1,
        50,
        99,
        100,
        101,
        327,
        328,
        1000,
        -1000,
        32767,
        65536,
        1_000_000,
        21_474_836,
        -21_474_836,
    ];
    const BELLS_NEEDED: [i32; 12] = [0, -1, i32::MIN, 1, 2, 3, 7, 100, 101, 1000, 65536, i32::MAX];
    /// The four European powers, the first native nation and the highest number a byte holds.
    const OWNERS: [u8; 6] = [0, 1, 2, 3, 4, 255];
    /// The father's bit alone, everything but it, nothing and everything.
    const FATHER_BYTES: [u8; 4] = [0x04, 0xfb, 0x00, 0xff];
    /// With 100 bells needed the percentage is the bells: every percentage that fits 16 bits
    /// once the father's 20 is added.
    const EVERY_PERCENT: std::ops::RangeInclusive<i32> = -32768..=32747;

    let mut cases = Vec::new();
    for colony_record in COLONY_RECORDS {
        for bells in BELLS {
            for bells_needed in BELLS_NEEDED {
                for owner in OWNERS {
                    for father_byte in FATHER_BYTES {
                        cases.push(ColonyRebelCase {
                            colony_record,
                            bells,
                            bells_needed,
                            owner,
                            father_byte,
                        });
                    }
                }
            }
        }
    }
    for bells in EVERY_PERCENT {
        for father_byte in [0x00, 0x04] {
            cases.push(ColonyRebelCase {
                colony_record: 1,
                bells,
                bells_needed: 100,
                owner: 3,
                father_byte,
            });
        }
    }
    cases.retain(|case| is_rebel_case_the_same_at_both_widths(case.bells, case.bells_needed));
    cases
}

/// Left out, as `is_rebel_case_the_same_at_both_widths` says: bells whose hundredfold leaves
/// 32 bits, and percentages that leave 16 bits. The port wraps the first at 32 bits and cuts
/// the second to 16, as the 1995 program does; this comparison cannot show either.
#[test]
fn colony_rebel_matches_the_original() {
    let mut game = Game::blank();
    fill_with_pattern(&mut game.nations, NATION_PATTERN_SALT);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in colony_rebel_cases() {
        extend_with_i16s(&mut oracle_input, &[case.colony_record as i16]);
        oracle_input.extend(case.bells.to_le_bytes());
        oracle_input.extend(case.bells_needed.to_le_bytes());
        oracle_input.extend([case.owner, case.father_byte]);

        let colony = &mut game.colonies[case.colony_record].0;
        colony[COLONY_BELLS_OFFSET..COLONY_BELLS_OFFSET + 4]
            .copy_from_slice(&case.bells.to_le_bytes());
        colony[COLONY_BELLS_NEEDED_OFFSET..COLONY_BELLS_NEEDED_OFFSET + 4]
            .copy_from_slice(&case.bells_needed.to_le_bytes());
        colony[COLONY_NATION_OFFSET] = case.owner;
        for nation in &mut game.nations {
            nation.0[NATION_FATHER_BYTE_ASKED_ABOUT_OFFSET] = case.father_byte;
        }
        game.current.colony_record = case.colony_record;
        extend_with_i16s(&mut ported_results, &[colony_rebel(&game)]);
    }
    assert_matches_original("colony_rebel", &oracle_input, &ported_results);
}

/// Every colony with every building and the numbers either side of them, and one colony with
/// every number 16 bits hold; from the second colony none of those reads outside the colony
/// table. Left out: colony numbers outside the table, and building numbers that reach past
/// its end from a later colony; the port refuses both.
#[test]
fn colony_has_building_matches_the_original() {
    const COLONIES: std::ops::Range<i16> = 0..48;
    const BUILDINGS_AND_NEIGHBOURS: std::ops::RangeInclusive<i16> = -9..=63;

    let mut game = Game::blank();
    fill_with_pattern(&mut game.colonies, COLONY_PATTERN_SALT);
    let mut cases = Vec::new();
    for colony in COLONIES {
        for building in BUILDINGS_AND_NEIGHBOURS {
            cases.push([colony, building]);
        }
    }
    for building in EVERY_I16 {
        cases.push([1, building]);
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for [colony, building] in cases {
        extend_with_i16s(&mut oracle_input, &[colony, building]);
        let result = colony_has_building(&game.colonies, colony, building);
        extend_with_i16s(&mut ported_results, &[result]);
    }
    assert_matches_original("colony_has_building", &oracle_input, &ported_results);
}

/// Level-below bytes in which every building either is the first of its family or stands
/// above a building with a lower number, so that no walk goes round in a circle.
fn levels_below_without_circles(numbers: &mut RepeatableNumbers) -> Vec<u8> {
    const FIRST_OF_FAMILY_BYTES: [i8; 4] = [-1, -2, -77, -128];
    const ONE_IN_THIS_MANY_STARTS_A_FAMILY: u32 = 3;

    (0..BUILDING_COUNT as u32)
        .map(|building| {
            let starts_a_family =
                building == 0 || numbers.next_below(ONE_IN_THIS_MANY_STARTS_A_FAMILY) == 0;
            if starts_a_family {
                FIRST_OF_FAMILY_BYTES[numbers.next_below(4) as usize] as u8
            } else {
                numbers.next_below(building) as u8
            }
        })
        .collect()
}

/// Forty layouts of families, each asked about every building and a spread of negative
/// numbers. Left out: numbers past the buildings and levels below that name one, which read
/// outside the building table and which the port refuses; and levels below that lead round in
/// a circle, where the original never returns and the port stops.
#[test]
fn base_building_matches_the_original() {
    const FAMILY_LAYOUTS: usize = 40;
    const NEGATIVE_NUMBERS: [i16; 6] = [-1, -2, -42, -128, -129, i16::MIN];

    let mut numbers = RepeatableNumbers(1995);
    let mut game = Game::blank();
    fill_with_pattern(&mut game.buildings, BUILDING_PATTERN_SALT);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..FAMILY_LAYOUTS {
        let levels_below = levels_below_without_circles(&mut numbers);
        for (building, level_below) in game.buildings.iter_mut().zip(&levels_below) {
            building.0[BUILDING_LEVEL_BELOW_OFFSET] = *level_below;
        }
        for asked_for in (0..BUILDING_COUNT).chain(NEGATIVE_NUMBERS) {
            oracle_input.extend(&levels_below);
            extend_with_i16s(&mut oracle_input, &[asked_for]);
            let first_of_family = base_building(&game.buildings, asked_for);
            extend_with_i16s(&mut ported_results, &[first_of_family]);
        }
    }
    assert_matches_original("base_building", &oracle_input, &ported_results);
}

/// Every job that has a building with every byte its table entry can hold, and every number
/// past those jobs. Left out: negative jobs, which read before the table and which the port
/// refuses.
#[test]
fn building_of_job_matches_the_original() {
    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for job in 0..JOB_WITH_BUILDING_COUNT {
        for table_entry in EVERY_BYTE {
            extend_with_i16s(&mut oracle_input, &[job, table_entry]);
            game.building_of_job[job as usize] = table_entry as u8;
            let building = building_of_job(&game.building_of_job, job);
            extend_with_i16s(&mut ported_results, &[building]);
        }
    }
    for job in JOB_WITH_BUILDING_COUNT..=i16::MAX {
        extend_with_i16s(&mut oracle_input, &[job, 0]);
        let building = building_of_job(&game.building_of_job, job);
        extend_with_i16s(&mut ported_results, &[building]);
    }
    assert_matches_original("building_of_job", &oracle_input, &ported_results);
}

#[derive(Clone, Copy)]
struct WishCase {
    nation: i16,
    colonies_on_the_map: i16,
    population: u8,
    colony_count: u8,
    colonies_with_room: u8,
    leader_trait: i8,
    cargo_capacity: u8,
    average_colony_size: i16,
}

/// Matches `oracle/groups/colony_economy.c`: what every other power's figures hold.
const OTHER_NATIONS_BYTE: u8 = 0x55;
const OTHER_NATIONS_WORD: i16 = 0x5555;

/// The leader traits the game is likely to hold and their neighbours, with every figure the
/// routine tells apart. The largest cut for small colonies here is 255 colonies times 117,
/// which fits 16 bits.
fn everyday_wish_cases() -> Vec<WishCase> {
    const COLONIES_ON_THE_MAP: [i16; 6] = [-1, 0, 47, 48, 49, i16::MAX];
    const POPULATIONS: [u8; 5] = [0, 1, 5, 40, 255];
    const COLONY_COUNTS: [u8; 5] = [0, 1, 2, 10, 255];
    const COLONIES_WITH_ROOM: [u8; 3] = [0, 1, 0x80];
    const LEADER_TRAITS: [i8; 7] = [-3, -1, 0, 1, 2, 3, 5];
    const CARGO_CAPACITIES: [u8; 6] = [0, 1, 2, 7, 60, 255];
    const AVERAGE_COLONY_SIZES: [i16; 12] = [-100, 0, 1, 3, 4, 6, 7, 8, 10, 16, 17, 400];

    let mut cases = Vec::new();
    for nation in EUROPEAN_NATIONS {
        for colonies_on_the_map in COLONIES_ON_THE_MAP {
            for population in POPULATIONS {
                for colony_count in COLONY_COUNTS {
                    for colonies_with_room in COLONIES_WITH_ROOM {
                        for leader_trait in LEADER_TRAITS {
                            for cargo_capacity in CARGO_CAPACITIES {
                                for average_colony_size in AVERAGE_COLONY_SIZES {
                                    cases.push(WishCase {
                                        nation,
                                        colonies_on_the_map,
                                        population,
                                        colony_count,
                                        colonies_with_room,
                                        leader_trait,
                                        cargo_capacity,
                                        average_colony_size,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    cases
}

/// The leader traits at the ends of a byte, with few enough colonies that the cut for small
/// colonies (at most 10 times 692, or once 32,392) fits 16 bits.
fn extreme_wish_cases() -> Vec<WishCase> {
    const LEADER_TRAITS: [i8; 6] = [-128, -127, -100, 100, 126, 127];
    const POPULATIONS: [u8; 3] = [0, 5, 255];
    const CARGO_CAPACITIES: [u8; 3] = [0, 60, 255];
    const COLONY_COUNTS: [u8; 3] = [0, 1, 10];
    const AVERAGE_COLONY_SIZES: [i16; 9] = [-300, 0, 390, 391, 392, -375, -374, -373, 1000];
    const FURTHEST_AVERAGE_COLONY_SIZES: [i16; 2] = [-32000, i16::MAX];

    let mut cases = Vec::new();
    for leader_trait in LEADER_TRAITS {
        for population in POPULATIONS {
            for cargo_capacity in CARGO_CAPACITIES {
                let case = WishCase {
                    nation: 2,
                    colonies_on_the_map: 0,
                    population,
                    colony_count: 1,
                    colonies_with_room: 1,
                    leader_trait,
                    cargo_capacity,
                    average_colony_size: 0,
                };
                for colony_count in COLONY_COUNTS {
                    for average_colony_size in AVERAGE_COLONY_SIZES {
                        cases.push(WishCase {
                            colony_count,
                            average_colony_size,
                            ..case
                        });
                    }
                }
                for average_colony_size in FURTHEST_AVERAGE_COLONY_SIZES {
                    cases.push(WishCase {
                        average_colony_size,
                        ..case
                    });
                }
            }
        }
    }
    cases
}

fn set_up_wish_case(game: &mut Game, case: &WishCase) {
    let nation = case.nation as usize;
    game.header.0[HEADER_COLONY_COUNT_OFFSET..HEADER_COLONY_COUNT_OFFSET + 2]
        .copy_from_slice(&case.colonies_on_the_map.to_le_bytes());
    game.leader_traits = [LeaderTraits([OTHER_NATIONS_BYTE; 4]); 4];
    game.leader_traits[nation].0[LEADER_SECOND_TRAIT_OFFSET] = case.leader_trait as u8;
    game.nation_census = NationCensus {
        population: [OTHER_NATIONS_BYTE; 4],
        colony_count: [OTHER_NATIONS_BYTE; 4],
        cargo_capacity: [OTHER_NATIONS_BYTE; 4],
        colonies_with_room: [OTHER_NATIONS_BYTE; 4],
        average_colony_size: [OTHER_NATIONS_WORD; 4],
    };
    game.nation_census.population[nation] = case.population;
    game.nation_census.colony_count[nation] = case.colony_count;
    game.nation_census.cargo_capacity[nation] = case.cargo_capacity;
    game.nation_census.colonies_with_room[nation] = case.colonies_with_room;
    game.nation_census.average_colony_size[nation] = case.average_colony_size;
}

/// Left out: a leader trait of 4, which divides by zero (B82); average colony sizes and
/// colony counts whose product leaves 16 bits, where the oracle's 32-bit `int` would not wrap
/// as the 1995 program's does; and nations that are not European powers, which read outside
/// the per-power tables and which the port refuses.
#[test]
fn build_another_colony_matches_the_original() {
    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in everyday_wish_cases()
        .into_iter()
        .chain(extreme_wish_cases())
    {
        extend_with_i16s(&mut oracle_input, &[case.nation, case.colonies_on_the_map]);
        oracle_input.extend([
            case.population,
            case.colony_count,
            case.colonies_with_room,
            case.leader_trait as u8,
            case.cargo_capacity,
            0,
        ]);
        extend_with_i16s(&mut oracle_input, &[case.average_colony_size]);

        set_up_wish_case(&mut game, &case);
        extend_with_i16s(
            &mut ported_results,
            &[build_another_colony(&game, case.nation)],
        );
    }
    assert_matches_original("build_another_colony", &oracle_input, &ported_results);
}

const FIRST_UNIT_ITEM: i16 = BUILDING_COUNT;
const UNIT_ITEM_COUNT: i16 = 7;
const FIRST_BUILDABLE_UNIT_TYPE: usize = 11;
/// Matches `oracle/groups/colony_economy.c`.
const COST_FROM_THE_PATTERN: i16 = 0;
const COST_FROM_THE_CASE: i16 = 1;

struct CostCase {
    item: i16,
    /// The hammers figure and tools byte to give the item's record, or none to leave the
    /// record's pattern.
    cost_to_set: Option<[i16; 2]>,
}

fn production_cost_cases() -> Vec<CostCase> {
    const BUILDING_HAMMERS: [i16; 9] = [0, 1, -1, 39, 52, 255, 256, i16::MAX, i16::MIN];
    /// Hammer bytes either side of the lowest cost a unit can have.
    const LOW_UNIT_HAMMER_BYTES: [i16; 3] = [0, 1, 2];

    let mut cases = Vec::new();
    for item in EVERY_I16 {
        cases.push(CostCase {
            item,
            cost_to_set: None,
        });
    }
    for item in 0..BUILDING_COUNT {
        for hammers in BUILDING_HAMMERS {
            for tools_byte in EVERY_BYTE {
                cases.push(CostCase {
                    item,
                    cost_to_set: Some([hammers, tools_byte]),
                });
            }
        }
    }
    for item in FIRST_UNIT_ITEM..FIRST_UNIT_ITEM + UNIT_ITEM_COUNT {
        for hammers_byte in EVERY_BYTE {
            for tools_byte in TELLING_BYTES {
                cases.push(CostCase {
                    item,
                    cost_to_set: Some([hammers_byte, tools_byte]),
                });
            }
        }
        for hammers_byte in LOW_UNIT_HAMMER_BYTES {
            for tools_byte in EVERY_BYTE {
                cases.push(CostCase {
                    item,
                    cost_to_set: Some([hammers_byte, tools_byte]),
                });
            }
        }
    }
    cases
}

/// Gives the item's record the cost, as the oracle's runner does.
fn set_cost_of_item(game: &mut Game, item: i16, [hammers, tools_byte]: [i16; 2]) {
    if (0..BUILDING_COUNT).contains(&item) {
        let building = &mut game.buildings[item as usize].0;
        building[BUILDING_HAMMERS_OFFSET..BUILDING_HAMMERS_OFFSET + 2]
            .copy_from_slice(&hammers.to_le_bytes());
        building[BUILDING_TOOLS_OFFSET] = tools_byte as u8;
    } else if (FIRST_UNIT_ITEM..FIRST_UNIT_ITEM + UNIT_ITEM_COUNT).contains(&item) {
        let unit_type = (item - FIRST_UNIT_ITEM) as usize + FIRST_BUILDABLE_UNIT_TYPE;
        game.unit_types[unit_type].0[UNIT_TYPE_HAMMERS_OFFSET] = hammers as u8;
        game.unit_types[unit_type].0[UNIT_TYPE_TOOLS_OFFSET] = tools_byte as u8;
    }
}

/// Every item 16 bits can name with the tables' patterns, every building with telling
/// hammers and every tools byte, and every unit with every hammers byte. No result leaves 16
/// bits, so nothing is left out. The oracle always asks for the tools; the original also
/// lets a caller leave them out, which has no counterpart in the port.
#[test]
fn get_production_cost_matches_the_original() {
    let mut game = Game::blank();
    fill_with_pattern(&mut game.buildings, BUILDING_PATTERN_SALT);
    fill_with_pattern(&mut game.unit_types, UNIT_TYPE_PATTERN_SALT);
    let pattern_buildings: [Building; BUILDING_COUNT as usize] = game.buildings;
    let pattern_unit_types: [UnitType; 24] = game.unit_types;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in production_cost_cases() {
        let [hammers, tools_byte] = case.cost_to_set.unwrap_or([0, 0]);
        let cost_source = match case.cost_to_set {
            Some(_) => COST_FROM_THE_CASE,
            None => COST_FROM_THE_PATTERN,
        };
        extend_with_i16s(
            &mut oracle_input,
            &[case.item, cost_source, hammers, tools_byte],
        );

        if let Some(cost) = case.cost_to_set {
            set_cost_of_item(&mut game, case.item, cost);
        }
        let cost = get_production_cost(&game, case.item);
        extend_with_i16s(&mut ported_results, &[cost.hammers, cost.tools]);
        game.buildings = pattern_buildings;
        game.unit_types = pattern_unit_types;
    }
    assert_matches_original("get_production_cost", &oracle_input, &ported_results);
}

/// The first colony, the second and the last with every population byte and every colonist
/// from 64 below the first to past the largest population; one colony with the colonists
/// further below that still read inside the colony table; and every number at or past the
/// largest population. Left out: colonists below the population so far down that they read
/// before the colony table, which the port refuses.
#[test]
fn get_progress_matches_the_original() {
    const COLONY_RECORDS: [i16; 3] = [0, 1, 47];
    const COLONISTS_NEAR_THE_COLONY: std::ops::RangeInclusive<i16> = -64..=130;
    /// From the third colony these read back to the first byte of the colony table.
    const COLONISTS_FAR_BELOW: std::ops::Range<i16> = -1000..-64;
    const POPULATIONS_ABOVE_NEGATIVE_COLONISTS: [i16; 3] = [0x7f, 0x80, 0xff];
    const LARGEST_POPULATION: i16 = 127;

    let mut cases = Vec::new();
    for colony_record in COLONY_RECORDS {
        for population_byte in EVERY_BYTE {
            for colonist in COLONISTS_NEAR_THE_COLONY {
                cases.push([colony_record, population_byte, colonist]);
            }
        }
    }
    for population_byte in POPULATIONS_ABOVE_NEGATIVE_COLONISTS {
        for colonist in COLONISTS_FAR_BELOW {
            cases.push([2, population_byte, colonist]);
        }
    }
    for colonist in LARGEST_POPULATION..=i16::MAX {
        cases.push([0, LARGEST_POPULATION, colonist]);
    }

    let mut game = Game::blank();
    fill_with_pattern(&mut game.colonies, COLONY_PATTERN_SALT);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for [colony_record, population_byte, colonist] in cases {
        extend_with_i16s(
            &mut oracle_input,
            &[colony_record, population_byte, colonist],
        );

        let colony = &mut game.colonies[colony_record as usize].0;
        let pattern_population = colony[COLONY_POPULATION_OFFSET];
        colony[COLONY_POPULATION_OFFSET] = population_byte as u8;
        game.current.colony_record = colony_record as usize;
        extend_with_i16s(&mut ported_results, &[get_progress(&game, colonist)]);
        game.colonies[colony_record as usize].0[COLONY_POPULATION_OFFSET] = pattern_population;
    }
    assert_matches_original("get_progress", &oracle_input, &ported_results);
}

fn set_progress_cases() -> Vec<[i16; 4]> {
    const POPULATION_BYTES: [i16; 9] = [0x80, 0xff, 0, 1, 2, 31, 32, 33, 0x7f];
    /// From the second colony these stay inside the reported records.
    const COLONISTS: std::ops::RangeInclusive<i16> = -40..=130;
    /// Both sides of the cap, negative values (B80), and values whose low byte alone is small.
    const PROGRESS: [i16; 16] = [
        i16::MIN,
        -256,
        -17,
        -16,
        -1,
        0,
        1,
        7,
        14,
        15,
        16,
        17,
        255,
        256,
        4096,
        i16::MAX,
    ];
    const OTHER_COLONY_RECORDS: [i16; 2] = [0, 3];
    const REAL_COLONISTS: std::ops::Range<i16> = 0..32;

    let mut cases = Vec::new();
    for population_byte in POPULATION_BYTES {
        for colonist in COLONISTS {
            for progress in PROGRESS {
                cases.push([1, population_byte, colonist, progress]);
            }
        }
    }
    for colony_record in OTHER_COLONY_RECORDS {
        for colonist in REAL_COLONISTS {
            for progress in 0..=16 {
                cases.push([colony_record, 32, colonist, progress]);
            }
        }
    }
    cases
}

/// Every byte of the first four colony records is compared after each case. Left out:
/// colonists below the population so far down that they change bytes before the colony table,
/// which the port refuses, and colony records past the reported ones.
#[test]
fn set_progress_matches_the_original() {
    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for [colony_record, population_byte, colonist, progress] in set_progress_cases() {
        extend_with_i16s(
            &mut oracle_input,
            &[colony_record, population_byte, colonist, progress],
        );

        let reported_colonies = &mut game.colonies[..REPORTED_COLONY_COUNT];
        fill_with_pattern(reported_colonies, COLONY_PATTERN_SALT);
        game.colonies[colony_record as usize].0[COLONY_POPULATION_OFFSET] = population_byte as u8;
        game.current.colony_record = colony_record as usize;
        set_progress(&mut game, colonist, progress);
        ported_results.extend(
            game.colonies[..REPORTED_COLONY_COUNT]
                .iter()
                .flat_map(Colony::bytes),
        );
    }
    assert_matches_original("set_progress", &oracle_input, &ported_results);
}

/// Field offsets from two either side of the colony, some of them the same square twice.
fn arbitrary_field_offsets(numbers: &mut RepeatableNumbers) -> ColonyFieldOffsets {
    const FURTHEST_OFFSET: i8 = 2;
    const OFFSETS_TO_CHOOSE_FROM: u32 = 5;

    let mut offsets = ColonyFieldOffsets::BLANK;
    for entry in 0..FIELD_OFFSET_ENTRIES {
        offsets.columns[entry] =
            (numbers.next_below(OFFSETS_TO_CHOOSE_FROM) as i8 - FURTHEST_OFFSET) as u8;
        offsets.rows[entry] =
            (numbers.next_below(OFFSETS_TO_CHOOSE_FROM) as i8 - FURTHEST_OFFSET) as u8;
    }
    offsets
}

/// Offsets where only the entry past the twenty fields is the square one right and one down
/// from the colony, to show that entry is never matched.
fn offsets_with_a_square_only_in_the_spare_entry() -> ColonyFieldOffsets {
    let mut offsets = ColonyFieldOffsets::BLANK;
    offsets.columns[FIELD_OFFSET_ENTRIES - 1] = 1;
    offsets.rows[FIELD_OFFSET_ENTRIES - 1] = 1;
    offsets
}

/// Four sets of offsets, each asked about every square near the colony, and one set asked
/// about every column and every row 16 bits hold. Only the low byte of each distance takes
/// part (B81), and that is the same at 16 and 32 bits, so nothing is left out.
#[test]
fn field_index_matches_the_original() {
    const SQUARES_NEAR_THE_COLONY: std::ops::RangeInclusive<i16> = -8..=12;
    /// A row inside the block, one on its edge, and one 256 further on.
    const ROWS_FOR_EVERY_COLUMN: [i16; 3] = [1, 4, 258];
    const COLUMNS_FOR_EVERY_ROW: [i16; 2] = [3, -254];

    let mut numbers = RepeatableNumbers(1995);
    let mut offset_sets = vec![offsets_with_a_square_only_in_the_spare_entry()];
    for _ in 0..3 {
        offset_sets.push(arbitrary_field_offsets(&mut numbers));
    }

    let mut cases = Vec::new();
    for offsets in &offset_sets {
        for column in SQUARES_NEAR_THE_COLONY {
            for row in SQUARES_NEAR_THE_COLONY {
                cases.push((offsets, column, row));
            }
        }
    }
    let swept_offsets = &offset_sets[1];
    for row in ROWS_FOR_EVERY_COLUMN {
        for column in EVERY_I16 {
            cases.push((swept_offsets, column, row));
        }
    }
    for column in COLUMNS_FOR_EVERY_ROW {
        for row in EVERY_I16 {
            cases.push((swept_offsets, column, row));
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (offsets, column, row) in cases {
        oracle_input.extend(offsets.columns);
        oracle_input.extend(offsets.rows);
        extend_with_i16s(&mut oracle_input, &[column, row]);
        extend_with_i16s(&mut ported_results, &[field_index(offsets, column, row)]);
    }
    assert_matches_original("field_index", &oracle_input, &ported_results);
}
