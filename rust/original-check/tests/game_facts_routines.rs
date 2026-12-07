//! Small routines about the year, the bells a nation needs, founding fathers and treaties, a
//! route stop's orders, terrain, where a unit is, the units on a square, and 32-bit minimum
//! and maximum give the same results as the original ones.

use colonization_rules::arithmetic::{max_long_1018_b375, min_long_1018_b3a3};
use colonization_rules::calendar::century;
use colonization_rules::colony_people::arm_indians;
use colonization_rules::diplomacy::{set_treaty, treaty_off, treaty_on};
use colonization_rules::game::{Game, PendingLandUse};
use colonization_rules::icon::pick_ship_in_chain;
use colonization_rules::independence::freedom_level;
use colonization_rules::nation::{set_father, NationControl, NationTable, NATION_RECORD_BYTES};
use colonization_rules::route::{
    new_dest, orders_pointer, set_dest, set_num_orders, set_route, StopOrders,
};
use colonization_rules::terrain::terrain_type;
use colonization_rules::treasury::{add_gold, subtract_gold};
use colonization_rules::tribe::{TribeTable, TRIBE_RECORD_BYTES};
use colonization_rules::unit::UnitKind;
use colonization_rules::unit_chain::nth_noncarrier_in_chain;
use colonization_rules::unit_facts::{free_galleon, in_port, EUROPE};
use colonization_rules::unit_type::UNIT_TYPE_COUNT;
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/game_facts.c`.
const NATION_PATTERN_SALT: usize = 173;
const TRIBE_PATTERN_SALT: usize = 59;
const CHAINED_UNIT_COUNT: usize = 8;
const NOTHING_NOTED: i16 = -9;

const HEADER_GAME_FLAGS_OFFSET: usize = 2;
const HEADER_YEAR_OFFSET: usize = 10;
const HEADER_DIFFICULTY_OFFSET: usize = 38;
const NATION_FATHER_COUNT_OFFSET: usize = 20;
const UNIT_X_OFFSET: usize = 0;
const UNIT_Y_OFFSET: usize = 1;
const UNIT_FLAGS_OFFSET: usize = 3;
const COLONY_X_OFFSET: usize = 0;
const COLONY_Y_OFFSET: usize = 1;
const UNIT_TYPE_ICON_OFFSET: usize = 2;
const UNIT_TYPE_HOLDS_OFFSET: usize = 7;
const STOP_ORDER_COUNTS_OFFSET: usize = 2;

const EUROPEAN_NATION_COUNT: usize = 4;
const NO_UNIT: i16 = -1;
const EVERY_BYTE: std::ops::RangeInclusive<i16> = 0..=255;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

/// Each level of difficulty in years on each side of every year that raises the need, for a
/// nation a person plays and one the computer plays, with no, one, a few and many fathers,
/// before and after independence; and levels up to the largest byte a level can be.
///
/// Nothing is left out for width: where the bells pass 16 bits the routine only multiplies
/// and adds, which leaves the same low 16 bits in the oracle's wider `int`.
#[test]
fn freedom_level_matches_the_original() {
    const YEARS: [i16; 11] = [
        i16::MIN,
        1492,
        1599,
        1600,
        1649,
        1650,
        1699,
        1700,
        1749,
        1750,
        i16::MAX,
    ];
    const GAME_FLAGS: [i16; 4] = [0, 1, 0x7ffe, -1];
    const CONTROLS: [[i8; 4]; 2] = [[0, 1, 2, 1], [1, 0, 0, 0]];
    const DIFFICULTIES: [u8; 8] = [0, 1, 2, 3, 4, 14, 20, 255];
    const FATHER_COUNTS: [u8; 7] = [0, 1, 2, 10, 24, 56, 255];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for controls in CONTROLS {
        for (nation_text, control) in game.nation_texts.iter_mut().zip(controls) {
            nation_text.set_control(NationControl(control));
        }
        for nation in 0..EUROPEAN_NATION_COUNT as i16 {
            for difficulty in DIFFICULTIES {
                game.header.0[HEADER_DIFFICULTY_OFFSET] = difficulty;
                for father_count in FATHER_COUNTS {
                    game.nations[nation as usize].0[NATION_FATHER_COUNT_OFFSET] = father_count;
                    for year in YEARS {
                        set_header_i16(&mut game, HEADER_YEAR_OFFSET, year);
                        for game_flags in GAME_FLAGS {
                            set_header_i16(&mut game, HEADER_GAME_FLAGS_OFFSET, game_flags);
                            let arguments = [
                                nation,
                                i16::from(difficulty),
                                year,
                                game_flags,
                                i16::from(father_count),
                            ];
                            extend_with_i16s(&mut oracle_input, &arguments);
                            extend_with_i16s(&mut oracle_input, &controls.map(i16::from));
                            let bells = freedom_level(&game, nation);
                            extend_with_i16s(&mut ported_results, &[bells]);
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("freedom_level", &oracle_input, &ported_results);
}

#[test]
fn century_matches_the_original() {
    const YEARS: [i16; 11] = [
        i16::MIN,
        -1,
        0,
        1492,
        1599,
        1600,
        1601,
        1699,
        1700,
        1701,
        i16::MAX,
    ];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for year in YEARS {
        extend_with_i16s(&mut oracle_input, &[year]);
        set_header_i16(&mut game, HEADER_YEAR_OFFSET, year);
        extend_with_i16s(&mut ported_results, &[century(&game)]);
    }
    assert_matches_original("Century", &oracle_input, &ported_results);
}

/// A unit in, beside, above and below a colony, for the first and the last colony; and for
/// Europe a unit of each of several owners in every column from the last a map can have to
/// the last a byte can hold.
#[test]
fn in_port_matches_the_original() {
    const UNIT_INDEX: i16 = 3;
    const COLONIES: [i16; 2] = [0, 47];
    const COLONY_SQUARE: (u8, u8) = (20, 30);
    const UNIT_SQUARES: [(u8, u8); 5] = [(20, 30), (21, 30), (19, 30), (20, 31), (20, 29)];
    const OWNER_AND_FLAGS_BYTES: [u8; 5] = [0x00, 0x01, 0x03, 0xf2, 0x0b];
    const COLUMNS_PAST_THE_MAP: std::ops::RangeInclusive<u8> = 230..=255;
    const NOT_USED: i16 = 0;

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony in COLONIES {
        game.colonies[colony as usize].0[COLONY_X_OFFSET] = COLONY_SQUARE.0;
        game.colonies[colony as usize].0[COLONY_Y_OFFSET] = COLONY_SQUARE.1;
        for (x, y) in UNIT_SQUARES {
            let arguments = [
                UNIT_INDEX,
                colony,
                i16::from(x),
                i16::from(y),
                NOT_USED,
                i16::from(COLONY_SQUARE.0),
                i16::from(COLONY_SQUARE.1),
            ];
            extend_with_i16s(&mut oracle_input, &arguments);
            let unit = &mut game.units.records[UNIT_INDEX as usize];
            unit.0[UNIT_X_OFFSET] = x;
            unit.0[UNIT_Y_OFFSET] = y;
            unit.0[UNIT_FLAGS_OFFSET] = 0;
            ported_results.push(u8::from(in_port(&game, UNIT_INDEX, colony)));
        }
    }
    for owner_and_flags in OWNER_AND_FLAGS_BYTES {
        for x in COLUMNS_PAST_THE_MAP {
            let arguments = [
                UNIT_INDEX,
                EUROPE,
                i16::from(x),
                NOT_USED,
                i16::from(owner_and_flags),
                NOT_USED,
                NOT_USED,
            ];
            extend_with_i16s(&mut oracle_input, &arguments);
            let unit = &mut game.units.records[UNIT_INDEX as usize];
            unit.0[UNIT_X_OFFSET] = x;
            unit.0[UNIT_Y_OFFSET] = 0;
            unit.0[UNIT_FLAGS_OFFSET] = owner_and_flags;
            ported_results.push(u8::from(in_port(&game, UNIT_INDEX, EUROPE)));
        }
    }
    assert_matches_original("in_port", &oracle_input, &ported_results);
}

fn assert_long_choice_matches(routine: &str, choose: fn(i32, i32) -> i32) {
    const NUMBERS: [i32; 9] = [i32::MIN, -65536, -32769, -1, 0, 1, 32768, 65536, i32::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first in NUMBERS {
        for second in NUMBERS {
            oracle_input.extend(first.to_le_bytes());
            oracle_input.extend(second.to_le_bytes());
            ported_results.extend(choose(first, second).to_le_bytes());
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn max_long_matches_the_original() {
    assert_long_choice_matches("max_long_1018_b375", max_long_1018_b375);
}

#[test]
fn min_long_matches_the_original() {
    assert_long_choice_matches("min_long_1018_b3a3", min_long_1018_b3a3);
}

fn game_with_patterned_nations_and_tribes() -> Game {
    let mut game = Game::blank();
    for (index, nation) in game.nations[..EUROPEAN_NATION_COUNT].iter_mut().enumerate() {
        for (offset, byte) in nation.0.iter_mut().enumerate() {
            *byte = pattern_byte(index * NATION_RECORD_BYTES + offset, NATION_PATTERN_SALT);
        }
    }
    for (index, tribe) in game.tribes.iter_mut().enumerate() {
        for (offset, byte) in tribe.0.iter_mut().enumerate() {
            *byte = pattern_byte(index * TRIBE_RECORD_BYTES + offset, TRIBE_PATTERN_SALT);
        }
    }
    game
}

fn extend_with_nations(bytes: &mut Vec<u8>, game: &Game) {
    for nation in &game.nations[..EUROPEAN_NATION_COUNT] {
        bytes.extend(nation.0);
    }
}

/// Every father, a byte's worth of numbers before the first and past the last, given and
/// taken away, for each European nation.
#[test]
fn set_father_matches_the_original() {
    const FATHERS: std::ops::RangeInclusive<i16> = -8..=40;
    const GIVEN_ARGUMENTS: [i16; 4] = [0, 1, -1, 256];

    let patterned_game = game_with_patterned_nations_and_tribes();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT as i16 {
        for father in FATHERS {
            for given_argument in GIVEN_ARGUMENTS {
                extend_with_i16s(&mut oracle_input, &[nation, father, given_argument]);
                let mut game = patterned_game.clone();
                set_father(&mut game.nations, nation, father, given_argument != 0);
                extend_with_nations(&mut ported_results, &game);
            }
        }
    }
    assert_matches_original("set_father", &oracle_input, &ported_results);
}

/// Every nation's treaty with every nation, set to nothing, to one flag, to a full byte and
/// to numbers wider than a byte.
#[test]
fn set_treaty_matches_the_original() {
    const NATION_COUNT: i16 = 12;
    const TREATIES: [i16; 5] = [0, 0x40, 0xff, 0x1a5, -1];

    let patterned_game = game_with_patterned_nations_and_tribes();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..NATION_COUNT {
        for other_nation in 0..NATION_COUNT {
            for treaty in TREATIES {
                extend_with_i16s(&mut oracle_input, &[nation, other_nation, treaty]);
                let mut game = patterned_game.clone();
                let returned = set_treaty(
                    &mut game.nations,
                    &mut game.tribes,
                    nation,
                    other_nation,
                    treaty,
                );
                extend_with_i16s(&mut ported_results, &[returned]);
                extend_with_nations(&mut ported_results, &game);
                for tribe in &game.tribes {
                    ported_results.extend(tribe.0);
                }
            }
        }
    }
    assert_matches_original("set_treaty", &oracle_input, &ported_results);
}

/// Each nation with gold at and around both limits and far from them, given and charged
/// amounts that keep it between the limits, reach them and pass them.
///
/// Left out: sums past 32 bits, which the original wraps and the oracle's compiler leaves
/// undefined.
#[test]
fn add_gold_matches_the_original() {
    const GOLD_BEFORE: [i32; 8] = [0, 5, 500_000, 999_999, 1_000_000, -5, i32::MAX, i32::MIN];
    const AMOUNTS: [i32; 9] = [0, 1, -1, 10, -10, 999_999, -999_999, i32::MAX, i32::MIN];
    const NATION_GOLD_OFFSET: usize = 42;

    let patterned_game = game_with_patterned_nations_and_tribes();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT as i16 {
        for gold_before in GOLD_BEFORE {
            for amount in AMOUNTS {
                if gold_before.checked_add(amount).is_none() {
                    continue;
                }
                extend_with_i16s(&mut oracle_input, &[nation]);
                oracle_input.extend(gold_before.to_le_bytes());
                oracle_input.extend(amount.to_le_bytes());
                let mut game = patterned_game.clone();
                game.nations[nation as usize].0[NATION_GOLD_OFFSET..NATION_GOLD_OFFSET + 4]
                    .copy_from_slice(&gold_before.to_le_bytes());
                add_gold(&mut game.nations, nation, amount);
                extend_with_nations(&mut ported_results, &game);
            }
        }
    }
    assert_matches_original("add_gold", &oracle_input, &ported_results);
}

type TreatyChange =
    fn(&mut NationTable, &mut TribeTable, nation: i16, other_nation: i16, terms: i16) -> i16;

/// Every nation's treaty with every nation, itself included, changed by no terms, one flag,
/// another, a full byte and numbers wider than a byte.
fn assert_treaty_change_matches(routine: &str, change_treaty: TreatyChange) {
    const NATION_COUNT: i16 = 12;
    const TERMS: [i16; 6] = [0, 0x01, 0x40, 0xff, 0x1a5, -1];

    let patterned_game = game_with_patterned_nations_and_tribes();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..NATION_COUNT {
        for other_nation in 0..NATION_COUNT {
            for terms in TERMS {
                extend_with_i16s(&mut oracle_input, &[nation, other_nation, terms]);
                let mut game = patterned_game.clone();
                let returned = change_treaty(
                    &mut game.nations,
                    &mut game.tribes,
                    nation,
                    other_nation,
                    terms,
                );
                extend_with_i16s(&mut ported_results, &[returned]);
                extend_with_nations(&mut ported_results, &game);
                for tribe in &game.tribes {
                    ported_results.extend(tribe.0);
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn treaty_on_matches_the_original() {
    assert_treaty_change_matches("treaty_on", treaty_on);
}

#[test]
fn treaty_off_matches_the_original() {
    assert_treaty_change_matches("treaty_off", treaty_off);
}

/// One stop of the first route and one of the last, with every byte its order counts can
/// hold, each list set to counts that fit their half and that do not.
#[test]
fn set_num_orders_matches_the_original() {
    const ROUTES_AND_STOPS: [(i16, i16); 2] = [(0, 0), (11, 3)];
    const LIST_ARGUMENTS: [i16; 4] = [0, 1, -1, 256];
    const COUNTS: [i16; 9] = [0, 1, 7, 8, 15, 16, 255, 256 + 3, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (route, stop) in ROUTES_AND_STOPS {
        let mut game = Game::blank();
        set_dest(&mut game, route);
        set_route(&mut game, stop);
        let counts_position =
            usize::from(game.current.route_stop_position) + STOP_ORDER_COUNTS_OFFSET;
        let route_record_bytes = game.routes[0].0.len();
        let route_index = counts_position / route_record_bytes;
        let offset_in_route = counts_position % route_record_bytes;
        for counts_byte in EVERY_BYTE {
            for list_argument in LIST_ARGUMENTS {
                for count in COUNTS {
                    extend_with_i16s(
                        &mut oracle_input,
                        &[route, stop, counts_byte, list_argument, count],
                    );
                    game.routes[route_index].0[offset_in_route] = counts_byte as u8;
                    let orders = if list_argument != 0 {
                        StopOrders::HighHalf
                    } else {
                        StopOrders::LowHalf
                    };
                    set_num_orders(&mut game, orders, count);
                    ported_results.push(game.routes[route_index].0[offset_in_route]);
                }
            }
        }
    }
    assert_matches_original("set_num_orders", &oracle_input, &ported_results);
}

/// Every byte a square's terrain can be, and numbers wider than a byte.
#[test]
fn terrain_type_matches_the_original() {
    const WIDER_THAN_A_BYTE: [i16; 5] = [-1, 256 + 0x25, 256 + 0x1f, i16::MIN, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for terrain in EVERY_BYTE.chain(WIDER_THAN_A_BYTE) {
        extend_with_i16s(&mut oracle_input, &[terrain]);
        extend_with_i16s(&mut ported_results, &[terrain_type(terrain)]);
    }
    assert_matches_original("terrain_type", &oracle_input, &ported_results);
}

#[test]
fn arm_indians_matches_the_original() {
    const SQUARES: [(i16, i16); 4] = [(0, 0), (4, 2), (-1, 300), (i16::MIN, i16::MAX)];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (column, row) in SQUARES {
        extend_with_i16s(&mut oracle_input, &[column, row]);
        game.pending_land_use = PendingLandUse {
            is_noted: NOTHING_NOTED,
            column: NOTHING_NOTED,
            row: NOTHING_NOTED,
        };
        arm_indians(&mut game, column, row);
        let noted = game.pending_land_use;
        extend_with_i16s(
            &mut ported_results,
            &[noted.is_noted, noted.column, noted.row],
        );
    }
    assert_matches_original("arm_indians", &oracle_input, &ported_results);
}

/// `free_galleon` changes nothing, so the comparison can only show that both return: each
/// side answers a case's one byte after its call.
#[test]
fn free_galleon_matches_the_original() {
    let markers = [0x5a, 0xa5];
    let mut ported_results = Vec::new();
    for marker in markers {
        free_galleon(i16::from(marker));
        ported_results.push(marker);
    }
    assert_matches_original("free_galleon", &markers, &ported_results);
}

/// For each chained unit, the unit above it, the unit below it and its kind.
type SquareUnits = [(i16, i16, u8); CHAINED_UNIT_COUNT];

/// One stack of land units with two ships in it, then two stacks, the second of which has
/// no ship, and a stack of ships and wagons alone.
const SQUARES: [SquareUnits; 3] = [
    [
        (NO_UNIT, 1, 0),
        (0, 2, 19),
        (1, 3, 13),
        (2, 4, 1),
        (3, 5, 18),
        (4, 6, 11),
        (5, 7, 4),
        (6, NO_UNIT, 12),
    ],
    [
        (NO_UNIT, 2, 14),
        (3, NO_UNIT, 0),
        (0, 4, 0),
        (5, 1, 11),
        (2, NO_UNIT, 19),
        (7, 3, 6),
        (NO_UNIT, NO_UNIT, 16),
        (NO_UNIT, 5, 12),
    ],
    [
        (NO_UNIT, 1, 13),
        (0, 2, 12),
        (1, 3, 14),
        (2, 4, 15),
        (3, 5, 12),
        (4, 6, 16),
        (5, 7, 17),
        (6, NO_UNIT, 18),
    ],
];

/// The kinds that carry cargo have slots; the wagon train's count is the largest a byte
/// holds.
fn slots_of_kinds() -> [u8; UNIT_TYPE_COUNT] {
    let mut slots = [0; UNIT_TYPE_COUNT];
    slots[12] = 255;
    slots[13] = 2;
    slots[14] = 4;
    slots[15] = 6;
    slots[16] = 2;
    slots[17] = 4;
    slots[18] = 6;
    slots
}

fn icon_of_kind(kind: usize) -> u8 {
    0xa0 + kind as u8
}

fn game_with_square(square_units: &SquareUnits) -> Game {
    let mut game = Game::blank();
    for (index, (unit_above, unit_below, kind)) in square_units.iter().enumerate() {
        let unit = &mut game.units.records[index];
        unit.set_unit_above(*unit_above);
        unit.set_unit_below(*unit_below);
        unit.set_kind(UnitKind(*kind));
    }
    for (kind, slots) in slots_of_kinds().into_iter().enumerate() {
        game.unit_types[kind].0[UNIT_TYPE_HOLDS_OFFSET] = slots;
        game.unit_types[kind].0[UNIT_TYPE_ICON_OFFSET] = icon_of_kind(kind);
    }
    game
}

fn square_case(square_units: &SquareUnits, unit_index: i16, argument: i16) -> Vec<u8> {
    let mut input = Vec::new();
    for (unit_above, unit_below, kind) in square_units {
        extend_with_i16s(&mut input, &[*unit_above, *unit_below, i16::from(*kind)]);
    }
    input.extend(slots_of_kinds());
    input.extend((0..UNIT_TYPE_COUNT).map(icon_of_kind));
    extend_with_i16s(&mut input, &[unit_index, argument]);
    input
}

/// Every unit of each square and "no unit", asked for every number the square could have
/// and numbers it could not.
#[test]
fn nth_noncarrier_in_chain_matches_the_original() {
    const NUMBERS: std::ops::RangeInclusive<i16> = -2..=9;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for square_units in &SQUARES {
        let game = game_with_square(square_units);
        for unit_index in NO_UNIT..CHAINED_UNIT_COUNT as i16 {
            for number in NUMBERS.chain([i16::MIN, i16::MAX]) {
                oracle_input.extend(square_case(square_units, unit_index, number));
                let found = nth_noncarrier_in_chain(&game, unit_index, number);
                extend_with_i16s(&mut ported_results, &[found]);
            }
        }
    }
    assert_matches_original("nth_noncarrier_in_chain", &oracle_input, &ported_results);
}

/// Every unit of each square, with a ship wanted and not.
#[test]
fn pick_ship_in_chain_matches_the_original() {
    const SHIP_WANTED_ARGUMENTS: [i16; 4] = [0, 1, -1, 256];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for square_units in &SQUARES {
        let game = game_with_square(square_units);
        for unit_index in 0..CHAINED_UNIT_COUNT as i16 {
            for ship_wanted_argument in SHIP_WANTED_ARGUMENTS {
                oracle_input.extend(square_case(square_units, unit_index, ship_wanted_argument));
                let shown = pick_ship_in_chain(&game, unit_index, ship_wanted_argument != 0);
                extend_with_i16s(&mut ported_results, &[shown.unit_index, shown.icon]);
            }
        }
    }
    assert_matches_original("pick_ship_in_chain", &oracle_input, &ported_results);
}

/// Gold from nothing to past the limit, with amounts that leave it, empty it, overdraw it
/// and, being negative, add to it.
///
/// Left out: the most negative amount, whose negation does not fit 32 bits, and pairs whose
/// difference does not.
#[test]
fn subtract_gold_matches_the_original() {
    const GOLD_BEFORE: [i32; 8] = [0, 5, 500_000, 999_999, 1_000_000, -5, i32::MAX, i32::MIN];
    const AMOUNTS: [i32; 9] = [0, 1, -1, 10, -10, 999_999, -999_999, i32::MAX, -i32::MAX];
    const NATION_GOLD_OFFSET: usize = 42;

    let patterned_game = game_with_patterned_nations_and_tribes();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT as i16 {
        for gold_before in GOLD_BEFORE {
            for amount in AMOUNTS {
                if gold_before.checked_sub(amount).is_none() {
                    continue;
                }
                extend_with_i16s(&mut oracle_input, &[nation]);
                oracle_input.extend(gold_before.to_le_bytes());
                oracle_input.extend(amount.to_le_bytes());
                let mut game = patterned_game.clone();
                game.nations[nation as usize].0[NATION_GOLD_OFFSET..NATION_GOLD_OFFSET + 4]
                    .copy_from_slice(&gold_before.to_le_bytes());
                subtract_gold(&mut game.nations, nation, amount);
                extend_with_nations(&mut ported_results, &game);
            }
        }
    }
    assert_matches_original("subtract_gold", &oracle_input, &ported_results);
}

const ROUTE_RECORD_BYTES: usize = 74;
const STOP_BYTES: usize = 10;

/// One stop of the first route and one of the last, their order counts holding nothing,
/// everything and a mix, given colonies from none to a number that fills both bytes.
#[test]
fn new_dest_matches_the_original() {
    const ROUTES_AND_STOPS: [(i16, i16); 2] = [(0, 0), (11, 3)];
    const COUNTS_BYTES: [i16; 3] = [0x00, 0xff, 0x5a];
    const COLONIES: [i16; 5] = [0, 5, -1, 0x1234, 47];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (route, stop) in ROUTES_AND_STOPS {
        for counts_byte in COUNTS_BYTES {
            for colony in COLONIES {
                extend_with_i16s(&mut oracle_input, &[route, stop, counts_byte, colony]);
                let mut game = Game::blank();
                set_dest(&mut game, route);
                set_route(&mut game, stop);
                let stop_position = usize::from(game.current.route_stop_position);
                let route_index = stop_position / ROUTE_RECORD_BYTES;
                let stop_in_route = stop_position % ROUTE_RECORD_BYTES;
                game.routes[route_index].0[stop_in_route + STOP_ORDER_COUNTS_OFFSET] =
                    counts_byte as u8;
                new_dest(&mut game, colony);
                ported_results
                    .extend(&game.routes[route_index].0[stop_in_route..stop_in_route + STOP_BYTES]);
            }
        }
    }
    assert_matches_original("new_dest", &oracle_input, &ported_results);
}

/// Every order of both lists, numbers before the first and past the last, and the ends of
/// what sixteen bits hold.
#[test]
fn orders_pointer_matches_the_original() {
    const ROUTES_AND_STOPS: [(i16, i16); 2] = [(0, 0), (11, 3)];

    let orders = (-4..=14).chain([i16::MIN, i16::MAX, 0x100]);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (route, stop) in ROUTES_AND_STOPS {
        for order in orders.clone() {
            extend_with_i16s(&mut oracle_input, &[route, stop, order]);
            let mut game = Game::blank();
            set_dest(&mut game, route);
            set_route(&mut game, stop);
            let distance_past_stop =
                orders_pointer(&game, order).wrapping_sub(game.current.route_stop_position);
            extend_with_i16s(&mut ported_results, &[distance_past_stop as i16]);
        }
    }
    assert_matches_original("orders_pointer", &oracle_input, &ported_results);
}
