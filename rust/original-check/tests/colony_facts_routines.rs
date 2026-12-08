//! The routines about a colony's storage and buildings, a nation's gold, terrain kinds and
//! trade routes give the same results as the original ones.

use colonization_rules::cash_flow::ask_for_cargo;
use colonization_rules::colony::Colony;
use colonization_rules::colony_facts::{
    colony_rebel, get_production_class, get_production_name, get_warehouse, job_of_building,
    set_building, BUILDING_COUNT,
};
use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::record::Record;
use colonization_rules::route::{get_unit_route, set_dest, set_route};
use colonization_rules::terrain::terrain_fix_2;
use colonization_rules::treasury::check_gold;
use original_check::{assert_matches_original, pattern_byte, NATION_PATTERN_SALT};

const COLONY_WANTED_GOODS_OFFSET: usize = 141;
const COLONY_WAREHOUSE_LEVEL_OFFSET: usize = 149;
const COLONY_STOCK_OFFSET: usize = 154;
const COLONY_NATION_OFFSET: usize = 26;
const COLONY_BELLS_OFFSET: usize = 194;
const COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET: usize = 198;
const NATION_GOLD_OFFSET: usize = 42;
/// The byte of a nation record, and the bit in it, that say the nation has Simon Bolivar.
const NATION_BOLIVAR_OFFSET: usize = 9;
const NATION_BOLIVAR_BIT: u8 = 0x04;
const UNIT_ROUTE_OFFSET: usize = 23;

/// Matches `oracle/groups/colony_facts.c`.
const COLONY_PATTERN_SALT: usize = 149;
/// How many colony records a `set_building` case fills and reports.
const REPORTED_COLONY_COUNT: usize = 4;

const EVERY_BYTE: std::ops::RangeInclusive<i16> = 0..=255;
const EVERY_I16: std::ops::RangeInclusive<i16> = i16::MIN..=i16::MAX;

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

#[test]
fn get_warehouse_matches_the_original() {
    /// The first colony record, a middle one and the last. Every level a byte can hold is
    /// tried, and the largest result, 25,600, fits 16 bits, so nothing is left out.
    const COLONY_RECORDS: [usize; 3] = [0, 5, 47];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony_record in COLONY_RECORDS {
        for warehouse_level in EVERY_BYTE {
            extend_with_i16s(&mut oracle_input, &[colony_record as i16, warehouse_level]);

            let mut game = Game::blank();
            game.colonies[colony_record].0[COLONY_WAREHOUSE_LEVEL_OFFSET] = warehouse_level as u8;
            game.current.colony_record = colony_record;
            extend_with_i16s(&mut ported_results, &[get_warehouse(&game)]);
        }
    }
    assert_matches_original("get_warehouse", &oracle_input, &ported_results);
}

#[test]
fn check_gold_matches_the_original() {
    /// Amounts that differ in each of their four bytes, and both ends of the range.
    const GOLD_AMOUNTS: [i32; 9] = [
        0,
        1,
        -1,
        0xffff,
        0x1_0000,
        0x1234_5678,
        -0x1234_5678,
        i32::MAX,
        i32::MIN,
    ];
    /// The four European powers. Other numbers are left out: they read outside the nation
    /// table, which the port refuses.
    const EUROPEAN_NATIONS: std::ops::Range<i16> = 0..4;

    let mut game = Game::blank();
    fill_with_pattern(&mut game.nations, NATION_PATTERN_SALT);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in EUROPEAN_NATIONS {
        for gold in GOLD_AMOUNTS {
            extend_with_i16s(&mut oracle_input, &[nation]);
            oracle_input.extend(gold.to_le_bytes());

            let gold_bytes = NATION_GOLD_OFFSET..NATION_GOLD_OFFSET + 4;
            game.nations[nation as usize].0[gold_bytes].copy_from_slice(&gold.to_le_bytes());
            ported_results.extend(check_gold(&game.nations, nation).to_le_bytes());
        }
    }
    assert_matches_original("check_gold", &oracle_input, &ported_results);
}

/// Every item a 16-bit number can name. The oracle always asks for the index; the original
/// also lets a caller leave it out, which has no counterpart in the port.
#[test]
fn get_production_class_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for item in EVERY_I16 {
        extend_with_i16s(&mut oracle_input, &[item]);
        let production = get_production_class(item);
        extend_with_i16s(
            &mut ported_results,
            &[production.class as i16, production.index],
        );
    }
    assert_matches_original("get_production_class", &oracle_input, &ported_results);
}

struct SetBuildingCase {
    colony_record: usize,
    building: i16,
    /// The original's second argument: zero for "not built", anything else for "built".
    built_argument: i16,
}

fn set_building_cases() -> Vec<SetBuildingCase> {
    /// With the second colony current, every building number that changes a byte of the
    /// reported records: from the first byte of the first record to the last byte of the
    /// fourth. Numbers outside this are left out: they change colony records the oracle
    /// does not report, or bytes outside the colony table, which the port refuses.
    const BUILDINGS_REACHING_REPORTED_RECORDS: std::ops::Range<i16> = -2672..3792;
    const REAL_BUILDINGS: std::ops::Range<i16> = 0..BUILDING_COUNT;
    /// "Built" as callers might pass it, one with a zero low byte.
    const OTHER_BUILT_ARGUMENTS: [i16; 3] = [-1, 0x0100, i16::MAX];

    let mut cases = Vec::new();
    for building in BUILDINGS_REACHING_REPORTED_RECORDS {
        for built_argument in [0, 1] {
            cases.push(SetBuildingCase {
                colony_record: 1,
                building,
                built_argument,
            });
        }
    }
    for colony_record in [0, 3] {
        for building in REAL_BUILDINGS {
            for built_argument in [0, 1] {
                cases.push(SetBuildingCase {
                    colony_record,
                    building,
                    built_argument,
                });
            }
        }
    }
    for building in REAL_BUILDINGS {
        for built_argument in OTHER_BUILT_ARGUMENTS {
            cases.push(SetBuildingCase {
                colony_record: 2,
                building,
                built_argument,
            });
        }
    }
    cases
}

#[test]
fn set_building_matches_the_original() {
    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in set_building_cases() {
        extend_with_i16s(
            &mut oracle_input,
            &[
                case.colony_record as i16,
                case.building,
                case.built_argument,
            ],
        );

        let reported_colonies = &mut game.colonies[..REPORTED_COLONY_COUNT];
        fill_with_pattern(reported_colonies, COLONY_PATTERN_SALT);
        game.current.colony_record = case.colony_record;
        set_building(&mut game, case.building, case.built_argument != 0);
        ported_results.extend(
            game.colonies[..REPORTED_COLONY_COUNT]
                .iter()
                .flat_map(Colony::bytes),
        );
    }
    assert_matches_original("set_building", &oracle_input, &ported_results);
}

/// Every building with every byte its table entry can hold. Numbers that are not buildings
/// are left out: they read outside the table, which the port refuses.
#[test]
fn job_of_building_matches_the_original() {
    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for building in 0..BUILDING_COUNT {
        for table_entry in EVERY_BYTE {
            extend_with_i16s(&mut oracle_input, &[building, table_entry]);
            game.job_of_building[building as usize] = table_entry as u8;
            let job = job_of_building(&game.job_of_building, building);
            extend_with_i16s(&mut ported_results, &[job]);
        }
    }
    assert_matches_original("job_of_building", &oracle_input, &ported_results);
}

#[test]
fn terrain_fix_2_matches_the_original() {
    /// The modes the routine tells apart, their neighbours, and one whose low byte alone
    /// matches a mode. Every terrain argument is tried with each.
    const MAP_MODES: [i16; 9] = [-1, 0, 1, 2, 3, 4, 0x0102, 0x0203, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_mode in MAP_MODES {
        for terrain in EVERY_I16 {
            extend_with_i16s(&mut oracle_input, &[map_mode, terrain]);
            ported_results.push(terrain_fix_2(map_mode, terrain) as u8);
        }
    }
    assert_matches_original("terrain_fix_2", &oracle_input, &ported_results);
}

fn current_route(game: &Game) -> [i16; 2] {
    [
        game.current.route,
        game.current.route_record_position as i16,
    ]
}

fn current_stop(game: &Game) -> [i16; 2] {
    [
        game.current.route_stop,
        game.current.route_stop_position as i16,
    ]
}

/// Every route number. The oracle works with 32-bit positions and reports their low 16 bits;
/// adding and multiplying give the same low 16 bits at either width, so no number is left
/// out. What the comparison cannot show is that the 1995 program keeps only those 16 bits.
#[test]
fn set_dest_matches_the_original() {
    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for route in EVERY_I16 {
        extend_with_i16s(&mut oracle_input, &[route]);
        set_dest(&mut game, route);
        extend_with_i16s(&mut ported_results, &current_route(&game));
    }
    assert_matches_original("set_dest", &oracle_input, &ported_results);
}

/// Every stop number, for routes at both ends of the table and outside it; positions are
/// compared as in `set_dest_matches_the_original`. A second route is made current after the
/// stop, to show the stop stays in the first.
#[test]
fn set_route_matches_the_original() {
    const FIRST_ROUTES: [i16; 6] = [0, 1, 11, 12, -1, i16::MIN];
    const SECOND_ROUTES: [i16; 2] = [0, 7];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first_route in FIRST_ROUTES {
        for second_route in SECOND_ROUTES {
            for stop in EVERY_I16 {
                extend_with_i16s(&mut oracle_input, &[first_route, stop, second_route]);
                set_dest(&mut game, first_route);
                set_route(&mut game, stop);
                set_dest(&mut game, second_route);
                extend_with_i16s(&mut ported_results, &current_route(&game));
                extend_with_i16s(&mut ported_results, &current_stop(&game));
            }
        }
    }
    assert_matches_original("set_route", &oracle_input, &ported_results);
}

#[test]
fn get_unit_route_matches_the_original() {
    /// The first unit record, two in the middle and the last, each with every byte its
    /// route can be kept in. Unit numbers outside the table are left out: the port refuses
    /// them.
    const UNITS: [i16; 4] = [0, 1, 150, 300];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in UNITS {
        for route_byte in EVERY_BYTE {
            extend_with_i16s(&mut oracle_input, &[unit_index, route_byte]);
            game.units.records[unit_index as usize].0[UNIT_ROUTE_OFFSET] = route_byte as u8;
            let route = get_unit_route(&game.units, unit_index);
            extend_with_i16s(&mut ported_results, &[route]);
        }
    }
    assert_matches_original("get_unit_route", &oracle_input, &ported_results);
}

struct ColonyRebelCase {
    colony_record: usize,
    owner: u8,
    /// The European power given Simon Bolivar, if any.
    bolivar_holder: Option<usize>,
    bells: i32,
    bells_for_full_support: i32,
}

impl ColonyRebelCase {
    const NO_NATION: i16 = -1;
    const BOLIVAR_SUPPORT_BONUS: i64 = 20;

    /// Whether the 32-bit oracle and the 16-bit game agree: the bells times a hundred must
    /// fit 32 bits, and the percentage must fit 16 bits with and without Bolivar's bonus.
    fn fits_both_widths(&self) -> bool {
        let scaled_bells = i64::from(self.bells) * 100;
        if i32::try_from(scaled_bells).is_err() {
            return false;
        }
        if self.bells_for_full_support <= 0 {
            return true;
        }
        let percent = scaled_bells / i64::from(self.bells_for_full_support);
        i16::try_from(percent).is_ok()
            && i16::try_from(percent + Self::BOLIVAR_SUPPORT_BONUS).is_ok()
    }

    fn oracle_input(&self) -> Vec<u8> {
        let bolivar_holder = self
            .bolivar_holder
            .map_or(Self::NO_NATION, |nation| nation as i16);
        let mut input = Vec::new();
        extend_with_i16s(
            &mut input,
            &[
                self.colony_record as i16,
                i16::from(self.owner),
                bolivar_holder,
            ],
        );
        input.extend(self.bells.to_le_bytes());
        input.extend(self.bells_for_full_support.to_le_bytes());
        input
    }

    fn ported_result(&self) -> i16 {
        let mut game = Game::blank();
        if let Some(nation) = self.bolivar_holder {
            game.nations[nation].0[NATION_BOLIVAR_OFFSET] = NATION_BOLIVAR_BIT;
        }
        let colony = &mut game.colonies[self.colony_record].0;
        colony[COLONY_NATION_OFFSET] = self.owner;
        colony[COLONY_BELLS_OFFSET..][..4].copy_from_slice(&self.bells.to_le_bytes());
        colony[COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET..][..4]
            .copy_from_slice(&self.bells_for_full_support.to_le_bytes());
        game.current.colony_record = self.colony_record;
        colony_rebel(&game)
    }
}

/// Bells and bells needed on each side of every boundary the routine has: no bells needed
/// or a negative count, percentages below 80, from 80 to 99, at 100 and above, negative
/// ones, and counts too large for 16 bits. Each is tried for every owner kind (each
/// European power, a tribe, the largest byte) with Simon Bolivar held by nobody, by the
/// owner or by another power.
///
/// Left out: cases in which the bells times a hundred overflow 32 bits or the percentage,
/// with or without the bonus, overflows 16 bits.
#[test]
fn colony_rebel_matches_the_original() {
    const COLONY_RECORDS: [usize; 2] = [0, 47];
    const OWNERS: [u8; 7] = [0, 1, 2, 3, 4, 11, 255];
    const BOLIVAR_HOLDERS: [Option<usize>; 5] = [None, Some(0), Some(1), Some(2), Some(3)];
    const BELLS: [i32; 16] = [
        -70_000, -1000, -1, 0, 1, 49, 79, 80, 81, 99, 100, 101, 200, 1000, 70_000, 21_474_836,
    ];
    const BELLS_FOR_FULL_SUPPORT: [i32; 10] =
        [-5, 0, 1, 2, 3, 100, 200, 32_767, 70_000, 21_474_836];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony_record in COLONY_RECORDS {
        for owner in OWNERS {
            for bolivar_holder in BOLIVAR_HOLDERS {
                for bells in BELLS {
                    for bells_for_full_support in BELLS_FOR_FULL_SUPPORT {
                        let case = ColonyRebelCase {
                            colony_record,
                            owner,
                            bolivar_holder,
                            bells,
                            bells_for_full_support,
                        };
                        if !case.fits_both_widths() {
                            continue;
                        }
                        oracle_input.extend(case.oracle_input());
                        extend_with_i16s(&mut ported_results, &[case.ported_result()]);
                    }
                }
            }
        }
    }
    assert_matches_original("colony_rebel", &oracle_input, &ported_results);
}

/// These match `oracle/groups/colony_facts.c`.
const NAME_TEXT_COUNT: usize = 8;
const NAME_TEXT_BYTES: usize = 4;
const NOTHING_NAME: i16 = 6;
const MISC_NOTHING: usize = 32;
const NAME_OFFSET: usize = 0;

fn building_name(building: usize) -> i16 {
    (building % NAME_TEXT_COUNT) as i16
}

fn unit_type_name(unit_type: usize) -> i16 {
    ((unit_type * 3 + 1) % NAME_TEXT_COUNT) as i16
}

fn game_with_production_names() -> Game {
    let mut game = Game::blank();
    let name_texts = (0..NAME_TEXT_COUNT * NAME_TEXT_BYTES)
        .map(|position| {
            let is_terminator = (position + 1) % NAME_TEXT_BYTES == 0;
            if is_terminator {
                0
            } else {
                b'a' + position as u8
            }
        })
        .collect();
    game.text_pool.heap = Heap::locked_over(name_texts);
    game.text_pool.count = NAME_TEXT_COUNT as i16;
    for (index, building) in game.buildings.iter_mut().enumerate() {
        building.0[NAME_OFFSET..][..2].copy_from_slice(&building_name(index).to_le_bytes());
    }
    for (index, unit_type) in game.unit_types.iter_mut().enumerate() {
        unit_type.0[NAME_OFFSET..][..2].copy_from_slice(&unit_type_name(index).to_le_bytes());
    }
    game.misc_words[MISC_NOTHING] = NOTHING_NAME;
    game
}

/// Every 16-bit construction item: the negative ones, each building, each unit that can be
/// built, and everything past them. Nothing is left out: the only arithmetic is the
/// subtraction `get_production_class` does on an item past the buildings, which fits 16 bits.
#[test]
fn get_production_name_matches_the_original() {
    let game = game_with_production_names();
    let pool_start = game
        .text_pool
        .heap
        .memory
        .as_ref()
        .expect("the pool has a block")
        .as_ptr() as usize;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for item in EVERY_I16 {
        extend_with_i16s(&mut oracle_input, &[item]);
        let name = get_production_name(&game, item);
        let start_in_pool = (name.as_ptr() as usize - pool_start) as i16;
        extend_with_i16s(&mut ported_results, &[start_in_pool]);
    }
    assert_matches_original("get_production_name", &oracle_input, &ported_results);
}

/// Every kind of goods a colony stocks, asked for and not, with a stock below the room,
/// equal to it and above it for two sizes of warehouse, made and not made by the colony,
/// which beforehand asks for none, for these goods, for other goods, and for goods whose
/// number has these goods' low byte only by being kept in a byte.
///
/// Left out: goods past the sixteen stocked, whose stock is read from what follows it.
#[test]
fn ask_for_cargo_matches_the_original() {
    const COLONY_RECORDS: [usize; 2] = [0, 47];
    const WAREHOUSE_LEVELS: [i16; 2] = [0, 2];
    const ASKED: [i16; 4] = [0, 1, -1, 0x100];
    const STOCKS: [i16; 6] = [0, 99, 100, 101, 300, 301];
    const PRODUCTIONS: [i16; 3] = [0, 5, -3];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony_record in COLONY_RECORDS {
        for warehouse_level in WAREHOUSE_LEVELS {
            for goods in 0..16i16 {
                for is_asked in ASKED {
                    for stock in STOCKS {
                        for production in PRODUCTIONS {
                            for wanted_before in [-1, goods, (goods + 1) % 16, goods - 256] {
                                extend_with_i16s(
                                    &mut oracle_input,
                                    &[
                                        colony_record as i16,
                                        warehouse_level,
                                        goods,
                                        is_asked,
                                        stock,
                                        production,
                                        wanted_before,
                                    ],
                                );

                                let mut game = Game::blank();
                                game.current.colony_record = colony_record;
                                let colony = &mut game.colonies[colony_record].0;
                                colony[COLONY_WAREHOUSE_LEVEL_OFFSET] = warehouse_level as u8;
                                colony[COLONY_WANTED_GOODS_OFFSET] = wanted_before as u8;
                                let stock_position = COLONY_STOCK_OFFSET + 2 * goods as usize;
                                colony[stock_position..stock_position + 2]
                                    .copy_from_slice(&stock.to_le_bytes());
                                game.cash_flow.production[goods as usize] = production;

                                ask_for_cargo(&mut game, goods, is_asked);

                                ported_results.push(
                                    game.colonies[colony_record].0[COLONY_WANTED_GOODS_OFFSET],
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("ask_for_cargo", &oracle_input, &ported_results);
}
