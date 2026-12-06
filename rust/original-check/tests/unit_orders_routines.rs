//! The routines about a unit's destination, who has seen it, what it carries, the goods a job
//! needs and a colonist's number in its colony give the same results as the original ones.

use colonization_rules::cargo::{find_cargo, job_cargo};
use colonization_rules::game::Game;
use colonization_rules::route::{get_unit_dest, set_unit_dest};
use colonization_rules::sighting::spot_unit;
use colonization_rules::unit::{Unit, UnitKind, UNIT_RECORD_BYTES};
use colonization_rules::unit_chain::guy_number_of_unit;
use colonization_rules::unit_table::UnitTable;
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/unit_orders.c`.
const UNIT_ORDERS_PATTERN_SALT: usize = 83;
const UNIT_TYPE_JOB_PATTERN_SALT: usize = 211;
const CHAINED_UNIT_COUNT: usize = 8;
const JOB_GOODS_CAPACITY: usize = 4;
const NO_GOODS_WRITTEN: i16 = -9;

const UNIT_FLAGS_OFFSET: usize = 3;
const UNIT_CARGO_COUNT_OFFSET: usize = 12;
const UNIT_CARGO_OFFSET: usize = 13;
const UNIT_ROUTE_AND_DESTINATION_OFFSET: usize = 23;
const COLONY_POPULATION_OFFSET: usize = 31;

/// The first unit, one in the middle and the last the table holds.
const UNITS: [i16; 3] = [0, 7, 300];
const EVERY_BYTE: std::ops::RangeInclusive<i16> = 0..=255;
const EVERY_I16: std::ops::RangeInclusive<i16> = i16::MIN..=i16::MAX;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn patterned_unit() -> Unit {
    Unit(std::array::from_fn(|offset| {
        pattern_byte(offset, UNIT_ORDERS_PATTERN_SALT)
    }))
}

/// A unit table whose record `unit_index` holds the pattern with one byte changed.
fn table_with_unit(unit_index: i16, changed_offset: usize, changed_byte: u8) -> UnitTable {
    let mut units = UnitTable::empty();
    let unit = &mut units.records[unit_index as usize];
    *unit = patterned_unit();
    unit.0[changed_offset] = changed_byte;
    units
}

/// Every byte the shared field can hold, for three units. The byte is signed, so the upper
/// half of the values gives negative destinations.
#[test]
fn get_unit_dest_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in UNITS {
        for shared_byte in EVERY_BYTE {
            extend_with_i16s(&mut oracle_input, &[unit_index, shared_byte]);
            let units = table_with_unit(
                unit_index,
                UNIT_ROUTE_AND_DESTINATION_OFFSET,
                shared_byte as u8,
            );
            extend_with_i16s(&mut ported_results, &[get_unit_dest(&units, unit_index)]);
        }
    }
    assert_matches_original("get_unit_dest", &oracle_input, &ported_results);
}

/// Destinations inside the half byte, past it, negative and at the 16-bit extremes, set
/// over shared bytes with every route and with destinations already there.
///
/// Nothing is left out for width: only the low byte of the shifted destination is stored,
/// and it is the same at 16 and at 32 bits.
#[test]
fn set_unit_dest_matches_the_original() {
    const SHARED_BYTES_BEFORE: [u8; 5] = [0x00, 0x0f, 0xf0, 0xa5, 0xff];
    const DESTINATIONS_AT_THE_EDGES: [i16; 7] = [i16::MIN, -256, 255, 256, 4095, 4096, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in UNITS {
        for shared_byte in SHARED_BYTES_BEFORE {
            for destination in (-17..=17).chain(DESTINATIONS_AT_THE_EDGES) {
                extend_with_i16s(
                    &mut oracle_input,
                    &[unit_index, i16::from(shared_byte), destination],
                );
                let mut units =
                    table_with_unit(unit_index, UNIT_ROUTE_AND_DESTINATION_OFFSET, shared_byte);
                set_unit_dest(&mut units, unit_index, destination);
                ported_results.extend(units.records[unit_index as usize].0);
            }
        }
    }
    assert_matches_original("set_unit_dest", &oracle_input, &ported_results);
}

/// Each European power, nations past the fourth, negative ones, and shift counts on each
/// side of the 16 and 32 the processor wraps at; for real units and for "no unit".
///
/// Nothing is left out for width: the flag is the low byte of the shifted value, and the
/// processor uses the same five bits of the count at 16 and at 32 bits.
#[test]
fn spot_unit_matches_the_original() {
    const UNITS_AND_NO_UNIT: [i16; 6] = [0, 7, 300, -1, -2, i16::MIN];
    const FLAGS_BEFORE: [u8; 4] = [0x00, 0x03, 0x50, 0xff];
    const NATIONS_AT_THE_EDGES: [i16; 4] = [i16::MIN, -256, 256, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in UNITS_AND_NO_UNIT {
        let reported_unit = unit_index.max(0);
        for flags in FLAGS_BEFORE {
            for nation in (-40..=40).chain(NATIONS_AT_THE_EDGES) {
                extend_with_i16s(&mut oracle_input, &[unit_index, i16::from(flags), nation]);
                let mut units = table_with_unit(reported_unit, UNIT_FLAGS_OFFSET, flags);
                spot_unit(&mut units, unit_index, nation);
                ported_results.extend(units.records[reported_unit as usize].0);
            }
        }
    }
    assert_matches_original("spot_unit", &oracle_input, &ported_results);
}

/// What a unit's record says it carries: the count of slots in use, the goods two to a
/// byte, and the amount in each slot.
#[derive(Clone, Copy)]
struct Hold {
    used_slot_count: u8,
    goods_bytes: [u8; 3],
    amounts: [u8; 6],
}

/// Every count of slots from none to two past the six a unit has, over holds whose goods
/// all differ, repeat, and are all the same; every goods number a half byte can hold and
/// one on each side of them.
#[test]
fn find_cargo_matches_the_original() {
    const GOODS_BYTES: [[u8; 3]; 4] = [
        [0x10, 0x32, 0x54],
        [0xfe, 0x8f, 0x8e],
        [0x77, 0x77, 0x77],
        [0x00, 0x00, 0x00],
    ];
    const AMOUNTS: [u8; 6] = [10, 20, 30, 40, 50, 100];
    const AMOUNT_NOTED_BEFOREHAND: i16 = -77;
    const UNIT_INDEX: i16 = 7;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for used_slot_count in 0..=8 {
        for goods_bytes in GOODS_BYTES {
            let hold = Hold {
                used_slot_count,
                goods_bytes,
                amounts: AMOUNTS,
            };
            for goods in -1..=16 {
                extend_with_i16s(&mut oracle_input, &[UNIT_INDEX, i16::from(used_slot_count)]);
                oracle_input.extend(hold.goods_bytes);
                oracle_input.extend(hold.amounts);
                oracle_input.push(0);
                extend_with_i16s(&mut oracle_input, &[goods, AMOUNT_NOTED_BEFOREHAND]);

                let mut game = Game::blank();
                let unit = &mut game.units.records[UNIT_INDEX as usize];
                *unit = patterned_unit();
                unit.0[UNIT_CARGO_COUNT_OFFSET] = hold.used_slot_count;
                unit.0[UNIT_CARGO_OFFSET..][..3].copy_from_slice(&hold.goods_bytes);
                unit.0[UNIT_CARGO_OFFSET + 3..][..6].copy_from_slice(&hold.amounts);
                game.found_cargo_amount = AMOUNT_NOTED_BEFOREHAND;
                let slot = find_cargo(&mut game, UNIT_INDEX, goods);
                extend_with_i16s(&mut ported_results, &[slot, game.found_cargo_amount]);
            }
        }
    }
    assert_matches_original("find_cargo", &oracle_input, &ported_results);
}

/// Every 16-bit job. The original leaves the rest of the caller's list as it was, which
/// the answer shows as entries nothing wrote.
#[test]
fn job_cargo_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for job in EVERY_I16 {
        extend_with_i16s(&mut oracle_input, &[job]);
        let goods = job_cargo(job);
        let mut list = [NO_GOODS_WRITTEN; JOB_GOODS_CAPACITY];
        list[..goods.len()].copy_from_slice(goods);
        extend_with_i16s(&mut ported_results, &[goods.len() as i16]);
        extend_with_i16s(&mut ported_results, &list);
    }
    assert_matches_original("job_cargo", &oracle_input, &ported_results);
}

const NO_UNIT: i16 = -1;

/// For each chained unit, the unit below it and its kind. Under the pattern the oracle
/// gives the kinds' jobs, kinds 2 to 5 and 10 are colonists and kinds 0, 1 and 6 to 9 are
/// not.
type Stack = [(i16, u8); CHAINED_UNIT_COUNT];

const STACKS: [Stack; 4] = [
    [
        (1, 2),
        (2, 3),
        (3, 4),
        (4, 5),
        (5, 10),
        (6, 2),
        (7, 3),
        (NO_UNIT, 4),
    ],
    [
        (1, 0),
        (2, 1),
        (3, 6),
        (4, 7),
        (5, 8),
        (6, 9),
        (7, 0),
        (NO_UNIT, 1),
    ],
    [
        (4, 2),
        (NO_UNIT, 0),
        (6, 3),
        (0, 1),
        (2, 6),
        (3, 4),
        (7, 7),
        (1, 5),
    ],
    [
        (NO_UNIT, 2),
        (0, 0),
        (1, 10),
        (NO_UNIT, 3),
        (3, 0),
        (4, 0),
        (5, 4),
        (6, 0),
    ],
];

fn game_with_stack(stack: &Stack) -> Game {
    let mut game = Game::blank();
    for (unit, (unit_below, kind)) in game.units.records.iter_mut().zip(stack) {
        unit.set_unit_below(*unit_below);
        unit.set_kind(UnitKind(*kind));
    }
    for (kind, job) in game.unit_type_jobs.iter_mut().enumerate() {
        job.0[0] = pattern_byte(kind, UNIT_TYPE_JOB_PATTERN_SALT);
    }
    game
}

/// Stacks of all colonists, of none and of mixes, walked from each unit and from "no
/// unit", asking about every chained unit and units that are not there, with populations
/// of each sign.
///
/// Left out: stacks whose links form a ring. Nothing is left out for width: a population
/// is a signed byte and a stack here has eight units at most.
#[test]
fn guy_number_of_unit_matches_the_original() {
    const FIRST_UNITS: [i16; 10] = [0, 1, 2, 3, 4, 5, 6, 7, -1, -2];
    const SOUGHT_UNITS: std::ops::RangeInclusive<i16> = -2..=CHAINED_UNIT_COUNT as i16;
    const POPULATIONS: [i16; 6] = [0, 1, 5, 127, -3, -128];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for stack in STACKS {
        let mut game = game_with_stack(&stack);
        for first_unit in FIRST_UNITS {
            for sought_unit in SOUGHT_UNITS {
                for population in POPULATIONS {
                    for (unit_below, kind) in stack {
                        extend_with_i16s(&mut oracle_input, &[unit_below, i16::from(kind)]);
                    }
                    extend_with_i16s(&mut oracle_input, &[first_unit, sought_unit, population]);

                    game.colony_square_first_unit = first_unit;
                    game.colonies[0].0[COLONY_POPULATION_OFFSET] = population as u8;
                    game.current.colony_record = 0;
                    let guy_number = guy_number_of_unit(&game, sought_unit);
                    extend_with_i16s(&mut ported_results, &[guy_number]);
                }
            }
        }
    }
    assert_matches_original("guy_number_of_unit", &oracle_input, &ported_results);
}

#[test]
fn a_patterned_unit_record_is_one_record_long() {
    assert_eq!(patterned_unit().0.len(), UNIT_RECORD_BYTES);
}
