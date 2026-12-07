//! The ported routines for what a colony makes and uses of each kind of goods, for orders
//! given to every unit on a square, and some small ones beside them, give the same results
//! as the original ones.

use colonization_rules::cash_flow::{
    ai_sell, analyze_cash_flow, cargo_free, factory_cash_flow, needs_a_building, net_cargo_change,
    simple_cash_flow, BUILD_NEED_RECORD_BYTES, TALLIED_GOODS_COUNT,
};
use colonization_rules::colony_facts::build_me_a;
use colonization_rules::colony_people::collect_stats_1;
use colonization_rules::game::{Game, SPECIALTY_TALLY_COUNT};
use colonization_rules::independence::anti_revolution;
use colonization_rules::pickup::{
    add_pickup, clear_pickup, push_pickup, Pickup, PICKUP_COUNT, PICKUP_RECORD_BYTES,
};
use colonization_rules::stack::{issue_stack_orders, unspot_stack};
use original_check::{assert_matches_original, pattern_byte};

const UNIT_RECORD_BYTES: usize = 28;
const UNIT_KIND_OFFSET: usize = 2;
const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
const UNIT_SPECIALTY_OFFSET: usize = 23;
const UNIT_ABOVE_OFFSET: usize = 24;
const UNIT_BELOW_OFFSET: usize = 26;
const COLONY_RECORD_BYTES: usize = 202;
const COLONY_NATION_OFFSET: usize = 26;
const COLONY_STATUS_OFFSET: usize = 28;
const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_SPECIALTIES_OFFSET: usize = 64;
const COLONY_BUILDING_BITS_OFFSET: usize = 132;
const COLONY_STOCK_OFFSET: usize = 154;
const BUILDING_GREATER_OFFSET: usize = 4;
const BUILD_NEED_BUILDING_OFFSET: usize = 0;
const BUILD_NEED_GOODS_OFFSET: usize = 2;
const HEADER_UNIT_COUNT_OFFSET: usize = 28;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;

/// Match `oracle/groups/supply_and_stacks.c`.
const CONSUMPTION_BEFORE: i16 = 100;
const DEFICIT_BEFORE: i16 = 200;
const SHORTFALL_BEFORE: i16 = 300;
const SUPPLIED_COLONY_COUNT: usize = 3;
const SUPPLIED_COLONY_PATTERN_SALT: usize = 233;
const OTHER_SHORTFALLS: i16 = 1000;
const NOTE_BEFORE: i16 = -77;
const BUILDING_BITS_BYTE_COUNT: usize = 6;
const BUILDING_COUNT: usize = 42;
const BUILD_NEED_PATTERN_SALT: usize = 239;
const STACKED_UNIT_COUNT: usize = 8;
const UNIT_TYPE_COUNT: usize = 24;
const COLONY_CURRENT_BEFORE: usize = 2;

/// Not part of any table the original fills: tells the test's own patterns apart.
const STACKED_UNIT_PATTERN_SALT: usize = 241;
const PICKUP_PATTERN_SALTS: [usize; 2] = [251, 257];

const TOOLS: usize = 14;
const MUSKETS: usize = 15;
const NO_UNIT: i16 = -1;

type BuildingBits = [u8; BUILDING_BITS_BYTE_COUNT];

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn game_with_supplied_colonies() -> Game {
    let mut game = Game::blank();
    for (colony, record) in game.colonies[..SUPPLIED_COLONY_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                colony * COLONY_RECORD_BYTES + offset,
                SUPPLIED_COLONY_PATTERN_SALT,
            );
        }
    }
    game
}

/// Puts an amount where the colony keeps its stock of a kind of goods, or where it would if
/// it stocked that kind.
fn put_in_stock(game: &mut Game, colony_record: usize, goods: i16, amount: i16) {
    let offset = COLONY_STOCK_OFFSET + goods as usize * 2;
    game.colonies[colony_record].0[offset..offset + 2].copy_from_slice(&amount.to_le_bytes());
}

fn building_bits_with(buildings: &[usize]) -> BuildingBits {
    let mut bits = [0; BUILDING_BITS_BYTE_COUNT];
    for building in buildings {
        bits[building / 8] |= 1 << (building % 8);
    }
    bits
}

fn give_buildings(game: &mut Game, colony: usize, bits: &BuildingBits) {
    game.colonies[colony].0[COLONY_BUILDING_BITS_OFFSET..][..BUILDING_BITS_BYTE_COUNT]
        .copy_from_slice(bits);
}

/// The first kind of goods, one in the middle and the last tallied, with every pairing of
/// amounts made, used and in stock that are negative, nothing, small and large.
///
/// Left out: amounts whose sums or differences leave sixteen bits, where the original's
/// arithmetic and the oracle's differ.
#[test]
fn analyze_cash_flow_matches_the_original() {
    const GOODS: [i16; 3] = [0, 7, 19];
    const AMOUNTS: [i16; 7] = [-300, -1, 0, 1, 5, 100, 3000];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for goods in GOODS {
        for production in AMOUNTS {
            for used in AMOUNTS {
                for stock in AMOUNTS {
                    extend_with_i16s(&mut oracle_input, &[goods, production, used, stock]);
                    let mut game = Game::blank();
                    for entry in 0..TALLIED_GOODS_COUNT {
                        game.cash_flow.consumption[entry] = CONSUMPTION_BEFORE + entry as i16;
                        game.cash_flow.deficit[entry] = DEFICIT_BEFORE + entry as i16;
                        game.cash_flow.shortfall[entry] = SHORTFALL_BEFORE + entry as i16;
                    }
                    analyze_cash_flow(&mut game, goods, production, used, stock);
                    extend_with_i16s(&mut ported_results, &game.cash_flow.consumption);
                    extend_with_i16s(&mut ported_results, &game.cash_flow.deficit);
                    extend_with_i16s(&mut ported_results, &game.cash_flow.shortfall);
                }
            }
        }
    }
    assert_matches_original("analyze_cash_flow", &oracle_input, &ported_results);
}

/// Left out of the comparison: a kind of goods past the twenty tallied, which the port
/// refuses.
#[test]
#[should_panic(expected = "analyze_cash_flow")]
fn goods_past_the_tallied_kinds_have_no_cash_flow() {
    analyze_cash_flow(&mut Game::blank(), TALLIED_GOODS_COUNT as i16, 0, 0, 0);
}

/// Kinds of goods the colony stocks and kinds it only tallies, used, made and stocked in
/// amounts that leave more, the same and less than is used, in the first colony and another.
#[test]
fn cargo_free_matches_the_original() {
    const GOODS: [i16; 5] = [0, 5, 15, 16, 19];
    const USED: [i16; 4] = [0, 5, -3, 200];
    const MADE: [i16; 3] = [0, 5, 190];
    const STOCKED: [i16; 4] = [0, 1, 10, -10];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for goods in GOODS {
        for used in USED {
            for made in MADE {
                for stocked in STOCKED {
                    for colony_record in [0, 2] {
                        extend_with_i16s(
                            &mut oracle_input,
                            &[goods, used, made, stocked, colony_record as i16],
                        );
                        let mut game = game_with_supplied_colonies();
                        game.current.colony_record = colony_record;
                        game.cash_flow.consumption[goods as usize] = used;
                        game.cash_flow.production[goods as usize] = made;
                        put_in_stock(&mut game, colony_record, goods, stocked);
                        ported_results.push(u8::from(cargo_free(&game, goods)));
                    }
                }
            }
        }
    }
    assert_matches_original("cargo_free", &oracle_input, &ported_results);
}

/// Goods made from nothing, from the first kind, from themselves and from the last kind;
/// making more than is used, the same and less; short of what they are made from by
/// nothing, something and a negative amount; with the shortfall noted and not.
#[test]
fn net_cargo_change_matches_the_original() {
    const GOODS: [i16; 3] = [0, 6, 19];
    const MADE: [i16; 3] = [0, 12, -4];
    const USED: [i16; 3] = [0, 5, 30];
    const INPUTS: [i8; 5] = [-1, -128, 0, 6, 19];
    const SHORTFALLS: [i16; 3] = [0, 7, -2];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for goods in GOODS {
        for made in MADE {
            for used in USED {
                for input in INPUTS {
                    for shortfall in SHORTFALLS {
                        for is_noted in [false, true] {
                            extend_with_i16s(
                                &mut oracle_input,
                                &[
                                    goods,
                                    made,
                                    used,
                                    i16::from(input),
                                    shortfall,
                                    i16::from(is_noted),
                                ],
                            );
                            let mut game = Game::blank();
                            game.goods_input = [-1; TALLIED_GOODS_COUNT];
                            game.cash_flow.shortfall =
                                std::array::from_fn(|entry| OTHER_SHORTFALLS + entry as i16);
                            game.cash_flow.production[goods as usize] = made;
                            game.cash_flow.consumption[goods as usize] = used;
                            game.goods_input[goods as usize] = input;
                            if input >= 0 {
                                game.cash_flow.shortfall[input as usize] = shortfall;
                            }
                            let mut note = NOTE_BEFORE;
                            let change =
                                net_cargo_change(&game, goods, is_noted.then_some(&mut note));
                            extend_with_i16s(&mut ported_results, &[change, note]);
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("net_cargo_change", &oracle_input, &ported_results);
}

/// Every kind of goods, the numbers on either side of them and one whose low byte is
/// food's; in a colony with no building, an armory only and every building but an armory;
/// making tools, muskets, both and neither, a negative amount counting as some.
#[test]
fn ai_sell_matches_the_original() {
    const ARMORY: usize = 3;
    const GOODS_WITH_THE_LOW_BYTE_OF_FOOD: i16 = 0x100;

    let every_building_but_an_armory: BuildingBits = [0xf7, 0xff, 0xff, 0xff, 0xff, 0xff];
    let buildings = [
        building_bits_with(&[]),
        building_bits_with(&[ARMORY]),
        every_building_but_an_armory,
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for goods in (-1..=20).chain([GOODS_WITH_THE_LOW_BYTE_OF_FOOD]) {
        for colony in [0, 1] {
            for building_bits in buildings {
                for tools_made in [0, 1, -1] {
                    for muskets_made in [0, 2] {
                        oracle_input.extend(building_bits);
                        extend_with_i16s(
                            &mut oracle_input,
                            &[goods, colony as i16, tools_made, muskets_made],
                        );
                        let mut game = game_with_supplied_colonies();
                        game.current.colony_requested = colony as i16;
                        give_buildings(&mut game, colony, &building_bits);
                        game.cash_flow.production[TOOLS] = tools_made;
                        game.cash_flow.production[MUSKETS] = muskets_made;
                        ported_results.push(u8::from(ai_sell(&game, goods)));
                    }
                }
            }
        }
    }
    assert_matches_original("ai_sell", &oracle_input, &ported_results);
}

/// The first need and the last, for a line of three buildings built up to each level and
/// with only its last building standing, and for a building that is not built up; goods
/// the colony stocks and a kind it only tallies; made in amounts on either side of each
/// level's and a negative one; stocked on either side of a hundred; with the colony asked
/// for and the current record the same and different.
#[test]
fn needs_a_building_matches_the_original() {
    const LINE: [usize; 3] = [3, 4, 5];
    const BUILDING_NOT_BUILT_UP: usize = 7;
    const NO_GREATER_BUILDING: i8 = -1;
    const GOODS: [i16; 3] = [0, 14, 17];
    const MADE: [i16; 6] = [0, 2, 3, 7, 8, -1];
    const STOCKED: [i16; 3] = [0, 99, 100];
    const COLONY_ASKED_FOR_AND_RECORD: [(usize, usize); 2] = [(0, 0), (1, 2)];

    let mut greater_buildings = [NO_GREATER_BUILDING; BUILDING_COUNT];
    greater_buildings[LINE[0]] = LINE[1] as i8;
    greater_buildings[LINE[1]] = LINE[2] as i8;
    let buildings_standing = [
        building_bits_with(&[]),
        building_bits_with(&LINE[..1]),
        building_bits_with(&LINE[..2]),
        building_bits_with(&LINE),
        building_bits_with(&LINE[2..]),
        building_bits_with(&[BUILDING_NOT_BUILT_UP]),
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for need in [0, 5] {
        for building in [LINE[0], BUILDING_NOT_BUILT_UP] {
            for building_bits in buildings_standing {
                for goods in GOODS {
                    for made in MADE {
                        for stocked in STOCKED {
                            for (colony_asked_for, colony_record) in COLONY_ASKED_FOR_AND_RECORD {
                                oracle_input.extend(greater_buildings.map(|greater| greater as u8));
                                oracle_input.extend(building_bits);
                                extend_with_i16s(
                                    &mut oracle_input,
                                    &[
                                        need,
                                        building as i16,
                                        goods,
                                        made,
                                        stocked,
                                        colony_asked_for as i16,
                                        colony_record as i16,
                                    ],
                                );
                                let mut game = game_with_supplied_colonies();
                                for (entry, build_need) in game.build_needs.iter_mut().enumerate() {
                                    for (offset, byte) in build_need.0.iter_mut().enumerate() {
                                        *byte = pattern_byte(
                                            entry * BUILD_NEED_RECORD_BYTES + offset,
                                            BUILD_NEED_PATTERN_SALT,
                                        );
                                    }
                                }
                                for (record, greater) in
                                    game.buildings.iter_mut().zip(greater_buildings)
                                {
                                    record.0[BUILDING_GREATER_OFFSET] = greater as u8;
                                }
                                let build_need = &mut game.build_needs[need as usize];
                                build_need.0[BUILD_NEED_BUILDING_OFFSET] = building as u8;
                                build_need.0[BUILD_NEED_GOODS_OFFSET] = goods as u8;
                                game.cash_flow.production[goods as usize] = made;
                                game.current.colony_requested = colony_asked_for as i16;
                                game.current.colony_record = colony_record;
                                put_in_stock(&mut game, colony_record, goods, stocked);
                                give_buildings(&mut game, colony_asked_for, &building_bits);
                                ported_results.push(u8::from(needs_a_building(&game, need)));
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("needs_a_building", &oracle_input, &ported_results);
}

/// Left out of the comparison: a need past the six there are, which the port refuses.
#[test]
#[should_panic(expected = "needs_a_building")]
fn there_is_no_seventh_need() {
    needs_a_building(&Game::blank(), 6);
}

/// The first units, patterned, standing in the given stacks, each listed from the top.
fn game_with_stacks(stacks: &[&[usize]]) -> Game {
    let mut game = Game::blank();
    for (unit, record) in game.units.records[..STACKED_UNIT_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            *byte = pattern_byte(unit * UNIT_RECORD_BYTES + offset, STACKED_UNIT_PATTERN_SALT);
        }
    }
    for stack in stacks {
        for (place, unit) in stack.iter().enumerate() {
            let above = place
                .checked_sub(1)
                .map_or(NO_UNIT, |above| stack[above] as i16);
            let below = stack.get(place + 1).map_or(NO_UNIT, |below| *below as i16);
            let record = &mut game.units.records[*unit].0;
            record[UNIT_ABOVE_OFFSET..][..2].copy_from_slice(&above.to_le_bytes());
            record[UNIT_BELOW_OFFSET..][..2].copy_from_slice(&below.to_le_bytes());
        }
    }
    game
}

fn stacked_units_of(game: &Game) -> Vec<u8> {
    game.units.records[..STACKED_UNIT_COUNT]
        .iter()
        .flat_map(|unit| unit.0)
        .collect()
}

/// Units standing in stacks of three, two and one, and all in one stack out of order.
fn stack_arrangements() -> [Game; 2] {
    [
        game_with_stacks(&[&[0, 1, 2], &[3], &[4, 5], &[6], &[7]]),
        game_with_stacks(&[&[5, 2, 7, 0, 3, 6, 1, 4]]),
    ]
}

/// Each unit of each arrangement of stacks, and "no unit".
#[test]
fn unspot_stack_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for arrangement in stack_arrangements() {
        for unit in NO_UNIT..STACKED_UNIT_COUNT as i16 {
            oracle_input.extend(stacked_units_of(&arrangement));
            extend_with_i16s(&mut oracle_input, &[unit]);
            let mut game = arrangement.clone();
            unspot_stack(&mut game, unit);
            ported_results.extend(stacked_units_of(&game));
        }
    }
    assert_matches_original("unspot_stack", &oracle_input, &ported_results);
}

/// Each unit of each arrangement of stacks, and "no unit", given no orders, two kinds of
/// orders and a number of which only the low byte is kept.
#[test]
fn issue_stack_orders_matches_the_original() {
    const ORDERS: [i16; 4] = [0, 1, 11, 0x1fe];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for arrangement in stack_arrangements() {
        for unit in NO_UNIT..STACKED_UNIT_COUNT as i16 {
            for orders in ORDERS {
                oracle_input.extend(stacked_units_of(&arrangement));
                extend_with_i16s(&mut oracle_input, &[unit, orders]);
                let mut game = arrangement.clone();
                issue_stack_orders(&mut game, unit, orders);
                ported_results.extend(stacked_units_of(&game));
            }
        }
    }
    assert_matches_original("issue_stack_orders", &oracle_input, &ported_results);
}

/// Each of the first colonies current, its status holding no flag, the top one, every other
/// and all; with numbers that bring the result to either side of nothing and of both ends
/// of a signed byte, and the ends of sixteen bits.
#[test]
fn build_me_a_matches_the_original() {
    const NUMBERS: [i16; 10] = [0, 1, 96, 97, 224, 225, -31, -32, i16::MAX, i16::MIN];
    const STATUSES: [u8; 4] = [0x00, 0x80, 0x7f, 0xff];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony_record in 0..SUPPLIED_COLONY_COUNT {
        for (number, status) in NUMBERS.into_iter().zip(STATUSES.into_iter().cycle()) {
            extend_with_i16s(
                &mut oracle_input,
                &[colony_record as i16, number, i16::from(status)],
            );
            let mut game = game_with_supplied_colonies();
            game.current.colony_record = colony_record;
            game.colonies[colony_record].0[COLONY_STATUS_OFFSET] = status;
            let result = build_me_a(&mut game, number);
            extend_with_i16s(&mut ported_results, &[i16::from(result)]);
            ported_results.extend(
                game.colonies[..SUPPLIED_COLONY_COUNT]
                    .iter()
                    .flat_map(|colony| colony.0),
            );
        }
    }
    assert_matches_original("build_me_a", &oracle_input, &ported_results);
}

/// Two patterned lists, with room made at every place and at the two numbers past the last
/// place that moves, which move nothing.
#[test]
fn push_pickup_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for salt in PICKUP_PATTERN_SALTS {
        let pickups: [Pickup; PICKUP_COUNT] = std::array::from_fn(|entry| {
            Pickup(std::array::from_fn(|offset| {
                pattern_byte(entry * PICKUP_RECORD_BYTES + offset, salt)
            }))
        });
        for place in 0..=PICKUP_COUNT as i16 {
            oracle_input.extend(pickups.iter().flat_map(|pickup| pickup.0));
            extend_with_i16s(&mut oracle_input, &[place]);
            let mut pushed = pickups;
            push_pickup(&mut pushed, place);
            ported_results.extend(pushed.iter().flat_map(|pickup| pickup.0));
        }
    }
    assert_matches_original("push_pickup", &oracle_input, &ported_results);
}

/// Left out of the comparison: a negative place, which would move the entry before the
/// list.
#[test]
#[should_panic(expected = "push_pickup")]
fn no_room_is_made_before_the_list() {
    push_pickup(&mut [Pickup::BLANK; PICKUP_COUNT], -1);
}

const PICKUP_VALUE_OFFSET: usize = 2;

/// A list whose entries are worth less and less, with the last `empty_count` places empty.
fn ranked_pickups(empty_count: usize) -> [Pickup; PICKUP_COUNT] {
    std::array::from_fn(|place| {
        let is_empty = place >= PICKUP_COUNT - empty_count;
        let colony: i16 = if is_empty { -1 } else { place as i16 * 2 };
        let value: i16 = 1000 - 60 * place as i16;
        let mut pickup = Pickup([0, 0, 0, 0, place as u8 + 1, 0x90 + place as u8]);
        pickup.0[..2].copy_from_slice(&colony.to_le_bytes());
        pickup.0[PICKUP_VALUE_OFFSET..][..2].copy_from_slice(&value.to_le_bytes());
        pickup
    })
}

fn pickup_bytes(pickups: &[Pickup; PICKUP_COUNT]) -> Vec<u8> {
    pickups.iter().flat_map(|pickup| pickup.0).collect()
}

/// In ranked lists with empty places at the end, a full one and a patterned one: a colony
/// worth more than any, as much as one in the middle, a little more than it, less than
/// any, and a negative amount; with loads and troops of which only the low byte is kept, and negative ones.
#[test]
fn add_pickup_matches_the_original() {
    const NEW_PICKUPS: [(i16, i16, i16, i16); 8] = [
        (46, 600, -2, -2),
        (40, 2000, 3, 0),
        (41, 700, 1, 2),
        (42, 701, -1, 0x1ff),
        (43, 50, 0x105, 7),
        (44, -5, 2, 2),
        (-3, 500, 1, 1),
        (45, i16::MIN, 0, 0),
    ];

    let patterned: [Pickup; PICKUP_COUNT] = std::array::from_fn(|entry| {
        Pickup(std::array::from_fn(|offset| {
            pattern_byte(
                entry * PICKUP_RECORD_BYTES + offset,
                PICKUP_PATTERN_SALTS[0],
            )
        }))
    });
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for pickups in [
        ranked_pickups(4),
        ranked_pickups(0),
        ranked_pickups(16),
        patterned,
    ] {
        for (colony, value, loads, troops) in NEW_PICKUPS {
            oracle_input.extend(pickup_bytes(&pickups));
            extend_with_i16s(&mut oracle_input, &[colony, value, loads, troops]);
            let mut added_to = pickups;
            add_pickup(&mut added_to, colony, value, loads, troops);
            ported_results.extend(pickup_bytes(&added_to));
        }
    }
    assert_matches_original("add_pickup", &oracle_input, &ported_results);
}

/// Two patterned lists and a ranked one.
#[test]
fn clear_pickup_matches_the_original() {
    let mut lists = vec![ranked_pickups(4)];
    for salt in PICKUP_PATTERN_SALTS {
        lists.push(std::array::from_fn(|entry| {
            Pickup(std::array::from_fn(|offset| {
                pattern_byte(entry * PICKUP_RECORD_BYTES + offset, salt)
            }))
        }));
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for pickups in lists {
        oracle_input.extend(pickup_bytes(&pickups));
        let mut cleared = pickups;
        clear_pickup(&mut cleared);
        ported_results.extend(pickup_bytes(&cleared));
    }
    assert_matches_original("clear_pickup", &oracle_input, &ported_results);
}

/// Tools, the kinds on either side of them, ore itself, the first kind and one the colony
/// only tallies; used, made and stocked in small and large amounts; with the colony short
/// of no ore, some, and a negative amount; in the first colony and another.
#[test]
fn simple_cash_flow_matches_the_original() {
    const ORE: usize = 6;
    const GOODS: [i16; 6] = [0, 6, 13, 14, 15, 18];
    const USED: [i16; 3] = [0, 9, 150];
    const MADE: [i16; 3] = [0, 6, 20];
    const STOCKED: [i16; 3] = [0, 4, 200];
    const ORE_SHORTFALLS: [i16; 3] = [0, 5, -2];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for goods in GOODS {
        for used in USED {
            for made in MADE {
                for stocked in STOCKED {
                    for ore_shortfall in ORE_SHORTFALLS {
                        for colony_record in [0, 2] {
                            extend_with_i16s(
                                &mut oracle_input,
                                &[
                                    goods,
                                    used,
                                    made,
                                    stocked,
                                    ore_shortfall,
                                    colony_record as i16,
                                ],
                            );
                            let mut game = game_with_supplied_colonies();
                            for entry in 0..TALLIED_GOODS_COUNT {
                                game.cash_flow.consumption[entry] =
                                    CONSUMPTION_BEFORE + entry as i16;
                                game.cash_flow.deficit[entry] = DEFICIT_BEFORE + entry as i16;
                                game.cash_flow.shortfall[entry] = SHORTFALL_BEFORE + entry as i16;
                            }
                            game.cash_flow.shortfall[ORE] = ore_shortfall;
                            game.current.colony_record = colony_record;
                            game.cash_flow.production[goods as usize] = made;
                            put_in_stock(&mut game, colony_record, goods, stocked);
                            simple_cash_flow(&mut game, goods, used);
                            extend_with_i16s(&mut ported_results, &game.cash_flow.consumption);
                            extend_with_i16s(&mut ported_results, &game.cash_flow.deficit);
                            extend_with_i16s(&mut ported_results, &game.cash_flow.shortfall);
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("simple_cash_flow", &oracle_input, &ported_results);
}

/// The five pairs of raw and finished goods the game asks about, and a pair of the same
/// kind; the finished goods made in amounts that divide by three and that do not, and a
/// negative one; the raw goods stocked or not; in a colony with none of the workshop's
/// line, its first, its first two, all three, and the last two alone; in the first colony
/// and another.
///
/// Left out: finished goods no building makes, for which the original counts the levels of
/// a building numbered -1, and amounts whose double does not fit sixteen bits.
#[test]
fn factory_cash_flow_matches_the_original() {
    const RAW_GOODS_MADE: i16 = 7;
    const WORKSHOP_LINE_LENGTH: usize = 3;
    const RAW_AND_FINISHED: [(i16, i16); 6] =
        [(6, 14), (1, 9), (2, 10), (3, 11), (4, 12), (13, 13)];
    const MADE: [i16; 6] = [0, 3, 4, 20, 301, -5];
    const STOCKED: [i16; 2] = [0, 6];
    const WORKSHOPS: [usize; 2] = [5, 38];
    const LEVELS_STANDING: [[bool; WORKSHOP_LINE_LENGTH]; 5] = [
        [false, false, false],
        [true, false, false],
        [true, true, false],
        [true, true, true],
        [false, true, true],
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (raw_goods, finished_goods) in RAW_AND_FINISHED {
        for made in MADE {
            for stocked in STOCKED {
                for workshop in WORKSHOPS {
                    for levels_standing in LEVELS_STANDING {
                        for colony in [0, 2] {
                            let buildings_standing: Vec<usize> = (0..WORKSHOP_LINE_LENGTH)
                                .filter(|level| levels_standing[*level])
                                .map(|level| workshop + level)
                                .collect();
                            let building_bits = building_bits_with(&buildings_standing);
                            extend_with_i16s(
                                &mut oracle_input,
                                &[
                                    raw_goods,
                                    finished_goods,
                                    made,
                                    stocked,
                                    colony as i16,
                                    workshop as i16,
                                ],
                            );
                            oracle_input.extend(building_bits);

                            let mut game = game_with_supplied_colonies();
                            for entry in 0..TALLIED_GOODS_COUNT {
                                game.cash_flow.consumption[entry] =
                                    CONSUMPTION_BEFORE + entry as i16;
                                game.cash_flow.deficit[entry] = DEFICIT_BEFORE + entry as i16;
                                game.cash_flow.shortfall[entry] = SHORTFALL_BEFORE + entry as i16;
                            }
                            for level in 0..WORKSHOP_LINE_LENGTH {
                                let is_last = level + 1 == WORKSHOP_LINE_LENGTH;
                                game.buildings[workshop + level].0[BUILDING_GREATER_OFFSET] =
                                    if is_last {
                                        0xff
                                    } else {
                                        (workshop + level + 1) as u8
                                    };
                            }
                            game.building_of_job[finished_goods as usize] = workshop as u8;
                            game.current.colony_requested = colony as i16;
                            game.current.colony_record = colony;
                            game.colonies[colony].0[COLONY_BUILDING_BITS_OFFSET..]
                                [..BUILDING_BITS_BYTE_COUNT]
                                .copy_from_slice(&building_bits);
                            game.cash_flow.production[raw_goods as usize] = RAW_GOODS_MADE;
                            game.cash_flow.production[finished_goods as usize] = made;
                            put_in_stock(&mut game, colony, raw_goods, stocked);
                            factory_cash_flow(&mut game, raw_goods, finished_goods);
                            extend_with_i16s(&mut ported_results, &game.cash_flow.consumption);
                            extend_with_i16s(&mut ported_results, &game.cash_flow.deficit);
                            extend_with_i16s(&mut ported_results, &game.cash_flow.shortfall);
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("factory_cash_flow", &oracle_input, &ported_results);
}

/// A unit as collect_stats_1 sees it: the byte that holds its owner, its kind and its
/// speciality.
type TalliedUnit = (u8, u8, u8);
/// A colony as collect_stats_1 sees it: its nation, its population and the specialities of
/// the people inside.
type TalliedColony = (u8, i8, [u8; 6]);

const TALLIED_UNITS: [TalliedUnit; STACKED_UNIT_COUNT] = [
    (0x00, 0, 0),
    (0x11, 1, 5),
    (0x21, 2, 28),
    (0x02, 3, 3),
    (0x01, 4, 5),
    (0xf1, 5, 27),
    (0x03, 6, 1),
    (0x01, 7, 5),
];
/// Kinds 3, 6 and 7 are not colonists.
const JOBS_OF_KINDS: [i8; 8] = [0, 3, 0, -1, 127, 2, -128, -1];
const TALLIED_COLONY_SETS: [[TalliedColony; SUPPLIED_COLONY_COUNT]; 2] = [
    [
        (1, 3, [5, 28, 0, 9, 9, 9]),
        (0, 2, [0, 0, 9, 9, 9, 9]),
        (1, 0, [9, 9, 9, 9, 9, 9]),
    ],
    [
        (2, 6, [1, 1, 1, 2, 27, 1]),
        (1, -1, [9, 9, 9, 9, 9, 9]),
        (1, 1, [28, 9, 9, 9, 9, 9]),
    ],
];

/// No units, some and all of them, of which some belong to each nation, carry other flags
/// beside their owner and are not colonists; no colonies, some and all of two sets, with
/// no people, some, and a negative number of them; for each nation that has some, one that
/// has none, and a number whose low byte is a nation's. The tally holds an earlier count
/// beforehand.
///
/// Left out: specialities past the twenty-nine tallied, which the port refuses, and more
/// than 255 colonists of one speciality.
#[test]
fn collect_stats_1_matches_the_original() {
    const UNIT_COUNTS: [i16; 3] = [0, 5, 8];
    const COLONY_COUNTS: [i16; 3] = [0, 2, 3];
    const NATIONS: [i16; 5] = [0, 1, 2, 3, 0x101];
    const TALLY_LEFT_FROM_BEFORE: u8 = 9;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colonies in TALLIED_COLONY_SETS {
        let mut game_before = Game::blank();
        for (record, (owner_and_flags, kind, specialty)) in
            game_before.units.records.iter_mut().zip(TALLIED_UNITS)
        {
            record.0[UNIT_OWNER_AND_FLAGS_OFFSET] = owner_and_flags;
            record.0[UNIT_KIND_OFFSET] = kind;
            record.0[UNIT_SPECIALTY_OFFSET] = specialty;
        }
        for (kind_jobs, job) in game_before.unit_type_jobs.iter_mut().zip(JOBS_OF_KINDS) {
            kind_jobs.0[0] = job as u8;
        }
        for (record, (nation, population, specialties)) in
            game_before.colonies.iter_mut().zip(colonies)
        {
            record.0[COLONY_NATION_OFFSET] = nation;
            record.0[COLONY_POPULATION_OFFSET] = population as u8;
            record.0[COLONY_SPECIALTIES_OFFSET..][..specialties.len()]
                .copy_from_slice(&specialties);
        }
        game_before.specialty_tally = [TALLY_LEFT_FROM_BEFORE; SPECIALTY_TALLY_COUNT];
        game_before.current.colony_requested = COLONY_CURRENT_BEFORE as i16;
        game_before.current.colony_record = COLONY_CURRENT_BEFORE;

        for unit_count in UNIT_COUNTS {
            for colony_count in COLONY_COUNTS {
                for nation in NATIONS {
                    oracle_input.extend(stacked_units_of(&game_before));
                    oracle_input.extend(
                        game_before.unit_type_jobs[..UNIT_TYPE_COUNT]
                            .iter()
                            .map(|kind_jobs| kind_jobs.0[0]),
                    );
                    oracle_input.extend(
                        game_before.colonies[..SUPPLIED_COLONY_COUNT]
                            .iter()
                            .flat_map(|colony| colony.0),
                    );
                    extend_with_i16s(&mut oracle_input, &[unit_count, colony_count, nation]);
                    let mut game = game_before.clone();
                    set_header_i16(&mut game, HEADER_UNIT_COUNT_OFFSET, unit_count);
                    set_header_i16(&mut game, HEADER_COLONY_COUNT_OFFSET, colony_count);
                    collect_stats_1(&mut game, nation);
                    ported_results.extend(game.specialty_tally);
                    extend_with_i16s(
                        &mut ported_results,
                        &[
                            game.current.colony_requested,
                            game.current.colony_record as i16,
                        ],
                    );
                }
            }
        }
    }
    assert_matches_original("collect_stats_1", &oracle_input, &ported_results);
}

/// Colours that are all the same, that are the usual ones but for one, and others.
#[test]
fn anti_revolution_matches_the_original() {
    const COLOURS_BEFORE: [[u8; 4]; 3] = [[0, 0, 0, 0], [14, 11, 12, 13], [255, 1, 2, 3]];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colours in COLOURS_BEFORE {
        oracle_input.extend(colours);
        let mut game = Game::blank();
        game.nation_colours = colours;
        anti_revolution(&mut game);
        ported_results.extend(game.nation_colours);
    }
    assert_matches_original("anti_revolution", &oracle_input, &ported_results);
}
