//! The ported unit-chain routines give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::unit::UnitKind;
use colonization_rules::unit_chain::{
    bottom_unit, count_units_of_type, next_unit, nth_in_chain, nth_unit_with_job, place_in_stack,
    top_unit, unit_chain_count, unit_swap_links,
};
use colonization_rules::unit_table::UnitTable;
use original_check::{assert_matches_original, pattern_byte};

/// How many units the oracle links up for each case.
const CHAINED_UNIT_COUNT: usize = 8;
const NO_UNIT: i16 = -1;
/// Start indexes: every chained unit, and "no unit" values the routines must hand back.
const START_INDEXES: [i16; 11] = [0, 1, 2, 3, 4, 5, 6, 7, -1, -2, i16::MIN];

/// For each unit, the unit above it and the unit below it.
type Links = [(i16, i16); CHAINED_UNIT_COUNT];

/// Stacks made by cutting one ordering of the units into runs: each run is a square's units
/// from top to bottom.
fn links_for_stacks(top_to_bottom: [usize; CHAINED_UNIT_COUNT], run_lengths: &[usize]) -> Links {
    let mut links = [(NO_UNIT, NO_UNIT); CHAINED_UNIT_COUNT];
    let mut run_start = 0;
    for run_length in run_lengths {
        let stack = &top_to_bottom[run_start..run_start + run_length];
        for pair in stack.windows(2) {
            let (upper, lower) = (pair[0], pair[1]);
            links[upper].1 = lower as i16;
            links[lower].0 = upper as i16;
        }
        run_start += run_length;
    }
    links
}

fn stack_arrangements() -> Vec<Links> {
    const ORDERINGS: [[usize; CHAINED_UNIT_COUNT]; 3] = [
        [0, 1, 2, 3, 4, 5, 6, 7],
        [7, 6, 5, 4, 3, 2, 1, 0],
        [3, 0, 6, 1, 7, 4, 2, 5],
    ];
    const RUN_LENGTHS: [&[usize]; 5] = [
        &[8],
        &[1, 1, 1, 1, 1, 1, 1, 1],
        &[4, 4],
        &[1, 2, 5],
        &[3, 1, 3, 1],
    ];

    let mut arrangements = Vec::new();
    for ordering in ORDERINGS {
        for run_lengths in RUN_LENGTHS {
            arrangements.push(links_for_stacks(ordering, run_lengths));
        }
    }
    arrangements
}

fn table_linked_by(links: &Links) -> UnitTable {
    let mut units = UnitTable::empty();
    for (unit, (unit_above, unit_below)) in units.records.iter_mut().zip(links) {
        unit.set_unit_above(*unit_above);
        unit.set_unit_below(*unit_below);
    }
    units
}

fn oracle_case(links: &Links, start_index: i16) -> Vec<u8> {
    let mut case = Vec::new();
    for (unit_above, unit_below) in links {
        case.extend(unit_above.to_le_bytes());
        case.extend(unit_below.to_le_bytes());
    }
    case.extend(start_index.to_le_bytes());
    case
}

fn assert_chain_routine_matches(routine: &str, ported_routine: fn(&UnitTable, i16) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for links in stack_arrangements() {
        let units = table_linked_by(&links);
        for start_index in START_INDEXES {
            oracle_input.extend(oracle_case(&links, start_index));
            ported_results.extend(ported_routine(&units, start_index).to_le_bytes());
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn next_unit_matches_the_original() {
    assert_chain_routine_matches("next_unit", next_unit);
}

#[test]
fn top_unit_matches_the_original() {
    assert_chain_routine_matches("top_unit", top_unit);
}

#[test]
fn bottom_unit_matches_the_original() {
    assert_chain_routine_matches("bottom_unit", bottom_unit);
}

/// Matches `oracle/groups/unit_chain.c`.
const UNIT_TYPE_JOB_PATTERN_SALT: usize = 211;

/// The kind of each chained unit. Under the pattern the oracle gives the kinds' jobs, kinds
/// 2 to 5 and 10 are colonists and kinds 0, 1 and 6 to 9 are not.
type Kinds = [u8; CHAINED_UNIT_COUNT];

const KIND_ARRANGEMENTS: [Kinds; 4] = [
    [2, 3, 4, 5, 10, 2, 3, 4],
    [0, 1, 6, 7, 8, 9, 0, 1],
    [2, 0, 3, 1, 6, 4, 7, 5],
    [0, 0, 0, 2, 0, 0, 0, 10],
];

fn game_with_stacks(links: &Links, kinds: &Kinds) -> Game {
    let mut game = Game::blank();
    game.units = table_linked_by(links);
    for (unit, kind) in game.units.records.iter_mut().zip(kinds) {
        unit.set_kind(UnitKind(*kind));
    }
    for (kind, job) in game.unit_type_jobs.iter_mut().enumerate() {
        job.0[0] = pattern_byte(kind, UNIT_TYPE_JOB_PATTERN_SALT);
    }
    game
}

/// Every stack arrangement with squares of all colonists, none, and mixes; the square's top
/// unit as each chained unit and as "no unit"; and every colonist number from below zero to
/// past the longest stack.
///
/// Left out: stacks whose links form a ring, which neither program leaves when the colonist
/// asked for is not there.
#[test]
fn nth_unit_with_job_matches_the_original() {
    const FIRST_UNITS: [i16; 10] = [0, 1, 2, 3, 4, 5, 6, 7, -1, -2];
    const COLONIST_NUMBERS: std::ops::RangeInclusive<i16> = -2..=CHAINED_UNIT_COUNT as i16;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for links in stack_arrangements() {
        for kinds in KIND_ARRANGEMENTS {
            let mut game = game_with_stacks(&links, &kinds);
            for first_unit in FIRST_UNITS {
                for colonist_number in COLONIST_NUMBERS {
                    for ((_unit_above, unit_below), kind) in links.iter().zip(kinds) {
                        oracle_input.extend(unit_below.to_le_bytes());
                        oracle_input.extend(i16::from(kind).to_le_bytes());
                    }
                    oracle_input.extend(first_unit.to_le_bytes());
                    oracle_input.extend(colonist_number.to_le_bytes());

                    game.colony_square_first_unit = first_unit;
                    let found = nth_unit_with_job(&game, colonist_number);
                    ported_results.extend(found.to_le_bytes());
                }
            }
        }
    }
    assert_matches_original("nth_unit_with_job", &oracle_input, &ported_results);
}

#[test]
fn unit_chain_count_matches_the_original() {
    assert_chain_routine_matches("unit_chain_count", unit_chain_count);
}

/// Every stack arrangement with each arrangement of kinds, started from each unit and from
/// "no unit" values, with every number in `wanted` as the routine's second argument.
fn assert_kinds_routine_matches(
    routine: &str,
    wanted: &[i16],
    ported_routine: fn(&UnitTable, i16, i16) -> i16,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for links in stack_arrangements() {
        for kinds in KIND_ARRANGEMENTS {
            let game = game_with_stacks(&links, &kinds);
            for start_index in START_INDEXES {
                for wanted_number in wanted {
                    for (unit_above, unit_below) in links {
                        oracle_input.extend(unit_above.to_le_bytes());
                        oracle_input.extend(unit_below.to_le_bytes());
                    }
                    oracle_input.extend(kinds);
                    oracle_input.extend(start_index.to_le_bytes());
                    oracle_input.extend(wanted_number.to_le_bytes());
                    let result = ported_routine(&game.units, start_index, *wanted_number);
                    ported_results.extend(result.to_le_bytes());
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Kinds that are on the squares, kinds that are not, and a number whose low byte is a
/// kind's: the original is handed one byte.
#[test]
fn count_units_of_type_matches_the_original() {
    assert_kinds_routine_matches(
        "count_units_of_type",
        &[0, 1, 2, 3, 10, 11, 255, 0x102],
        |units, start_index, kind| count_units_of_type(units, start_index, kind as u8),
    );
}

/// Every place from before the top of a square to past the longest stack.
#[test]
fn nth_in_chain_matches_the_original() {
    let places: Vec<i16> = (-2..=CHAINED_UNIT_COUNT as i16).collect();
    assert_kinds_routine_matches("nth_in_chain", &places, nth_in_chain);
}

/// Every stack arrangement, swapping each unit with each: units one right above the other
/// either way round, units further apart on a square, units of different squares, and a
/// unit with itself.
///
/// Left out: "no unit" for either, whose record the port refuses to read before the table.
#[test]
fn unit_swap_links_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for links in stack_arrangements() {
        for unit_index in 0..CHAINED_UNIT_COUNT as i16 {
            for other_index in 0..CHAINED_UNIT_COUNT as i16 {
                for (unit_above, unit_below) in links {
                    oracle_input.extend(unit_above.to_le_bytes());
                    oracle_input.extend(unit_below.to_le_bytes());
                }
                oracle_input.extend(unit_index.to_le_bytes());
                oracle_input.extend(other_index.to_le_bytes());

                let mut units = table_linked_by(&links);
                unit_swap_links(&mut units, unit_index, other_index);
                for unit in &units.records[..CHAINED_UNIT_COUNT] {
                    ported_results.extend(unit.unit_above().to_le_bytes());
                    ported_results.extend(unit.unit_below().to_le_bytes());
                }
            }
        }
    }
    assert_matches_original("unit_swap_links", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "unit_swap_links")]
fn no_unit_is_not_swapped() {
    let mut units = UnitTable::empty();
    unit_swap_links(&mut units, NO_UNIT, 0);
}

#[test]
fn place_in_stack_matches_the_original() {
    assert_chain_routine_matches("place_in_stack", place_in_stack);
}
