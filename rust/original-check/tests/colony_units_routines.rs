//! The routines that load and unload a unit's cargo, count a colony's buildings and workers
//! and take a worker out, say whether a unit can move and what kind it is, pick the picture
//! of a unit or of one of a colony's people, and answer a few questions about a colony, a
//! settlement and the market give the same results as the original ones.

use colonization_rules::cargo::{cargo_to_ship, colony_unload_slot, stow_cargo, unload_cargo};
use colonization_rules::cash_flow::output_of_building;
use colonization_rules::colonist::job_index;
use colonization_rules::colony::COLONY_RECORD_BYTES;
use colonization_rules::colony_facts::{
    best_building, building_level, can_see, colony_map_status, colony_max_size, get_colony_defense,
    BUILDING_COUNT,
};
use colonization_rules::colony_people::{
    delete_colonist, guys_at_building, job_count, job_transfer_type,
};
use colonization_rules::game::Game;
use colonization_rules::icon::{get_icon, unit_icon};
use colonization_rules::market::cargo_diff_adjust;
use colonization_rules::nation::NationControl;
use colonization_rules::unit::{Unit, UnitKind, UNIT_RECORD_BYTES};
use colonization_rules::unit_facts::{
    blockade_speed, enemy_is_active, is_armed, is_horse, unit_is_active, unit_special_active,
};
use colonization_rules::unit_type::UNIT_TYPE_COUNT;
use colonization_rules::village::base_defenders;
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/colony_units.c`.
const PATTERNED_UNIT_COUNT: usize = 16;
const CARGO_UNIT_PATTERN_SALT: usize = 61;
const PATTERNED_COLONY_COUNT: usize = 4;
const COLONY_PATTERN_SALT: usize = 131;
const CHAINED_UNIT_COUNT: usize = 8;
const AMOUNT_NOT_NOTED: i16 = -7;
const LOW_HALF_OF_STACK_MARK: i16 = 0x5a5a;

const UNIT_X_OFFSET: usize = 0;
const UNIT_Y_OFFSET: usize = 1;
const UNIT_KIND_OFFSET: usize = 2;
const UNIT_FLAGS_OFFSET: usize = 3;
const UNIT_SECOND_FLAGS_OFFSET: usize = 4;
const UNIT_MOVES_USED_OFFSET: usize = 5;
const UNIT_ORDERS_OFFSET: usize = 8;
const UNIT_CARGO_COUNT_OFFSET: usize = 12;
const UNIT_CARGO_OFFSET: usize = 13;
const UNIT_CARGO_AMOUNTS_OFFSET: usize = 16;
const UNIT_SPECIALTY_OFFSET: usize = 23;
const UNIT_TYPE_ICON_OFFSET: usize = 2;
const UNIT_TYPE_MOVES_OFFSET: usize = 4;
const UNIT_TYPE_HOLDS_OFFSET: usize = 7;
const BUILDING_LESSER_BUILDING_OFFSET: usize = 3;
const BUILDING_GREATER_BUILDING_OFFSET: usize = 4;
const COLONY_NATION_OFFSET: usize = 26;
const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_JOBS_OFFSET: usize = 32;
const COLONY_SPECIALTIES_OFFSET: usize = 64;
const COLONY_BUILDING_BITS_OFFSET: usize = 132;
const COLONY_STOCK_OFFSET: usize = 154;
const COLONY_POPULATION_SEEN_OFFSET: usize = 186;
const NATION_FATHER_BITS_OFFSET: usize = 7;
const HEADER_TURN_NATION_OFFSET: usize = 20;
const HEADER_UNIT_COUNT_OFFSET: usize = 28;
const HEADER_IS_WHOLE_MAP_SHOWN_OFFSET: usize = 34;
const HEADER_DIFFICULTY_OFFSET: usize = 38;
const SETTLEMENT_OWNER_OFFSET: usize = 2;
const SETTLEMENT_FLAGS_OFFSET: usize = 3;
const TRIBE_LEVEL_OFFSET: usize = 2;

const NO_UNIT: i16 = -1;
const EVERY_BYTE: std::ops::RangeInclusive<i16> = 0..=255;
const UNIT_KIND_COUNT: i16 = UNIT_TYPE_COUNT as i16;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn game_with_patterned_units() -> Game {
    let mut game = Game::blank();
    for (index, unit) in game.units.records[..PATTERNED_UNIT_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in unit.0.iter_mut().enumerate() {
            *byte = pattern_byte(index * UNIT_RECORD_BYTES + offset, CARGO_UNIT_PATTERN_SALT);
        }
    }
    game
}

fn game_with_patterned_units_and_colonies() -> Game {
    let mut game = game_with_patterned_units();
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

fn extend_with_patterned_colonies(bytes: &mut Vec<u8>, game: &Game) {
    for colony in &game.colonies[..PATTERNED_COLONY_COUNT] {
        bytes.extend(colony.0);
    }
}

fn extend_with_patterned_units(bytes: &mut Vec<u8>, game: &Game) {
    for unit in &game.units.records[..PATTERNED_UNIT_COUNT] {
        bytes.extend(unit.0);
    }
}

/// The first unit and one further on, whose earlier neighbours a negative slot reaches.
const CARGO_UNITS: [i16; 2] = [0, 3];

/// Units using no, some, all and more slots than a record has room for, with every slot
/// near the used ones, slots before the first, and the slots at the end of the longest run.
///
/// Left out: slots so far before the first that the first unit's would lie before the
/// table.
#[test]
fn unload_cargo_matches_the_original() {
    const SLOT_COUNTS: [u8; 8] = [0, 1, 2, 3, 6, 7, 40, 255];
    const FIRST_SLOT_TRIED: i16 = -4;
    const SLOTS_TRIED_FROM_THE_START: i16 = 9;

    let patterned_game = game_with_patterned_units();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in CARGO_UNITS {
        for slot_count in SLOT_COUNTS {
            let slot_count_as_i16 = i16::from(slot_count);
            let near_the_start =
                FIRST_SLOT_TRIED..=slot_count_as_i16.min(SLOTS_TRIED_FROM_THE_START) + 1;
            let near_the_end = slot_count_as_i16 - 2..=slot_count_as_i16 + 1;
            for slot in near_the_start.chain(near_the_end) {
                extend_with_i16s(&mut oracle_input, &[unit_index, slot, slot_count_as_i16]);

                let mut game = patterned_game.clone();
                game.units.records[unit_index as usize].0[UNIT_CARGO_COUNT_OFFSET] = slot_count;
                game.found_cargo_amount = AMOUNT_NOT_NOTED;
                let goods = unload_cargo(&mut game, unit_index, slot);
                extend_with_i16s(&mut ported_results, &[goods, game.found_cargo_amount]);
                extend_with_patterned_units(&mut ported_results, &game);
            }
        }
    }
    assert_matches_original("unload_cargo", &oracle_input, &ported_results);
}

/// Units using no, some and all of their slots, every slot near the used ones, and each
/// colony as the current one, so that every kind of goods the pattern holds is unloaded.
///
/// Nothing is left out for the sake of 16-bit arithmetic: the stock is kept in 16 bits by
/// the original and by the oracle alike.
#[test]
fn colony_unload_slot_matches_the_original() {
    const SLOT_COUNTS: [u8; 5] = [0, 1, 2, 3, 6];
    const SLOTS: std::ops::RangeInclusive<i16> = -1..=6;

    let patterned_game = game_with_patterned_units_and_colonies();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in 0..PATTERNED_UNIT_COUNT as i16 {
        for slot_count in SLOT_COUNTS {
            for slot in SLOTS {
                let current_colony = (unit_index + slot).rem_euclid(PATTERNED_COLONY_COUNT as i16);
                extend_with_i16s(
                    &mut oracle_input,
                    &[unit_index, slot, i16::from(slot_count), current_colony],
                );

                let mut game = patterned_game.clone();
                game.units.records[unit_index as usize].0[UNIT_CARGO_COUNT_OFFSET] = slot_count;
                game.current.colony_record = current_colony as usize;
                game.found_cargo_amount = AMOUNT_NOT_NOTED;
                colony_unload_slot(&mut game, unit_index, slot);
                extend_with_i16s(&mut ported_results, &[game.found_cargo_amount]);
                extend_with_patterned_units(&mut ported_results, &game);
                extend_with_patterned_colonies(&mut ported_results, &game);
            }
        }
    }
    assert_matches_original("colony_unload_slot", &oracle_input, &ported_results);
}

/// Stocks below, at and above a full load and at the top of their range, against wanted
/// amounts on each side of them, for goods at both ends and in the middle, a unit with an
/// empty hold, one with room and one with none, and orders on each side of a trade route.
///
/// Nothing is left out for the sake of 16-bit arithmetic: the stock is kept in 16 bits by
/// the original and by the oracle alike, and the amounts loaded stay small.
#[test]
fn cargo_to_ship_matches_the_original() {
    const UNITS: [i16; 2] = [0, 15];
    const GOODS: [i16; 3] = [0, 7, 15];
    const MOST_WANTED: [i16; 5] = [-1, 0, 30, 100, 200];
    const STOCKS: [i16; 6] = [-5, 0, 40, 100, 150, i16::MAX];
    const ORDERS: [u8; 5] = [0, 1, 2, 3, 255];
    const SLOT_COUNTS_AND_SLOTS_OF_KIND: [(u8, u8); 3] = [(0, 0), (1, 4), (3, 3)];
    const KIND: u8 = 14;
    const BYTES_OF_A_STOCK_ENTRY: usize = 2;

    let patterned_game = game_with_patterned_units_and_colonies();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut orders = ORDERS.iter().copied().cycle();
    for unit_index in UNITS {
        for goods in GOODS {
            for most_wanted in MOST_WANTED {
                for stock in STOCKS {
                    for (slot_count, slots_of_kind) in SLOT_COUNTS_AND_SLOTS_OF_KIND {
                        let orders = orders.next().unwrap();
                        let current_colony = (goods % PATTERNED_COLONY_COUNT as i16) as usize;
                        extend_with_i16s(
                            &mut oracle_input,
                            &[
                                unit_index,
                                goods,
                                most_wanted,
                                current_colony as i16,
                                stock,
                                i16::from(orders),
                                i16::from(slot_count),
                                i16::from(KIND),
                                i16::from(slots_of_kind),
                            ],
                        );

                        let mut game = patterned_game.clone();
                        game.current.colony_record = current_colony;
                        let stock_offset =
                            COLONY_STOCK_OFFSET + goods as usize * BYTES_OF_A_STOCK_ENTRY;
                        game.colonies[current_colony].0[stock_offset..][..2]
                            .copy_from_slice(&stock.to_le_bytes());
                        let unit = &mut game.units.records[unit_index as usize].0;
                        unit[UNIT_ORDERS_OFFSET] = orders;
                        unit[UNIT_CARGO_COUNT_OFFSET] = slot_count;
                        unit[UNIT_KIND_OFFSET] = KIND;
                        game.unit_types[usize::from(KIND)].0[UNIT_TYPE_HOLDS_OFFSET] =
                            slots_of_kind;
                        game.found_cargo_amount = AMOUNT_NOT_NOTED;
                        cargo_to_ship(&mut game, unit_index, goods, most_wanted);
                        extend_with_i16s(&mut ported_results, &[game.found_cargo_amount]);
                        extend_with_patterned_units(&mut ported_results, &game);
                        extend_with_patterned_colonies(&mut ported_results, &game);
                    }
                }
            }
        }
    }
    assert_matches_original("cargo_to_ship", &oracle_input, &ported_results);
}

/// A unit's three cargo bytes and six amounts.
struct HoldContents {
    cargo: [u8; 3],
    amounts: [u8; 6],
}

/// Six different goods with full, part-full, empty and overfull slots; one goods in every
/// slot; and goods numbers at the top of their range with nothing loaded.
const HOLD_CONTENTS: [HoldContents; 3] = [
    HoldContents {
        cargo: [0x10, 0x32, 0x54],
        amounts: [100, 40, 0, 99, 255, 101],
    },
    HoldContents {
        cargo: [0x33, 0x33, 0x33],
        amounts: [100, 100, 60, 100, 10, 100],
    },
    HoldContents {
        cargo: [0x7f, 0xf7, 0x00],
        amounts: [0; 6],
    },
];

/// Every goods and two numbers that are not goods, in amounts that fit a slot, fill it
/// exactly, need a new one and are negative, for units using no, some and all of their
/// slots whose kind has fewer slots, as many, one more and far more.
///
/// Left out: amounts so near the largest number that topping up an overfull slot would
/// carry what is left past 16 bits, where the oracle's wider `int` decides differently.
#[test]
fn stow_cargo_matches_the_original() {
    const GOODS: std::ops::RangeInclusive<i16> = -1..=16;
    const AMOUNTS: [i16; 11] = [0, 1, 50, 99, 100, 101, 250, 300, -5, -300, 20000];
    const SLOT_COUNTS: [u8; 5] = [0, 1, 2, 5, 6];
    const KIND: u8 = 14;

    let patterned_game = game_with_patterned_units();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for contents in &HOLD_CONTENTS {
        for unit_index in CARGO_UNITS {
            for slot_count in SLOT_COUNTS {
                for slots_of_kind in [0, slot_count, slot_count + 1, 255] {
                    let mut loaded_game = patterned_game.clone();
                    let unit = &mut loaded_game.units.records[unit_index as usize];
                    unit.0[UNIT_CARGO_COUNT_OFFSET] = slot_count;
                    unit.0[UNIT_KIND_OFFSET] = KIND;
                    unit.0[UNIT_CARGO_OFFSET..][..3].copy_from_slice(&contents.cargo);
                    unit.0[UNIT_CARGO_AMOUNTS_OFFSET..][..6].copy_from_slice(&contents.amounts);
                    loaded_game.unit_types[usize::from(KIND)].0[UNIT_TYPE_HOLDS_OFFSET] =
                        slots_of_kind;
                    for goods in GOODS {
                        for amount in AMOUNTS {
                            let arguments = [
                                unit_index,
                                goods,
                                amount,
                                i16::from(slot_count),
                                i16::from(KIND),
                                i16::from(slots_of_kind),
                            ];
                            extend_with_i16s(&mut oracle_input, &arguments);
                            oracle_input.extend(contents.cargo);
                            oracle_input.extend(contents.amounts);

                            let mut game = loaded_game.clone();
                            let slots_used_before =
                                stow_cargo(&mut game, unit_index, goods, amount)
                                    .unwrap_or(LOW_HALF_OF_STACK_MARK);
                            extend_with_i16s(&mut ported_results, &[slots_used_before]);
                            extend_with_patterned_units(&mut ported_results, &game);
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("stow_cargo", &oracle_input, &ported_results);
}

/// For each building, the building it is built up into.
type GreaterBuildings = [i8; BUILDING_COUNT as usize];

/// Lines of three buildings, no lines at all, one line through every building, lines of
/// two whose last buildings are marked by the most negative byte, and one line that runs
/// down through every building to the first.
fn greater_building_arrangements() -> [GreaterBuildings; 5] {
    let in_lines_of = |line_length: usize, last_building_mark: i8| {
        std::array::from_fn(|building| {
            let is_last_of_line = building % line_length == line_length - 1
                || building + 1 == BUILDING_COUNT as usize;
            if is_last_of_line {
                last_building_mark
            } else {
                building as i8 + 1
            }
        })
    };
    [
        in_lines_of(3, -1),
        [-1; BUILDING_COUNT as usize],
        in_lines_of(BUILDING_COUNT as usize, -1),
        in_lines_of(2, i8::MIN),
        std::array::from_fn(|building| building as i8 - 1),
    ]
}

/// Every building of each arrangement, for each of the patterned colonies.
///
/// Left out: negative buildings and buildings past the last, which read outside the
/// buildings' table, and arrangements in which a building leads back to itself, which
/// neither program leaves.
#[test]
fn building_level_matches_the_original() {
    let mut game = Game::blank();
    for (colony, record) in game.colonies[..PATTERNED_COLONY_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            *byte = pattern_byte(colony * COLONY_RECORD_BYTES + offset, COLONY_PATTERN_SALT);
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for greater_buildings in greater_building_arrangements() {
        for (building, greater_building) in game.buildings.iter_mut().zip(greater_buildings) {
            building.0[BUILDING_GREATER_BUILDING_OFFSET] = greater_building as u8;
        }
        for colony in 0..PATTERNED_COLONY_COUNT as i16 {
            game.current.colony_requested = colony;
            for building in 0..BUILDING_COUNT {
                oracle_input.extend(greater_buildings.map(|greater| greater as u8));
                extend_with_i16s(&mut oracle_input, &[colony, building]);
                extend_with_i16s(&mut ported_results, &[building_level(&game, building)]);
            }
        }
    }
    assert_matches_original("building_level", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "building_level")]
fn a_negative_building_has_no_level() {
    building_level(&Game::blank(), -1);
}

/// Colonies of no, few, a full list's worth and more people than the list has entries, and
/// negative populations, asked about every byte a job can be and numbers no byte equals.
#[test]
fn job_count_matches_the_original() {
    const POPULATIONS: [i8; 8] = [0, 1, 5, 32, 33, 127, -1, -128];
    const JOBS_NO_BYTE_EQUALS: [i16; 3] = [256, 256 + 5, -1];

    let mut game = Game::blank();
    for (offset, byte) in game.colonies[0].0.iter_mut().enumerate() {
        *byte = pattern_byte(offset, COLONY_PATTERN_SALT);
    }
    game.current.colony_record = 0;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for population in POPULATIONS {
        game.colonies[0].0[COLONY_POPULATION_OFFSET] = population as u8;
        for job in EVERY_BYTE.chain(JOBS_NO_BYTE_EQUALS) {
            extend_with_i16s(&mut oracle_input, &[i16::from(population), job]);
            extend_with_i16s(&mut ported_results, &[job_count(&game, job)]);
        }
    }
    assert_matches_original("job_count", &oracle_input, &ported_results);
}

const NO_FATHERS: [u8; 4] = [0; 4];
const ONLY_MAGELLAN: [u8; 4] = [0x20, 0, 0, 0];

/// Everything `unit_is_active` looks at.
#[derive(Clone, Copy)]
struct ActivityCase {
    unit_index: i16,
    unit_count: i16,
    turn_nation: i16,
    map_width: i16,
    map_height: i16,
    x: u8,
    y: u8,
    kind: u8,
    owner_and_flags: u8,
    second_flags: u8,
    moves_used: u8,
    orders: u8,
    moves_of_kind: u8,
    fathers: [u8; 4],
}

impl ActivityCase {
    /// A unit that can move.
    const ACTIVE: ActivityCase = ActivityCase {
        unit_index: 2,
        unit_count: 6,
        turn_nation: 1,
        map_width: 58,
        map_height: 72,
        x: 10,
        y: 10,
        kind: 0,
        owner_and_flags: 1,
        second_flags: 0,
        moves_used: 0,
        orders: 0,
        moves_of_kind: 3,
        fathers: NO_FATHERS,
    };

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        let numbers = [
            self.unit_index,
            self.unit_count,
            self.turn_nation,
            self.map_width,
            self.map_height,
            i16::from(self.x),
            i16::from(self.y),
            i16::from(self.kind),
            i16::from(self.owner_and_flags),
            i16::from(self.second_flags),
            i16::from(self.moves_used),
            i16::from(self.orders),
            i16::from(self.moves_of_kind),
        ];
        extend_with_i16s(&mut input, &numbers);
        input.extend(self.fathers);
        input
    }

    fn set_up(&self, game: &mut Game) {
        game.header.0[HEADER_UNIT_COUNT_OFFSET..][..2]
            .copy_from_slice(&self.unit_count.to_le_bytes());
        game.header.0[HEADER_TURN_NATION_OFFSET..][..2]
            .copy_from_slice(&self.turn_nation.to_le_bytes());
        game.map_size.width = self.map_width;
        game.map_size.height = self.map_height;
        if self.unit_index >= 0 {
            let mut unit = Unit::BLANK;
            unit.0[UNIT_X_OFFSET] = self.x;
            unit.0[UNIT_Y_OFFSET] = self.y;
            unit.0[UNIT_KIND_OFFSET] = self.kind;
            unit.0[UNIT_FLAGS_OFFSET] = self.owner_and_flags;
            unit.0[UNIT_SECOND_FLAGS_OFFSET] = self.second_flags;
            unit.0[UNIT_MOVES_USED_OFFSET] = self.moves_used;
            unit.0[UNIT_ORDERS_OFFSET] = self.orders;
            game.units.records[self.unit_index as usize] = unit;
            game.unit_types[usize::from(self.kind)].0[UNIT_TYPE_MOVES_OFFSET] = self.moves_of_kind;
        }
        for nation in &mut game.nations[..4] {
            nation.0[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&self.fathers);
        }
    }
}

/// A unit that can move, changed one way at a time: unit numbers outside and at the edges of
/// the count; each nation's turn with owners that match, differ, and match only in the low
/// byte; squares on each side of each edge of the map; every order; every kind sound and
/// damaged; moves used on each side of the allowance for land units and ships with and
/// without Magellan; and units off the map, in and beside the column kept for a nation's
/// trade routes and on each side of the column a signed byte calls negative, with and
/// without a trade route to follow.
///
/// Left out: native owners, whose fathers `move_rate`'s own comparison covers.
fn activity_cases() -> Vec<ActivityCase> {
    const ACTIVE: ActivityCase = ActivityCase::ACTIVE;
    const UNITS_AND_COUNTS: [(i16, i16); 8] = [
        (-1, 6),
        (i16::MIN, 6),
        (2, 2),
        (2, 3),
        (2, 0),
        (2, -1),
        (0, 1),
        (5, 6),
    ];
    const TURN_NATIONS: [i16; 7] = [0, 1, 2, 3, 256, 257, -255];
    const OWNER_AND_FLAGS_BYTES: [u8; 5] = [0x00, 0x01, 0x02, 0x11, 0xf1];
    const COLUMNS: [u8; 6] = [0, 1, 56, 57, 58, 255];
    const ROWS: [u8; 6] = [0, 1, 70, 71, 72, 255];
    const SECOND_FLAGS_BYTES: [u8; 4] = [0x00, 0x80, 0x7f, 0xff];
    const KINDS_ON_LAND_AND_SEA: [u8; 4] = [0, 13, 18, 19];
    const MOVES_OF_KIND: [u8; 6] = [0, 1, 3, 252, 253, 255];
    const MOVES_USED: [u8; 9] = [0, 1, 2, 3, 4, 252, 253, 254, 255];
    const COLUMNS_OFF_MAP: [u8; 8] = [127, 128, 235, 236, 237, 238, 239, 255];
    const ORDERS_NEAR_TRADE_ROUTE: [u8; 3] = [0, 2, 3];
    const TURN_NATIONS_AND_OWNERS: [(i16, u8); 3] = [(1, 0x01), (2, 0xf2), (1, 0x02)];

    let mut cases = Vec::new();
    for (unit_index, unit_count) in UNITS_AND_COUNTS {
        cases.push(ActivityCase {
            unit_index,
            unit_count,
            ..ACTIVE
        });
    }
    for turn_nation in TURN_NATIONS {
        for owner_and_flags in OWNER_AND_FLAGS_BYTES {
            cases.push(ActivityCase {
                turn_nation,
                owner_and_flags,
                ..ACTIVE
            });
        }
    }
    for x in COLUMNS {
        for y in ROWS {
            cases.push(ActivityCase { x, y, ..ACTIVE });
        }
    }
    for orders in u8::MIN..=u8::MAX {
        cases.push(ActivityCase { orders, ..ACTIVE });
    }
    for kind in 0..UNIT_KIND_COUNT as u8 {
        for second_flags in SECOND_FLAGS_BYTES {
            cases.push(ActivityCase {
                kind,
                second_flags,
                ..ACTIVE
            });
        }
    }
    for x in COLUMNS_OFF_MAP {
        for orders in ORDERS_NEAR_TRADE_ROUTE {
            for (turn_nation, owner_and_flags) in TURN_NATIONS_AND_OWNERS {
                cases.push(ActivityCase {
                    x,
                    orders,
                    turn_nation,
                    owner_and_flags,
                    ..ACTIVE
                });
            }
        }
    }
    for kind in KINDS_ON_LAND_AND_SEA {
        for fathers in [NO_FATHERS, ONLY_MAGELLAN] {
            for moves_of_kind in MOVES_OF_KIND {
                for moves_used in MOVES_USED {
                    cases.push(ActivityCase {
                        kind,
                        fathers,
                        moves_of_kind,
                        moves_used,
                        ..ACTIVE
                    });
                }
            }
        }
    }
    cases
}

fn assert_activity_matches(routine: &str, is_active: fn(&Game, i16) -> bool) {
    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in activity_cases() {
        oracle_input.extend(case.oracle_input());
        case.set_up(&mut game);
        ported_results.push(u8::from(is_active(&game, case.unit_index)));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn unit_is_active_matches_the_original() {
    assert_activity_matches("unit_is_active", unit_is_active);
}

#[test]
fn unit_special_active_matches_the_original() {
    assert_activity_matches("unit_special_active", unit_special_active);
}

#[test]
fn enemy_is_active_matches_the_original() {
    assert_activity_matches("enemy_is_active", enemy_is_active);
}

/// Every kind with every speciality, sound and damaged, for two pictures of the kind.
#[test]
fn unit_icon_matches_the_original() {
    const UNIT_INDEX: i16 = 3;
    const SECOND_FLAGS_BYTES: [u8; 4] = [0x00, 0x80, 0x7f, 0xff];
    const ICONS_OF_KIND: [u8; 2] = [0x11, 0xee];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kind in 0..UNIT_KIND_COUNT as u8 {
        for specialty in i8::MIN..=i8::MAX {
            for second_flags in SECOND_FLAGS_BYTES {
                for icon_of_kind in ICONS_OF_KIND {
                    let arguments = [
                        UNIT_INDEX,
                        i16::from(kind),
                        i16::from(specialty),
                        i16::from(second_flags),
                        i16::from(icon_of_kind),
                    ];
                    extend_with_i16s(&mut oracle_input, &arguments);

                    let unit = &mut game.units.records[UNIT_INDEX as usize];
                    unit.0[UNIT_KIND_OFFSET] = kind;
                    unit.0[UNIT_SPECIALTY_OFFSET] = specialty as u8;
                    unit.0[UNIT_SECOND_FLAGS_OFFSET] = second_flags;
                    game.unit_types[usize::from(kind)].0[UNIT_TYPE_ICON_OFFSET] = icon_of_kind;
                    extend_with_i16s(&mut ported_results, &[unit_icon(&game, UNIT_INDEX)]);
                }
            }
        }
    }
    assert_matches_original("UnitIcon", &oracle_input, &ported_results);
}

/// The job each unit kind's colonist does; negative for a kind that is not a colonist.
type KindJobs = [i8; UNIT_TYPE_COUNT];

const NOT_A_COLONIST: i8 = -1;

/// The kinds that carry equipment do the jobs the game gives them.
const USUAL_KIND_JOBS: KindJobs = {
    let mut jobs = [NOT_A_COLONIST; UNIT_TYPE_COUNT];
    jobs[0] = 19;
    jobs[1] = 21;
    jobs[2] = 20;
    jobs[3] = 24;
    jobs[4] = 23;
    jobs[5] = 22;
    jobs[7] = 23;
    jobs[9] = 21;
    jobs
};

/// Kinds that are not veterans do a soldier's and a dragoon's job, one veteran kind does a
/// job worked in a colony, and one kind does a job past the last.
const UNUSUAL_KIND_JOBS: KindJobs = {
    let mut jobs = USUAL_KIND_JOBS;
    jobs[6] = 21;
    jobs[8] = 23;
    jobs[9] = 5;
    jobs[10] = 30;
    jobs
};

/// Each unit on the square stands on the next, and every one is a colonist under the jobs
/// it is used with.
const USUAL_KINDS_ON_SQUARE: [u8; CHAINED_UNIT_COUNT] = [1, 4, 7, 9, 2, 5, 3, 0];
const UNUSUAL_KINDS_ON_SQUARE: [u8; CHAINED_UNIT_COUNT] = [6, 9, 8, 10, 7, 1, 4, 0];

fn icon_of_kind(kind: usize) -> u8 {
    0x90 + kind as u8
}

/// The colony and its square as a case about a person's picture sets them up.
#[derive(Clone, Copy)]
struct PictureCase {
    population: i8,
    person_number: i16,
    job_inside: u8,
    specialty_inside: u8,
    kinds_on_square: [u8; CHAINED_UNIT_COUNT],
    specialty_on_square: i8,
    kind_jobs: KindJobs,
}

impl PictureCase {
    const FIRST_UNIT: i16 = 0;

    fn unit_below(unit_index: usize) -> i16 {
        if unit_index + 1 == CHAINED_UNIT_COUNT {
            NO_UNIT
        } else {
            unit_index as i16 + 1
        }
    }

    fn works_inside(&self) -> bool {
        (0..i16::from(self.population)).contains(&self.person_number)
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        let numbers = [
            i16::from(self.population),
            Self::FIRST_UNIT,
            self.person_number,
            i16::from(self.job_inside),
            i16::from(self.specialty_inside),
        ];
        extend_with_i16s(&mut input, &numbers);
        for (unit_index, kind) in self.kinds_on_square.into_iter().enumerate() {
            let unit = [
                Self::unit_below(unit_index),
                i16::from(kind),
                i16::from(self.specialty_on_square),
            ];
            extend_with_i16s(&mut input, &unit);
        }
        input.extend(self.kind_jobs.map(|job| job as u8));
        input.extend((0..UNIT_TYPE_COUNT).map(icon_of_kind));
        input
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        game.current.colony_record = 0;
        game.colony_square_first_unit = Self::FIRST_UNIT;
        let colony = &mut game.colonies[0];
        colony.0[COLONY_POPULATION_OFFSET] = self.population as u8;
        if self.works_inside() {
            let entry = self.person_number as usize;
            colony.0[COLONY_JOBS_OFFSET + entry] = self.job_inside;
            colony.0[COLONY_SPECIALTIES_OFFSET + entry] = self.specialty_inside;
        }
        for (unit_index, kind) in self.kinds_on_square.into_iter().enumerate() {
            let unit = &mut game.units.records[unit_index];
            unit.set_unit_below(Self::unit_below(unit_index));
            unit.set_kind(UnitKind(kind));
            unit.0[UNIT_SPECIALTY_OFFSET] = self.specialty_on_square as u8;
        }
        for kind in 0..UNIT_TYPE_COUNT {
            game.unit_type_jobs[kind].0[0] = self.kind_jobs[kind] as u8;
            game.unit_types[kind].0[UNIT_TYPE_ICON_OFFSET] = icon_of_kind(kind);
        }
        game
    }
}

/// Every colonist on the square of an empty and of a peopled colony, under both sets of
/// jobs, with specialities on each side of every one the routine tells apart.
fn pictures_of_people_on_the_square() -> Vec<PictureCase> {
    const POPULATIONS: [i8; 2] = [0, 2];
    const SPECIALTIES: [i8; 12] = [-128, -1, 0, 5, 19, 20, 21, 22, 23, 24, 28, 127];
    const SQUARES: [([u8; CHAINED_UNIT_COUNT], KindJobs); 2] = [
        (USUAL_KINDS_ON_SQUARE, USUAL_KIND_JOBS),
        (UNUSUAL_KINDS_ON_SQUARE, UNUSUAL_KIND_JOBS),
    ];

    let mut cases = Vec::new();
    for population in POPULATIONS {
        for (kinds_on_square, kind_jobs) in SQUARES {
            for number_on_square in 0..CHAINED_UNIT_COUNT as i16 {
                for specialty_on_square in SPECIALTIES {
                    cases.push(PictureCase {
                        population,
                        person_number: i16::from(population) + number_on_square,
                        job_inside: 0,
                        specialty_inside: 0,
                        kinds_on_square,
                        specialty_on_square,
                        kind_jobs,
                    });
                }
            }
        }
    }
    cases
}

/// Colonists working inside at the first and a later entry, doing colony jobs, the equipped
/// jobs that need no unit and a job past the last, with every byte a speciality can be.
///
/// Left out: a colonist inside whose job byte says soldier or dragoon, which reads before
/// the unit table and which the port refuses.
fn pictures_of_people_inside() -> Vec<PictureCase> {
    const POPULATIONS_AND_PEOPLE: [(i8, i16); 3] = [(3, 0), (3, 2), (40, 39)];
    const JOBS: [u8; 8] = [0, 5, 19, 20, 22, 24, 25, 255];

    let mut cases = Vec::new();
    for (population, person_number) in POPULATIONS_AND_PEOPLE {
        for job_inside in JOBS {
            for specialty_inside in u8::MIN..=u8::MAX {
                cases.push(PictureCase {
                    population,
                    person_number,
                    job_inside,
                    specialty_inside,
                    kinds_on_square: USUAL_KINDS_ON_SQUARE,
                    specialty_on_square: 0,
                    kind_jobs: USUAL_KIND_JOBS,
                });
            }
        }
    }
    cases
}

#[test]
fn get_icon_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let cases = pictures_of_people_on_the_square()
        .into_iter()
        .chain(pictures_of_people_inside());
    for case in cases {
        oracle_input.extend(case.oracle_input());
        let icon = get_icon(&case.game(), case.person_number);
        extend_with_i16s(&mut ported_results, &[icon]);
    }
    assert_matches_original("get_icon", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "get_icon finds no colonist -3 on the colony's square")]
fn a_soldier_working_inside_has_no_picture() {
    const SOLDIER_JOB: u8 = 21;

    let case = PictureCase {
        population: 3,
        person_number: 0,
        job_inside: SOLDIER_JOB,
        specialty_inside: 0,
        kinds_on_square: USUAL_KINDS_ON_SQUARE,
        specialty_on_square: 0,
        kind_jobs: USUAL_KIND_JOBS,
    };
    get_icon(&case.game(), case.person_number);
}

/// A colony's six bytes of building bits.
type BuildingBits = [u8; 6];

/// No building, every building, a scattering, the second and third town halls alone,
/// together and with the first, and one, two and all three fortifications.
const BUILDING_BIT_SETS: [BuildingBits; 11] = [
    [0; 6],
    [0xff; 6],
    [0xa5, 0x3c, 0x5a, 0xc3, 0x0f, 0xf0],
    [0x00, 0x04, 0, 0, 0, 0],
    [0x00, 0x08, 0, 0, 0, 0],
    [0x00, 0x0c, 0, 0, 0, 0],
    [0x00, 0x0e, 0, 0, 0, 0],
    [0x01, 0, 0, 0, 0, 0],
    [0x04, 0, 0, 0, 0, 0],
    [0x05, 0, 0, 0, 0, 0],
    [0x07, 0, 0, 0, 0, 0],
];

/// A game whose first colony is the one last asked for and has the given buildings.
fn game_with_buildings(greater_buildings: &GreaterBuildings, building_bits: &BuildingBits) -> Game {
    let mut game = Game::blank();
    for (building, greater_building) in game.buildings.iter_mut().zip(greater_buildings) {
        building.0[BUILDING_GREATER_BUILDING_OFFSET] = *greater_building as u8;
    }
    game.colonies[0].0[COLONY_BUILDING_BITS_OFFSET..][..6].copy_from_slice(building_bits);
    game.current.colony_requested = 0;
    game
}

fn standing_buildings_case(
    greater_buildings: &GreaterBuildings,
    building_bits: &BuildingBits,
    building: i16,
) -> Vec<u8> {
    let mut input: Vec<u8> = greater_buildings.map(|greater| greater as u8).to_vec();
    input.extend(building_bits);
    extend_with_i16s(&mut input, &[building]);
    input
}

/// Every building of each arrangement with each set of buildings standing, and negative
/// buildings, which nothing is read for.
///
/// Left out: buildings past the last, as for `building_level`.
#[test]
fn best_building_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for greater_buildings in greater_building_arrangements() {
        for building_bits in BUILDING_BIT_SETS {
            let game = game_with_buildings(&greater_buildings, &building_bits);
            for building in (-3..BUILDING_COUNT).chain([i16::MIN]) {
                oracle_input.extend(standing_buildings_case(
                    &greater_buildings,
                    &building_bits,
                    building,
                ));
                extend_with_i16s(&mut ported_results, &[best_building(&game, building)]);
            }
        }
    }
    assert_matches_original("best_building", &oracle_input, &ported_results);
}

/// Each arrangement with each set of buildings standing. Between them they give no, one and
/// two town halls past the first, lines that go on past the third, and each number of
/// fortifications.
fn assert_colony_fact_matches(routine: &str, fact_of_colony: fn(&Game) -> i16) {
    const BUILDING_NOT_USED: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for greater_buildings in greater_building_arrangements() {
        for building_bits in BUILDING_BIT_SETS {
            let game = game_with_buildings(&greater_buildings, &building_bits);
            oracle_input.extend(standing_buildings_case(
                &greater_buildings,
                &building_bits,
                BUILDING_NOT_USED,
            ));
            extend_with_i16s(&mut ported_results, &[fact_of_colony(&game)]);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn colony_map_status_matches_the_original() {
    assert_colony_fact_matches("colony_map_status", colony_map_status);
}

/// `colony_map_status` never gives the number for the smallest size, so that size is not
/// compared.
#[test]
fn colony_max_size_matches_the_original() {
    assert_colony_fact_matches("colony_max_size", colony_max_size);
}

#[test]
fn get_colony_defense_matches_the_original() {
    assert_colony_fact_matches("get_colony_defense", get_colony_defense);
}

const COLONY_JOB_COUNT: usize = 32;
/// A square with ships among its colonists, under the usual jobs.
const KINDS_ON_SQUARE_WITH_SHIPS: [u8; CHAINED_UNIT_COUNT] = [1, 13, 4, 14, 2, 5, 3, 0];

/// Buildings in lines of three, so that the first three are the stockade's line.
fn lesser_buildings_in_lines_of_three() -> [i8; BUILDING_COUNT as usize] {
    std::array::from_fn(|building| {
        if building % 3 == 0 {
            -1
        } else {
            building as i8 - 1
        }
    })
}

/// Each building is worked in by one of twenty jobs, the last of which no colonist of the
/// cases has, and every seventh building by nobody.
fn jobs_of_buildings() -> [i8; BUILDING_COUNT as usize] {
    std::array::from_fn(|building| {
        if building % 7 == 3 {
            -1
        } else {
            (building % 20) as i8
        }
    })
}

fn colonist_jobs() -> [u8; COLONY_JOB_COUNT] {
    std::array::from_fn(|colonist| (colonist * 5 % 19) as u8)
}

/// Every building, for colonies of no, few, a full list's worth and more colonists than
/// the list has entries, over squares of colonists and of colonists and ships walked from
/// the top, from the middle and from "no unit". Each case is handed over as the game it
/// sets up, its building and what the original is sent for it.
fn for_each_workers_case(mut visit: impl FnMut(&Game, i16, Vec<u8>)) {
    const POPULATIONS: [i8; 4] = [0, 3, 32, 40];
    const FIRST_UNITS: [i16; 3] = [0, 5, NO_UNIT];

    let lesser_buildings = lesser_buildings_in_lines_of_three();
    let jobs_of_buildings = jobs_of_buildings();
    let colonist_jobs = colonist_jobs();
    for kinds_on_square in [USUAL_KINDS_ON_SQUARE, KINDS_ON_SQUARE_WITH_SHIPS] {
        let mut game = Game::blank();
        game.current.colony_record = 0;
        game.colonies[0].0[COLONY_JOBS_OFFSET..][..COLONY_JOB_COUNT]
            .copy_from_slice(&colonist_jobs);
        for (index, kind) in kinds_on_square.into_iter().enumerate() {
            let unit = &mut game.units.records[index];
            unit.set_unit_below(PictureCase::unit_below(index));
            unit.set_kind(UnitKind(kind));
        }
        for building in 0..BUILDING_COUNT as usize {
            game.buildings[building].0[BUILDING_LESSER_BUILDING_OFFSET] =
                lesser_buildings[building] as u8;
            game.job_of_building[building] = jobs_of_buildings[building] as u8;
        }
        for (kind_job, job) in game.unit_type_jobs.iter_mut().zip(USUAL_KIND_JOBS) {
            kind_job.0[0] = job as u8;
        }
        for population in POPULATIONS {
            game.colonies[0].0[COLONY_POPULATION_OFFSET] = population as u8;
            for first_unit in FIRST_UNITS {
                game.colony_square_first_unit = first_unit;
                for building in 0..BUILDING_COUNT {
                    let mut case_input = Vec::new();
                    extend_with_i16s(
                        &mut case_input,
                        &[i16::from(population), first_unit, building],
                    );
                    for (index, kind) in kinds_on_square.into_iter().enumerate() {
                        let unit = [PictureCase::unit_below(index), i16::from(kind)];
                        extend_with_i16s(&mut case_input, &unit);
                    }
                    case_input.extend(lesser_buildings.map(|lesser| lesser as u8));
                    case_input.extend(jobs_of_buildings.map(|job| job as u8));
                    case_input.extend(USUAL_KIND_JOBS.map(|job| job as u8));
                    case_input.extend(colonist_jobs);
                    visit(&game, building, case_input);
                }
            }
        }
    }
}

#[test]
fn guys_at_building_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for_each_workers_case(|game, building, case_input| {
        oracle_input.extend(case_input);
        extend_with_i16s(&mut ported_results, &[guys_at_building(game, building)]);
    });
    assert_matches_original("guys_at_building", &oracle_input, &ported_results);
}

/// Each case about workers, in a colony whose press and newspaper add no bells, some, and
/// more than a signed byte holds, and which makes a different amount of each kind of
/// goods, every second one negative.
#[test]
fn output_of_building_matches_the_original() {
    const BELLS_ADDED: [u8; 3] = [0, 3, 200];
    const LEAST_AMOUNT_MADE: i16 = 40;
    const AMOUNT_MADE_STEP: i16 = 7;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for_each_workers_case(|game_of_case, building, case_input| {
        for bells_extra in BELLS_ADDED {
            oracle_input.extend(&case_input);
            extend_with_i16s(&mut oracle_input, &[i16::from(bells_extra)]);
            let mut game = game_of_case.clone();
            game.bells_extra = bells_extra;
            game.cash_flow.production = std::array::from_fn(|goods| {
                let amount = LEAST_AMOUNT_MADE + AMOUNT_MADE_STEP * goods as i16;
                if goods % 2 == 1 {
                    -amount
                } else {
                    amount
                }
            });
            let output = output_of_building(&game, building);
            extend_with_i16s(
                &mut ported_results,
                &[output.amount, output.goods, output.picture, output.extra],
            );
        }
    });
    assert_matches_original("output_of_building", &oracle_input, &ported_results);
}

/// People on each side of the last colonist inside, for colonies of several sizes and a
/// negative one, with jobs on each side of the first job done outside.
#[test]
fn job_transfer_type_matches_the_original() {
    const POPULATIONS: [i8; 5] = [0, 1, 5, -3, 127];
    const PEOPLE: [i16; 13] = [i16::MIN, -4, -3, -1, 0, 1, 4, 5, 6, 126, 127, 128, i16::MAX];
    const JOBS: [i16; 8] = [i16::MIN, -1, 0, 18, 19, 20, 255, i16::MAX];

    let mut game = Game::blank();
    game.current.colony_record = 0;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for population in POPULATIONS {
        game.colonies[0].0[COLONY_POPULATION_OFFSET] = population as u8;
        for person_number in PEOPLE {
            for job in JOBS {
                extend_with_i16s(
                    &mut oracle_input,
                    &[i16::from(population), person_number, job],
                );
                let transfer = job_transfer_type(&game, person_number, job);
                extend_with_i16s(&mut ported_results, &[transfer as i16]);
            }
        }
    }
    assert_matches_original("job_transfer_type", &oracle_input, &ported_results);
}

/// Every colonist of colonies of many sizes, the entry before the first (whose move
/// overwrites the population), entries past the last, and a number that only its low byte
/// makes a colonist's, with the job menu at work and not.
///
/// Left out: entries further before the first, which lie before the colony table.
#[test]
fn delete_colonist_matches_the_original() {
    const POPULATIONS: [i8; 12] = [0, 1, 2, 3, 4, 5, 32, 33, 100, 127, -1, -128];
    const JOB_MENU_STATES: [i16; 4] = [0, 1, -1, 256];
    const MOST_COLONISTS_TRIED_FROM_THE_FIRST: i16 = 34;
    const NUMBER_WITH_A_COLONISTS_LOW_BYTE: i16 = 256 + 2;

    let mut patterned_game = Game::blank();
    for (offset, byte) in patterned_game.colonies[0].0.iter_mut().enumerate() {
        *byte = pattern_byte(offset, COLONY_PATTERN_SALT);
    }
    patterned_game.current.colony_record = 0;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for population in POPULATIONS {
        let population_as_i16 = i16::from(population);
        let near_the_first = -1..=population_as_i16.min(MOST_COLONISTS_TRIED_FROM_THE_FIRST) + 1;
        let near_the_last = population_as_i16 - 2..=population_as_i16;
        let colonists = near_the_first
            .chain(near_the_last)
            .filter(|colonist| *colonist >= -1)
            .chain([NUMBER_WITH_A_COLONISTS_LOW_BYTE]);
        for colonist in colonists {
            for job_menu_state in JOB_MENU_STATES {
                extend_with_i16s(
                    &mut oracle_input,
                    &[colonist, population_as_i16, job_menu_state],
                );

                let mut game = patterned_game.clone();
                game.colonies[0].0[COLONY_POPULATION_OFFSET] = population as u8;
                game.job_popup_active = job_menu_state;
                delete_colonist(&mut game, colonist);
                ported_results.extend(game.colonies[0].0);
            }
        }
    }
    assert_matches_original("delete_colonist", &oracle_input, &ported_results);
}

#[test]
fn job_index_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for specialty in (-5..=300).chain([i16::MIN, i16::MAX]) {
        extend_with_i16s(&mut oracle_input, &[specialty]);
        extend_with_i16s(&mut ported_results, &[job_index(specialty)]);
    }
    assert_matches_original("job_index", &oracle_input, &ported_results);
}

/// Every byte a unit's kind can be.
fn assert_kind_question_matches(routine: &str, is_of_kinds: fn(&Game, i16) -> bool) {
    const UNIT_INDEX: i16 = 3;

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kind in u8::MIN..=u8::MAX {
        extend_with_i16s(&mut oracle_input, &[UNIT_INDEX, i16::from(kind)]);
        game.units.records[UNIT_INDEX as usize].set_kind(UnitKind(kind));
        ported_results.push(u8::from(is_of_kinds(&game, UNIT_INDEX)));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn is_armed_matches_the_original() {
    assert_kind_question_matches("is_armed", is_armed);
}

#[test]
fn is_horse_matches_the_original() {
    assert_kind_question_matches("is_horse", is_horse);
}

/// Every kind with small and large movement allowances, owners with and without Magellan,
/// and cargo that takes the speed to and below its floor.
#[test]
fn blockade_speed_matches_the_original() {
    const UNIT_INDEX: i16 = 3;
    const SLOT_COUNTS: [u8; 9] = [0, 1, 2, 6, 60, 64, 65, 129, 255];
    const MOVES_OF_KIND: [u8; 5] = [0, 1, 12, 252, 255];
    const OWNERS: [u8; 2] = [0, 1];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kind in 0..UNIT_KIND_COUNT as u8 {
        for slot_count in SLOT_COUNTS {
            for moves_of_kind in MOVES_OF_KIND {
                for owner in OWNERS {
                    for fathers in [NO_FATHERS, ONLY_MAGELLAN] {
                        let has_magellan = i16::from(fathers == ONLY_MAGELLAN);
                        let arguments = [
                            UNIT_INDEX,
                            i16::from(kind),
                            i16::from(slot_count),
                            i16::from(moves_of_kind),
                            i16::from(owner),
                            has_magellan,
                        ];
                        extend_with_i16s(&mut oracle_input, &arguments);

                        let unit = &mut game.units.records[UNIT_INDEX as usize];
                        unit.0[UNIT_KIND_OFFSET] = kind;
                        unit.0[UNIT_CARGO_COUNT_OFFSET] = slot_count;
                        unit.0[UNIT_FLAGS_OFFSET] = owner;
                        game.unit_types[usize::from(kind)].0[UNIT_TYPE_MOVES_OFFSET] =
                            moves_of_kind;
                        for nation in &mut game.nations[..4] {
                            nation.0[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&fathers);
                        }
                        let speed = blockade_speed(&game, UNIT_INDEX);
                        extend_with_i16s(&mut ported_results, &[speed]);
                    }
                }
            }
        }
    }
    assert_matches_original("blockade_speed", &oracle_input, &ported_results);
}

/// The first and the last colony, owned by each power and by none, asked about by each
/// power, with the whole map shown and not, seen by no power, one, another and all. For
/// the first colony also a nation whose low byte alone is a power's, and a negative one.
///
/// Left out: nations whose byte would lie outside the colony table.
#[test]
fn can_see_matches_the_original() {
    const FIRST_COLONY: i16 = 0;
    const LAST_COLONY: i16 = 47;
    const OWNERS: [u8; 5] = [0, 1, 2, 3, 255];
    const WHOLE_MAP_STATES: [i16; 4] = [0, 1, -1, 256];
    const POWERS_THAT_HAVE_SEEN: [[u8; 4]; 4] = [[0; 4], [5, 0, 0, 0], [0, 0, 0, 9], [1; 4]];
    const POWERS: std::ops::Range<i16> = 0..4;
    const NATIONS_PAST_THE_POWERS: [i16; 3] = [-1, 256, 257];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony in [FIRST_COLONY, LAST_COLONY] {
        let extra_nations: &[i16] = if colony == FIRST_COLONY {
            &NATIONS_PAST_THE_POWERS
        } else {
            &[]
        };
        for nation in POWERS.chain(extra_nations.iter().copied()) {
            for owner in OWNERS {
                for whole_map_state in WHOLE_MAP_STATES {
                    for seen in POWERS_THAT_HAVE_SEEN {
                        extend_with_i16s(
                            &mut oracle_input,
                            &[colony, nation, i16::from(owner), whole_map_state],
                        );
                        extend_with_i16s(&mut oracle_input, &seen.map(i16::from));

                        let record = &mut game.colonies[colony as usize];
                        record.0[COLONY_NATION_OFFSET] = owner;
                        record.0[COLONY_POPULATION_SEEN_OFFSET..][..4].copy_from_slice(&seen);
                        game.header.0[HEADER_IS_WHOLE_MAP_SHOWN_OFFSET..][..2]
                            .copy_from_slice(&whole_map_state.to_le_bytes());
                        ported_results.push(u8::from(can_see(&game, colony, nation)));
                    }
                }
            }
        }
    }
    assert_matches_original("can_see", &oracle_input, &ported_results);
}

/// Each level of difficulty with amounts up to a thousand each way, and the largest byte a
/// level can be with small amounts, for each current nation and nations past the powers,
/// played by a person, by the computer and withdrawn.
///
/// Left out: amounts whose product with the level's sixteenths does not fit 16 bits, where
/// the oracle's wider `int` gives a different quotient; and negative current nations, which
/// the port refuses.
#[test]
fn cargo_diff_adjust_matches_the_original() {
    const CURRENT_NATIONS: [i16; 7] = [0, 1, 2, 3, 4, 5, 100];
    const CONTROLS: [[i8; 4]; 3] = [[0, 1, 1, 1], [1, 0, 2, 0], [1; 4]];
    const LARGEST_DIFFICULTY_BYTE: u8 = 255;

    let amounts_for_a_usual_level = (-1000..=1000).step_by(7).chain([-1023, 1023]);
    let mut difficulties_and_amounts: Vec<(u8, i16)> = Vec::new();
    for amount in amounts_for_a_usual_level {
        for difficulty in 0..=4 {
            difficulties_and_amounts.push((difficulty, amount));
        }
    }
    for amount in -8..=8 {
        difficulties_and_amounts.push((LARGEST_DIFFICULTY_BYTE, amount));
    }

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for controls in CONTROLS {
        for (nation_text, control) in game.nation_texts.iter_mut().zip(controls) {
            nation_text.set_control(NationControl(control));
        }
        for current_nation in CURRENT_NATIONS {
            game.current.nation = current_nation;
            for (difficulty, amount) in &difficulties_and_amounts {
                extend_with_i16s(
                    &mut oracle_input,
                    &[*amount, current_nation, i16::from(*difficulty)],
                );
                extend_with_i16s(&mut oracle_input, &controls.map(i16::from));

                game.header.0[HEADER_DIFFICULTY_OFFSET] = *difficulty;
                let adjustment = cargo_diff_adjust(&game, *amount);
                extend_with_i16s(&mut ported_results, &[adjustment]);
            }
        }
    }
    assert_matches_original("cargo_diff_adjust", &oracle_input, &ported_results);
}

/// The first and the last settlement, owned by each tribe at levels up to the largest byte,
/// a capital and not.
///
/// Left out: owners that are not tribes, whose level would be read outside the tribes'
/// table.
#[test]
fn base_defenders_matches_the_original() {
    const SETTLEMENTS: [i16; 2] = [0, 83];
    const TRIBE_OWNERS: std::ops::RangeInclusive<u8> = 4..=11;
    const FLAGS_BYTES: [u8; 4] = [0x00, 0x04, 0xfb, 0xff];
    const LEVELS: [u8; 5] = [0, 1, 2, 3, 255];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for settlement in SETTLEMENTS {
        for owner in TRIBE_OWNERS {
            for flags in FLAGS_BYTES {
                for level in LEVELS {
                    let arguments = [
                        settlement,
                        i16::from(owner),
                        i16::from(flags),
                        i16::from(level),
                    ];
                    extend_with_i16s(&mut oracle_input, &arguments);

                    let record = &mut game.settlements[settlement as usize];
                    record.0[SETTLEMENT_OWNER_OFFSET] = owner;
                    record.0[SETTLEMENT_FLAGS_OFFSET] = flags;
                    game.tribes[usize::from(owner - 4)].0[TRIBE_LEVEL_OFFSET] = level;
                    let defenders = base_defenders(&game, settlement);
                    extend_with_i16s(&mut ported_results, &[defenders]);
                }
            }
        }
    }
    assert_matches_original("base_defenders", &oracle_input, &ported_results);
}
