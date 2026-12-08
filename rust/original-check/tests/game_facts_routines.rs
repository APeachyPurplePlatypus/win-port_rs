//! Small routines about the year, the bells a nation needs, founding fathers and treaties, a
//! route stop's orders, terrain, where a unit is, the units on a square, and 32-bit minimum
//! and maximum give the same results as the original ones.

use colonization_rules::arithmetic::{
    max_long_1018_b375, max_long_1030_ec52, max_long_1048_dd87, min_long_1018_b3a3,
    min_long_1020_a997, min_long_1028_e39c, min_long_1048_ddb5,
};
use colonization_rules::calendar::century;
use colonization_rules::colonist::{job_desc, job_name, SPECIALTY_COUNT, SPECIALTY_RECORD_BYTES};
use colonization_rules::colony_facts::colony_building_level;
use colonization_rules::colony_fields::on_colony_map;
use colonization_rules::colony_people::arm_indians;
use colonization_rules::diplomacy::{set_treaty, treaty_off, treaty_on};
use colonization_rules::fathers::{
    avail_of_father, best_freedom, count_fathers_owned, Father, FATHER_COUNT,
};
use colonization_rules::game::{Game, PendingLandUse};
use colonization_rules::icon::pick_ship_in_chain;
use colonization_rules::independence::{freedom_level, revolution_setup};
use colonization_rules::job_choice::job_available;
use colonization_rules::map_view::{conform_to_view, conform_to_view_size, on_screen, MapView};
use colonization_rules::nation::{
    nation_flag_is_clear, set_father, NationControl, NationTable, NATION_RECORD_BYTES,
};
use colonization_rules::route::{
    get_order, new_dest, orders_pointer, set_dest, set_num_orders, set_route, StopOrders,
};
use colonization_rules::screen_area::{in_box, in_rect, Rect};
use colonization_rules::sighting::additional_spotting;
use colonization_rules::stack::passenger;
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

#[test]
fn the_other_long_choices_match_the_original() {
    assert_long_choice_matches("max_long_1030_ec52", max_long_1030_ec52);
    assert_long_choice_matches("max_long_1048_dd87", max_long_1048_dd87);
    assert_long_choice_matches("min_long_1020_a997", min_long_1020_a997);
    assert_long_choice_matches("min_long_1028_e39c", min_long_1028_e39c);
    assert_long_choice_matches("min_long_1048_ddb5", min_long_1048_ddb5);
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

/// Every order of both lists and the numbers around them, for the first stop of the first
/// route, the last stop of the last and one between, in a route table that holds a pattern.
///
/// Left out: orders so far from the lists that their byte lies outside the route table,
/// which the port refuses.
#[test]
fn get_order_matches_the_original() {
    const ROUTE_PATTERN_SALT: usize = 67;
    const ROUTES_AND_STOPS: [(i16, i16); 3] = [(0, 0), (5, 1), (11, 3)];

    let mut patterned_game = Game::blank();
    for (index, route) in patterned_game.routes.iter_mut().enumerate() {
        for (offset, byte) in route.0.iter_mut().enumerate() {
            *byte = pattern_byte(index * ROUTE_RECORD_BYTES + offset, ROUTE_PATTERN_SALT);
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (route, stop) in ROUTES_AND_STOPS {
        for order in -8..=18 {
            extend_with_i16s(&mut oracle_input, &[route, stop, order]);
            let mut game = patterned_game.clone();
            set_dest(&mut game, route);
            set_route(&mut game, stop);
            extend_with_i16s(&mut ported_results, &[get_order(&game, order)]);
        }
    }
    assert_matches_original("get_order", &oracle_input, &ported_results);
}

/// No unit and each of eight units, alone on their squares, in one stack and in three,
/// given no flag, one, several, flags past the low byte and every flag.
#[test]
fn additional_spotting_matches_the_original() {
    const SPOTTED_UNIT_PATTERN_SALT: usize = 71;
    const UNIT_RECORD_BYTES: usize = 28;
    const UNIT_BELOW_OFFSET: usize = 26;
    const UNITS_BELOW: [[i16; CHAINED_UNIT_COUNT]; 3] = [
        [NO_UNIT; CHAINED_UNIT_COUNT],
        [1, 2, 3, 4, 5, 6, 7, NO_UNIT],
        [3, 0, NO_UNIT, 6, NO_UNIT, 4, NO_UNIT, 2],
    ];
    const FLAGS: [i16; 5] = [0, 0x10, 0xa4, 0x1f00, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for units_below in UNITS_BELOW {
        let mut stacked_game = Game::blank();
        let stacked_units = &mut stacked_game.units.records[..CHAINED_UNIT_COUNT];
        for (index, unit) in stacked_units.iter_mut().enumerate() {
            for (offset, byte) in unit.0.iter_mut().enumerate() {
                *byte = pattern_byte(
                    index * UNIT_RECORD_BYTES + offset,
                    SPOTTED_UNIT_PATTERN_SALT,
                );
            }
            unit.0[UNIT_BELOW_OFFSET..][..2].copy_from_slice(&units_below[index].to_le_bytes());
        }
        for unit_index in NO_UNIT..CHAINED_UNIT_COUNT as i16 {
            for flags in FLAGS {
                extend_with_i16s(&mut oracle_input, &[unit_index, flags]);
                extend_with_i16s(&mut oracle_input, &units_below);
                let mut game = stacked_game.clone();
                additional_spotting(&mut game.units, unit_index, flags);
                for unit in &game.units.records[..CHAINED_UNIT_COUNT] {
                    ported_results.extend(unit.0);
                }
            }
        }
    }
    assert_matches_original("additional_spotting", &oracle_input, &ported_results);
}

/// Every speciality, and the docks' second number for a plain colonist, in a table that
/// holds a pattern.
///
/// Left out: numbers outside the table, which the port refuses.
fn assert_specialty_text_matches(routine: &str, ported_routine: fn(&Game, i16) -> i16) {
    const SPECIALTY_PATTERN_SALT: usize = 73;

    let mut game = Game::blank();
    for (index, specialty) in game.specialties.iter_mut().enumerate() {
        for (offset, byte) in specialty.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * SPECIALTY_RECORD_BYTES + offset,
                SPECIALTY_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for specialty in 0..=SPECIALTY_COUNT as i16 {
        extend_with_i16s(&mut oracle_input, &[specialty]);
        extend_with_i16s(&mut ported_results, &[ported_routine(&game, specialty)]);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn job_name_matches_the_original() {
    assert_specialty_text_matches("job_name", job_name);
}

#[test]
fn job_desc_matches_the_original() {
    assert_specialty_text_matches("job_desc", job_desc);
}

const GOODS_KIND_COUNT: usize = 16;
const BUILDING_BYTE_COUNT: usize = 6;
const NO_BUILDINGS: [u8; BUILDING_BYTE_COUNT] = [0; BUILDING_BYTE_COUNT];

#[derive(Clone, Copy)]
struct JobCase {
    job: i16,
    specialty: i16,
    schooled_specialty: i16,
    school: i16,
    building_of_job: i16,
    colony: i16,
    controls: [i8; EUROPEAN_NATION_COUNT],
    stock: [i16; GOODS_KIND_COUNT],
    buildings: [u8; BUILDING_BYTE_COUNT],
}

impl JobCase {
    const SELECTED_COLONIST: i16 = 1;
    const POPULATION: u8 = 3;
    const COLONY_POPULATION_OFFSET: usize = 31;
    const COLONY_SPECIALTIES_OFFSET: usize = 64;
    const COLONY_BUILDINGS_OFFSET: usize = 132;
    const COLONY_STOCK_OFFSET: usize = 154;
    const SPECIALTY_SCHOOL_OFFSET: usize = 4;
    const JOBS_WITH_A_BUILDING: std::ops::Range<i16> = 0..19;

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(
            &mut input,
            &[
                self.job,
                self.specialty,
                self.schooled_specialty,
                self.school,
                self.building_of_job,
                self.colony,
            ],
        );
        extend_with_i16s(&mut input, &self.controls.map(i16::from));
        extend_with_i16s(&mut input, &self.stock);
        input.extend(self.buildings);
        input
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        game.current.colony_requested = self.colony;
        game.current.colony_record = self.colony as usize;
        game.selected_colonist = JobCase::SELECTED_COLONIST;
        let colony = &mut game.colonies[self.colony as usize].0;
        colony[JobCase::COLONY_POPULATION_OFFSET] = JobCase::POPULATION;
        colony[JobCase::COLONY_SPECIALTIES_OFFSET + JobCase::SELECTED_COLONIST as usize] =
            self.specialty as u8;
        colony[JobCase::COLONY_BUILDINGS_OFFSET..][..BUILDING_BYTE_COUNT]
            .copy_from_slice(&self.buildings);
        for (goods, amount) in self.stock.into_iter().enumerate() {
            colony[JobCase::COLONY_STOCK_OFFSET + 2 * goods..][..2]
                .copy_from_slice(&amount.to_le_bytes());
        }
        game.specialties[self.schooled_specialty as usize].0[JobCase::SPECIALTY_SCHOOL_OFFSET..]
            [..2]
            .copy_from_slice(&self.school.to_le_bytes());
        if JobCase::JOBS_WITH_A_BUILDING.contains(&self.job) {
            game.building_of_job[self.job as usize] = self.building_of_job as u8;
        }
        for (nation_text, control) in game.nation_texts.iter_mut().zip(self.controls) {
            nation_text.set_control(NationControl(control));
        }
        game
    }
}

fn standing(buildings: &[usize]) -> [u8; BUILDING_BYTE_COUNT] {
    let mut building_bits = NO_BUILDINGS;
    for building in buildings {
        building_bits[building / 8] |= 1 << (building % 8);
    }
    building_bits
}

/// Three families of cases. Jobs worked in a building: with no building of their own, with
/// one that stands and with one that does not. The teacher: for colonists of four
/// specialities, the docks' second plain colonist among them, taught in each kind of
/// school and in none, in colonies with and without a college and a university. Jobs a
/// colonist leaves the colony as: for a tradesman, a plain colonist, a missionary and a
/// convert, in colonies whose numbers are those of nations a person plays, of nations the
/// computer plays, of a defeated nation and of no nation,
/// with and without a church, with enough of every kind of equipment, one short of each
/// kind in turn, none, and amounts below nothing.
///
/// Left out: negative jobs, which the port refuses.
#[test]
fn job_available_matches_the_original() {
    const WORKPLACE: usize = 5;
    const ANOTHER_BUILDING: usize = 20;
    const COLLEGE: usize = 13;
    const UNIVERSITY: usize = 14;
    const CHURCH: usize = 37;
    const TEACHER: i16 = 18;
    const HORSES: usize = 8;
    const TOOLS: usize = 14;
    const MUSKETS: usize = 15;
    const USUAL: JobCase = JobCase {
        job: 0,
        specialty: 3,
        schooled_specialty: 3,
        school: 1,
        building_of_job: -1,
        colony: 0,
        controls: [1; EUROPEAN_NATION_COUNT],
        stock: [0; GOODS_KIND_COUNT],
        buildings: NO_BUILDINGS,
    };

    let mut cases = Vec::new();

    for job in [0, 5, 17, TEACHER] {
        for building_of_job in [-1, WORKPLACE as i16] {
            for buildings in [
                standing(&[]),
                standing(&[WORKPLACE]),
                standing(&[ANOTHER_BUILDING]),
                standing(&[WORKPLACE, ANOTHER_BUILDING]),
            ] {
                cases.push(JobCase {
                    job,
                    building_of_job,
                    buildings,
                    ..USUAL
                });
            }
        }
    }

    for (specialty, schooled_specialty) in [(3, 3), (19, 19), (25, 25), (28, 25), (3, 4)] {
        for school in 0..=5 {
            for buildings in [
                standing(&[]),
                standing(&[COLLEGE]),
                standing(&[UNIVERSITY]),
                standing(&[COLLEGE, UNIVERSITY]),
            ] {
                cases.push(JobCase {
                    job: TEACHER,
                    specialty,
                    schooled_specialty,
                    school,
                    buildings,
                    ..USUAL
                });
            }
        }
    }

    let mut stocks = Vec::new();
    let mut enough = [0; GOODS_KIND_COUNT];
    enough[HORSES] = 50;
    enough[TOOLS] = 20;
    enough[MUSKETS] = 50;
    stocks.push(enough);
    for goods in [HORSES, TOOLS, MUSKETS] {
        let mut one_short = enough;
        one_short[goods] -= 1;
        stocks.push(one_short);
    }
    stocks.push([0; GOODS_KIND_COUNT]);
    stocks.push([-1; GOODS_KIND_COUNT]);
    stocks.push([i16::MAX; GOODS_KIND_COUNT]);
    for job in [19, 20, 21, 22, 23, 24, 25, 26, 27, 300] {
        for specialty in [3, 19, 24, 27] {
            for colony in 0..=5 {
                for controls in [[0, 1, 0, 0], [1, 0, 2, 1]] {
                    for buildings in [standing(&[]), standing(&[CHURCH])] {
                        cases.extend(stocks.iter().map(|stock| JobCase {
                            job,
                            specialty,
                            colony,
                            controls,
                            stock: *stock,
                            buildings,
                            ..USUAL
                        }));
                    }
                }
            }
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        oracle_input.extend(case.oracle_input());
        let availability = job_available(&case.game(), case.job);
        extend_with_i16s(&mut ported_results, &[availability as i16]);
    }
    assert_matches_original("job_available", &oracle_input, &ported_results);
}

/// Points before, on, inside and past each edge of four areas: one of some size, one with
/// no width or height, one whose height is below nothing, and one whose far edge is the
/// largest number.
///
/// Left out: areas whose far edge would pass 16 bits, where the oracle's wider `int`
/// decides differently.
#[test]
fn in_box_matches_the_original() {
    const AREAS: [[i16; 4]; 4] = [
        [2, 3, 6, 4],
        [5, 5, 0, 0],
        [-3, 2, 9, -1],
        [32_760, 1, 7, 6],
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for [left, top, width, height] in AREAS {
        let columns = (left - 1..=left + 1).chain(left + width - 1..=left + width);
        for x in columns.chain([i16::MIN, i16::MAX]) {
            let rows = (top - 1..=top + 1).chain(top + height - 1..=top + height);
            for y in rows.chain([i16::MIN, i16::MAX]) {
                extend_with_i16s(&mut oracle_input, &[x, y, left, top, width, height]);
                ported_results.push(u8::from(in_box(x, y, left, top, width, height)));
            }
        }
    }
    assert_matches_original("InBox", &oracle_input, &ported_results);
}

/// Every square from before to past each edge of four views: one of some size, one of a
/// single square, one whose last column and row come before its first, and one that
/// starts below nothing.
#[test]
fn on_screen_matches_the_original() {
    const VIEWS: [MapView; 4] = [
        MapView {
            first_column: 2,
            last_column: 9,
            first_row: 3,
            last_row: 7,
            ..MapView::BLANK
        },
        MapView {
            first_column: 5,
            last_column: 5,
            first_row: 6,
            last_row: 6,
            ..MapView::BLANK
        },
        MapView {
            first_column: 9,
            last_column: 2,
            first_row: 7,
            last_row: 3,
            ..MapView::BLANK
        },
        MapView {
            first_column: -3,
            last_column: 3,
            first_row: -2,
            last_row: 2,
            ..MapView::BLANK
        },
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for view in VIEWS {
        for y in -4..=11 {
            for x in -4..=11 {
                let bounds = [
                    view.first_column,
                    view.last_column,
                    view.first_row,
                    view.last_row,
                ];
                extend_with_i16s(&mut oracle_input, &bounds);
                extend_with_i16s(&mut oracle_input, &[x, y]);
                ported_results.push(u8::from(on_screen(&view, x, y)));
            }
        }
    }
    assert_matches_original("on_screen", &oracle_input, &ported_results);
}

/// Each European nation as the mother country, with two sets of colours.
///
/// Left out: a mother country that is no European nation, which the port refuses.
#[test]
fn revolution_setup_matches_the_original() {
    const HEADER_MOTHER_COUNTRY_OFFSET: usize = 82;
    const COLOURS: [[u8; EUROPEAN_NATION_COUNT]; 2] = [[1, 2, 3, 4], [14, 0, 255, 14]];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colours in COLOURS {
        for mother_country in 0..EUROPEAN_NATION_COUNT as i16 {
            extend_with_i16s(&mut oracle_input, &[mother_country]);
            oracle_input.extend(colours);
            let mut game = Game::blank();
            game.nation_colours = colours;
            set_header_i16(&mut game, HEADER_MOTHER_COUNTRY_OFFSET, mother_country);
            revolution_setup(&mut game);
            ported_results.extend(game.nation_colours);
        }
    }
    assert_matches_original("revolution_setup", &oracle_input, &ported_results);
}

const NATION_FATHER_BITS_OFFSET: usize = 7;

/// A table of founding fathers in which each father's category is its number's remainder
/// by `category_count`, and its weight is nothing in one century of three.
fn fathers_in_categories(category_count: usize) -> [Father; FATHER_COUNT] {
    const FATHER_CATEGORY_OFFSET: usize = 2;
    const FATHER_WEIGHTS_OFFSET: usize = 3;
    const CENTURY_COUNT: usize = 3;

    std::array::from_fn(|number| {
        let mut father = Father::BLANK;
        father.0[FATHER_CATEGORY_OFFSET] = (number % category_count) as u8;
        for century in 0..CENTURY_COUNT {
            let weight = if (number + century).is_multiple_of(3) {
                0
            } else {
                (number + century + 1) as u8
            };
            father.0[FATHER_WEIGHTS_OFFSET + century] = weight;
        }
        father
    })
}

/// Each European nation and two native ones, with none, some and all of the founding
/// fathers, asked about every category the table holds, one it does not, and one whose low
/// byte is a category's, in a year of each century and the first year of the second and
/// third. The table gives each father a category by its number and a weight of nothing in
/// one century of three.
#[test]
fn avail_of_father_matches_the_original() {
    const CATEGORY_COUNT: usize = 5;
    const FATHER_BITS: [[u8; 4]; 3] = [[0; 4], [0x55, 0xaa, 0x0f, 0x01], [0xff; 4]];
    const YEARS: [i16; 5] = [1500, 1600, 1650, 1700, 1800];

    let mut game = Game::blank();
    game.fathers = fathers_in_categories(CATEGORY_COUNT);
    let father_table: Vec<u8> = game.fathers.iter().flat_map(|father| father.0).collect();

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for father_bits in FATHER_BITS {
        for nation in 0..6 {
            if (nation as usize) < EUROPEAN_NATION_COUNT {
                game.nations[nation as usize].0[NATION_FATHER_BITS_OFFSET..][..4]
                    .copy_from_slice(&father_bits);
            }
            for year in YEARS {
                set_header_i16(&mut game, HEADER_YEAR_OFFSET, year);
                for category in (-1..=CATEGORY_COUNT as i16).chain([0x102]) {
                    extend_with_i16s(&mut oracle_input, &[nation, category, year]);
                    oracle_input.extend(father_bits);
                    oracle_input.extend(&father_table);
                    let available = avail_of_father(&game, nation, category);
                    extend_with_i16s(&mut ported_results, &[available]);
                }
            }
        }
    }
    assert_matches_original("avail_of_father", &oracle_input, &ported_results);
}

/// Each European nation with none, some and all of the founding fathers marked as its own,
/// and with fewer fathers than there are, exactly as many and more; in a year of each
/// century; with tables that spread the fathers over five categories, over three, so that
/// two categories have none, and over one.
///
/// Left out: nations that are not European, whose count of fathers the port refuses to
/// read from outside the table of nations.
#[test]
fn best_freedom_matches_the_original() {
    const FATHER_BITS: [[u8; 4]; 4] = [
        [0; 4],
        [0x55, 0xaa, 0x0f, 0x01],
        [0x1f, 0x00, 0xe0, 0x01],
        [0xff; 4],
    ];
    const YEARS: [i16; 3] = [1500, 1650, 1700];
    const FATHER_COUNTS: [u8; 4] = [0, 24, 25, 255];
    const CATEGORY_COUNTS: [usize; 3] = [5, 3, 1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for category_count in CATEGORY_COUNTS {
        let mut game = Game::blank();
        game.fathers = fathers_in_categories(category_count);
        let father_table: Vec<u8> = game.fathers.iter().flat_map(|father| father.0).collect();
        for father_bits in FATHER_BITS {
            for nation in 0..EUROPEAN_NATION_COUNT as i16 {
                let nation_record = &mut game.nations[nation as usize].0;
                nation_record[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&father_bits);
                for father_count in FATHER_COUNTS {
                    game.nations[nation as usize].0[NATION_FATHER_COUNT_OFFSET] = father_count;
                    for year in YEARS {
                        set_header_i16(&mut game, HEADER_YEAR_OFFSET, year);
                        const NOT_USED: i16 = 0;
                        extend_with_i16s(&mut oracle_input, &[nation, NOT_USED, year]);
                        oracle_input.extend(father_bits);
                        oracle_input.extend(&father_table);
                        extend_with_i16s(&mut oracle_input, &[i16::from(father_count)]);
                        let category = best_freedom(&game, nation);
                        extend_with_i16s(&mut ported_results, &[category]);
                    }
                }
            }
        }
    }
    assert_matches_original("best_freedom", &oracle_input, &ported_results);
}

/// Points before, on and past each edge of three areas: one of some size, one of a single
/// point, and one whose right and bottom edges come before its left and top.
#[test]
fn in_rect_matches_the_original() {
    const AREAS: [Rect; 3] = [
        Rect {
            left: 2,
            top: 3,
            right: 8,
            bottom: 6,
        },
        Rect {
            left: -4,
            top: 5,
            right: -4,
            bottom: 5,
        },
        Rect {
            left: 8,
            top: 6,
            right: 2,
            bottom: 3,
        },
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for area in AREAS {
        for y in (-6..=10).chain([i16::MIN, i16::MAX]) {
            for x in (-6..=10).chain([i16::MIN, i16::MAX]) {
                let edges = [area.left, area.top, area.right, area.bottom];
                extend_with_i16s(&mut oracle_input, &edges);
                extend_with_i16s(&mut oracle_input, &[x, y]);
                ported_results.push(u8::from(in_rect(&area, x, y)));
            }
        }
    }
    assert_matches_original("InRect", &oracle_input, &ported_results);
}

/// Every distance up to four squares each way, and some far ones, for each reach the
/// routine knows and numbers it does not.
///
/// Left out: the lowest number as a distance, which has no magnitude in 16 bits, and
/// distances whose magnitudes add up past 16 bits.
#[test]
fn on_colony_map_matches_the_original() {
    const REACHES: [i16; 7] = [-1, 0, 1, 2, 3, 4, 300];

    let distances = (-4..=4).chain([-16_000, 16_000, 300]);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for column_distance in distances.clone() {
        for row_distance in distances.clone() {
            for reach in REACHES {
                extend_with_i16s(&mut oracle_input, &[column_distance, row_distance, reach]);
                let is_within_reach = on_colony_map(column_distance, row_distance, reach);
                ported_results.push(u8::from(is_within_reach));
            }
        }
    }
    assert_matches_original("on_colony_map", &oracle_input, &ported_results);
}

/// Every building of every colony that holds a pattern, with no building built up into
/// another, with lines of three, and with one line through every building.
///
/// Left out: negative buildings, whose record the port refuses to read from before the
/// table.
#[test]
fn colony_building_level_matches_the_original() {
    const LEVELLED_COLONY_COUNT: usize = 4;
    const LEVELLED_COLONY_PATTERN_SALT: usize = 79;
    const COLONY_RECORD_BYTES: usize = 202;
    const BUILDING_COUNT: usize = 42;
    const BUILDING_GREATER_OFFSET: usize = 4;
    const NO_BUILDING: i8 = -1;

    let lines: [[i8; BUILDING_COUNT]; 3] = [
        [NO_BUILDING; BUILDING_COUNT],
        std::array::from_fn(|building| {
            if building % 3 == 2 {
                NO_BUILDING
            } else {
                building as i8 + 1
            }
        }),
        std::array::from_fn(|building| {
            if building == BUILDING_COUNT - 1 {
                NO_BUILDING
            } else {
                building as i8 + 1
            }
        }),
    ];
    let mut game = Game::blank();
    for (index, colony) in game.colonies[..LEVELLED_COLONY_COUNT]
        .iter_mut()
        .enumerate()
    {
        assert_eq!(colony.0.len(), COLONY_RECORD_BYTES);
        for (offset, byte) in colony.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * COLONY_RECORD_BYTES + offset,
                LEVELLED_COLONY_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for greater_buildings in lines {
        for (building, greater_building) in greater_buildings.into_iter().enumerate() {
            game.buildings[building].0[BUILDING_GREATER_OFFSET] = greater_building as u8;
        }
        for colony in 0..LEVELLED_COLONY_COUNT as i16 {
            for building in 0..BUILDING_COUNT as i16 {
                oracle_input.extend(greater_buildings.map(|greater| greater as u8));
                extend_with_i16s(&mut oracle_input, &[colony, building]);
                let level = colony_building_level(&game, colony, building);
                extend_with_i16s(&mut ported_results, &[level]);
            }
        }
    }
    assert_matches_original("colony_building_level", &oracle_input, &ported_results);
}

/// Every unit of each square and "no unit", with no kind carried as a passenger, every
/// kind, the land kinds alone, and two kinds of which the square has several units.
#[test]
fn passenger_matches_the_original() {
    const UNIT_TYPE_FLAGS_OFFSET: usize = 13;
    const CARRIED_AS_PASSENGER: u8 = 0x40;
    const NOT_USED: i16 = 0;

    let flags_of_kinds: [[u8; UNIT_TYPE_COUNT]; 4] = [
        [!CARRIED_AS_PASSENGER; UNIT_TYPE_COUNT],
        [0xff; UNIT_TYPE_COUNT],
        std::array::from_fn(|kind| if kind < 13 { CARRIED_AS_PASSENGER } else { 0 }),
        std::array::from_fn(|kind| {
            if kind == 0 || kind == 12 {
                CARRIED_AS_PASSENGER | 0x01
            } else {
                0x01
            }
        }),
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for square_units in &SQUARES {
        for flags in flags_of_kinds {
            let mut game = game_with_square(square_units);
            for (kind, kind_flags) in flags.into_iter().enumerate() {
                game.unit_types[kind].0[UNIT_TYPE_FLAGS_OFFSET] = kind_flags;
            }
            for unit_index in NO_UNIT..CHAINED_UNIT_COUNT as i16 {
                let mut case_input = Vec::new();
                for (unit_above, unit_below, kind) in square_units {
                    let links_and_kind = [*unit_above, *unit_below, i16::from(*kind)];
                    extend_with_i16s(&mut case_input, &links_and_kind);
                }
                case_input.extend(flags);
                case_input.extend((0..UNIT_TYPE_COUNT).map(icon_of_kind));
                extend_with_i16s(&mut case_input, &[unit_index, NOT_USED]);
                oracle_input.extend(case_input);
                extend_with_i16s(&mut ported_results, &[passenger(&game, unit_index)]);
            }
        }
    }
    assert_matches_original("passenger", &oracle_input, &ported_results);
}

/// Each edge of an area before, on, inside and past the part of the map shown, and at the
/// ends of what 16 bits hold; the part shown lies the right way round and crossed.
#[test]
fn conform_to_view_matches_the_original() {
    const VIEWS: [MapView; 2] = [
        MapView {
            first_column: 2,
            last_column: 9,
            first_row: 3,
            last_row: 7,
            ..MapView::BLANK
        },
        MapView {
            first_column: 9,
            last_column: 2,
            first_row: 7,
            last_row: 3,
            ..MapView::BLANK
        },
    ];
    const EDGES: [i16; 8] = [i16::MIN, -3, 2, 3, 5, 9, 12, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for view in VIEWS {
        for first_column in EDGES {
            for first_row in EDGES {
                for last_column in EDGES {
                    for last_row in EDGES {
                        let shown = [
                            view.first_column,
                            view.last_column,
                            view.first_row,
                            view.last_row,
                        ];
                        let mut area = [first_column, first_row, last_column, last_row];
                        extend_with_i16s(&mut oracle_input, &shown);
                        extend_with_i16s(&mut oracle_input, &area);
                        let [left, top, right, bottom] = &mut area;
                        conform_to_view(&view, left, top, right, bottom);
                        extend_with_i16s(&mut ported_results, &area);
                    }
                }
            }
        }
    }
    assert_matches_original("ConformToView", &oracle_input, &ported_results);
}

/// Each European nation and two native ones, with none, some and all of the founding
/// fathers, asked about every category the table holds, one it does not, and one whose low
/// byte is a category's.
#[test]
fn count_fathers_owned_matches_the_original() {
    const CATEGORY_COUNT: usize = 5;
    const FATHER_BITS: [[u8; 4]; 3] = [[0; 4], [0x55, 0xaa, 0x0f, 0x01], [0xff; 4]];
    const NOT_USED: i16 = 0;

    let mut game = Game::blank();
    game.fathers = fathers_in_categories(CATEGORY_COUNT);
    let father_table: Vec<u8> = game.fathers.iter().flat_map(|father| father.0).collect();

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for father_bits in FATHER_BITS {
        for nation in 0..6 {
            if (nation as usize) < EUROPEAN_NATION_COUNT {
                game.nations[nation as usize].0[NATION_FATHER_BITS_OFFSET..][..4]
                    .copy_from_slice(&father_bits);
            }
            for category in (-1..=CATEGORY_COUNT as i16).chain([0x102]) {
                extend_with_i16s(&mut oracle_input, &[nation, category, NOT_USED]);
                oracle_input.extend(father_bits);
                oracle_input.extend(&father_table);
                let owned = count_fathers_owned(&game, nation, category);
                extend_with_i16s(&mut ported_results, &[owned]);
            }
        }
    }
    assert_matches_original("count_fathers_owned", &oracle_input, &ported_results);
}

/// Each European nation and two native ones, with none, some and all of the founding
/// fathers, asked about every father, "no father", and numbers past the fathers that
/// reach the bytes after them in the nation's record.
#[test]
fn nation_flag_is_clear_matches_the_original() {
    const FATHER_BITS: [[u8; 4]; 3] = [[0; 4], [0x55, 0xaa, 0x0f, 0x01], [0xff; 4]];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for father_bits in FATHER_BITS {
        for nation in 0..6 {
            if (nation as usize) < EUROPEAN_NATION_COUNT {
                game.nations[nation as usize].0[NATION_FATHER_BITS_OFFSET..][..4]
                    .copy_from_slice(&father_bits);
            }
            for father in -3..64 {
                extend_with_i16s(&mut oracle_input, &[nation, father]);
                oracle_input.extend(father_bits);
                let is_clear = nation_flag_is_clear(&game.nations, nation, father);
                extend_with_i16s(&mut ported_results, &[i16::from(is_clear)]);
            }
        }
    }
    assert_matches_original("nation_flag_is_clear", &oracle_input, &ported_results);
}

/// An area that starts before, at, inside and past the part of the map shown, with no
/// size, a size below nought, and sizes that end inside the part shown and past it; the
/// part shown lies the right way round and crossed.
///
/// Left out: starts and sizes near the ends of what 16 bits hold, whose sums wrap in the
/// 1995 program and not in the oracle's wider `int`.
#[test]
fn conform_to_view_size_matches_the_original() {
    const VIEWS: [MapView; 2] = [
        MapView {
            first_column: 2,
            last_column: 9,
            first_row: 3,
            last_row: 7,
            ..MapView::BLANK
        },
        MapView {
            first_column: 9,
            last_column: 2,
            first_row: 7,
            last_row: 3,
            ..MapView::BLANK
        },
    ];
    const STARTS: [i16; 8] = [-300, -3, 2, 3, 5, 9, 12, 300];
    const SIZES: [i16; 7] = [-5, 0, 1, 3, 6, 20, 400];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for view in VIEWS {
        for first_column in STARTS {
            for first_row in STARTS {
                for columns in SIZES {
                    for rows in SIZES {
                        let shown = [
                            view.first_column,
                            view.last_column,
                            view.first_row,
                            view.last_row,
                        ];
                        let mut area = [first_column, first_row, columns, rows];
                        extend_with_i16s(&mut oracle_input, &shown);
                        extend_with_i16s(&mut oracle_input, &area);
                        let [x, y, width, height] = &mut area;
                        conform_to_view_size(&view, x, y, width, height);
                        extend_with_i16s(&mut ported_results, &area);
                    }
                }
            }
        }
    }
    assert_matches_original("ConformToViewSize", &oracle_input, &ported_results);
}
