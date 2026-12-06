//! The ported unit-chain routines give the same results as the original ones.

use colonization_rules::unit_chain::{bottom_unit, next_unit, top_unit};
use colonization_rules::unit_table::UnitTable;
use original_check::assert_matches_original;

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
        unit.unit_above = *unit_above;
        unit.unit_below = *unit_below;
    }
    units.live_count = CHAINED_UNIT_COUNT as i16;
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
