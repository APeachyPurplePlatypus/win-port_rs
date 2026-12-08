//! The row of goods pictures the colony window puts together grows as in the original.

use colonization_rules::production_row::{
    add_multi_icon, reset_multi_icon, ProductionRow, MOST_ROW_ENTRIES,
};
use original_check::{assert_matches_original, pattern_byte};

/// Matches `oracle/groups/production_row.c`.
const ROW_PATTERN_SALT: usize = 67;
const BYTES_OF_A_NUMBER: usize = 2;

fn patterned_number(number_index: usize) -> [u8; BYTES_OF_A_NUMBER] {
    std::array::from_fn(|byte| {
        pattern_byte(number_index * BYTES_OF_A_NUMBER + byte, ROW_PATTERN_SALT)
    })
}

/// The row as the oracle fills it: its three lists one after another.
fn patterned_row(entry_count: i16) -> ProductionRow {
    ProductionRow {
        kinds: std::array::from_fn(|entry| u16::from_le_bytes(patterned_number(entry))),
        counts: std::array::from_fn(|entry| {
            i16::from_le_bytes(patterned_number(MOST_ROW_ENTRIES + entry))
        }),
        marked_counts: std::array::from_fn(|entry| {
            i16::from_le_bytes(patterned_number(2 * MOST_ROW_ENTRIES + entry))
        }),
        entry_count,
    }
}

fn extend_with_row(bytes: &mut Vec<u8>, row: &ProductionRow) {
    bytes.extend(row.kinds.iter().flat_map(|kind| kind.to_le_bytes()));
    bytes.extend(row.counts.iter().flat_map(|count| count.to_le_bytes()));
    bytes.extend(
        row.marked_counts
            .iter()
            .flat_map(|count| count.to_le_bytes()),
    );
    bytes.extend(row.entry_count.to_le_bytes());
}

/// A row with every number of entries it has room for one more after, given entries with
/// and without a count and a marked count, of kinds that fill both bytes.
///
/// Left out: a row that is full or whose number of entries is below nought, where the
/// original writes outside the row; the test after this one shows the port refuses.
#[test]
fn add_multi_icon_matches_the_original() {
    const KINDS: [i16; 4] = [0, 0x39, 0x1234, -2];
    const COUNTS: [i16; 5] = [0, 1, 12, -1, 0x100];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for entry_count in 0..MOST_ROW_ENTRIES as i16 {
        for kind in KINDS {
            for count in COUNTS {
                for marked_count in COUNTS {
                    for number in [entry_count, kind, count, marked_count] {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    let mut row = patterned_row(entry_count);
                    add_multi_icon(&mut row, kind, count, marked_count);
                    extend_with_row(&mut ported_results, &row);
                }
            }
        }
    }
    assert_matches_original("AddMultiIcon", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "AddMultiIcon would write entry 9 of a row that holds 9")]
fn an_entry_past_the_row_is_refused() {
    let mut row = patterned_row(MOST_ROW_ENTRIES as i16);
    add_multi_icon(&mut row, 1, 1, 0);
}

#[test]
fn an_entry_with_nothing_to_draw_is_left_out_of_a_full_row() {
    let mut row = patterned_row(MOST_ROW_ENTRIES as i16);
    add_multi_icon(&mut row, 1, 0, 0);
    assert_eq!(row, patterned_row(MOST_ROW_ENTRIES as i16));
}

/// A row with no entries, some, all nine, and counts no row should have.
#[test]
fn reset_multi_icon_matches_the_original() {
    const ENTRY_COUNTS: [i16; 7] = [0, 1, 5, 9, 10, -1, 0x1234];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for entry_count in ENTRY_COUNTS {
        oracle_input.extend(entry_count.to_le_bytes());
        let mut row = patterned_row(entry_count);
        reset_multi_icon(&mut row);
        extend_with_row(&mut ported_results, &row);
    }
    assert_matches_original("ResetMultiIcon", &oracle_input, &ported_results);
}
