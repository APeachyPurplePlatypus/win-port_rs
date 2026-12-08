//! The byte-order pass over a saved game's numbers gives the same results as the original.
//!
//! In this program the pass changes nothing, so each comparison shows that the original
//! routine leaves every byte of its table as it found it, over several fillings of the
//! table, and that the port does the same. For the passes that are told how many records to
//! cover, the counts are none, a negative number, one, and the whole table. Larger counts
//! are left out: the original would run past the table, and the port refuses them, which
//! the tests at the end show.

use colonization_rules::byte_order::{
    colonies_swap_words, globals_swap_words, identity_ptr_1008_d74e, nation52_swap_word_at_32,
    nations_swap_words, rec6_swap_words, records18_swap_words, records_swap_words,
    swap_word_identity_1038_e4e2, units_swap_words, NationTripleTable,
};
use colonization_rules::colony::{Colony, COLONY_TABLE_CAPACITY};
use colonization_rules::game::GameHeader;
use colonization_rules::nation::{Nation, NationText};
use colonization_rules::settlement::{Settlement, SETTLEMENT_TABLE_CAPACITY};
use colonization_rules::tribe::Tribe;
use colonization_rules::unit::Unit;
use colonization_rules::unit_table::{UnitTable, UNIT_TABLE_CAPACITY};
use original_check::{assert_matches_original, pattern_byte};

const FILLING_COUNT: usize = 4;

/// Bytes that differ from place to place and between fillings.
fn filled<const BYTE_COUNT: usize>(record_number: usize, filling: usize) -> [u8; BYTE_COUNT] {
    std::array::from_fn(|position| pattern_byte(record_number * BYTE_COUNT + position, filling))
}

fn counts_within(table_capacity: usize) -> [i16; 4] {
    [0, -1, 1, table_capacity as i16]
}

#[test]
fn swap_word_identity_1038_e4e2_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for word in i16::MIN..=i16::MAX {
        oracle_input.extend(word.to_le_bytes());
        ported_results.extend(swap_word_identity_1038_e4e2(word).to_le_bytes());
    }
    assert_matches_original(
        "swap_word_identity_1038_e4e2",
        &oracle_input,
        &ported_results,
    );
}

/// Every number with one bit set or one bit clear, and the ends of the range.
#[test]
fn identity_ptr_1008_d74e_matches_the_original() {
    let mut numbers = vec![0, -1, i32::MIN, i32::MAX];
    numbers.extend((0..32).flat_map(|bit| [1i32 << bit, !(1i32 << bit)]));
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for number in numbers {
        oracle_input.extend(number.to_le_bytes());
        ported_results.extend(identity_ptr_1008_d74e(number).to_le_bytes());
    }
    assert_matches_original("identity_ptr_1008_d74e", &oracle_input, &ported_results);
}

#[test]
fn globals_swap_words_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for filling in 0..FILLING_COUNT {
        let mut header = GameHeader(filled(0, filling));
        oracle_input.extend(header.0);
        globals_swap_words(&mut header);
        ported_results.extend(header.0);
    }
    assert_matches_original("globals_swap_words", &oracle_input, &ported_results);
}

#[test]
fn rec6_swap_words_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for filling in 0..FILLING_COUNT {
        let mut triples: NationTripleTable = std::array::from_fn(|nation| filled(nation, filling));
        oracle_input.extend(triples.iter().flatten());
        rec6_swap_words(&mut triples);
        ported_results.extend(triples.iter().flatten());
    }
    assert_matches_original("rec6_swap_words", &oracle_input, &ported_results);
}

#[test]
fn nations_swap_words_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for filling in 0..FILLING_COUNT {
        let mut nations = std::array::from_fn(|nation| Nation(filled(nation, filling)));
        oracle_input.extend(nations.iter().flat_map(|nation| nation.0));
        nations_swap_words(&mut nations);
        ported_results.extend(nations.iter().flat_map(|nation| nation.0));
    }
    assert_matches_original("nations_swap_words", &oracle_input, &ported_results);
}

#[test]
fn nation52_swap_word_at_32_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for filling in 0..FILLING_COUNT {
        let mut texts = std::array::from_fn(|nation| NationText(filled(nation, filling)));
        oracle_input.extend(texts.iter().flat_map(|text| text.0));
        nation52_swap_word_at_32(&mut texts);
        ported_results.extend(texts.iter().flat_map(|text| text.0));
    }
    assert_matches_original("nation52_swap_word_at_32", &oracle_input, &ported_results);
}

#[test]
fn records_swap_words_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for filling in 0..FILLING_COUNT {
        let mut tribes = std::array::from_fn(|tribe| Tribe(filled(tribe, filling)));
        oracle_input.extend(tribes.iter().flat_map(|tribe| tribe.0));
        records_swap_words(&mut tribes);
        ported_results.extend(tribes.iter().flat_map(|tribe| tribe.0));
    }
    assert_matches_original("records_swap_words", &oracle_input, &ported_results);
}

#[test]
fn units_swap_words_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (filling, count) in counts_within(UNIT_TABLE_CAPACITY).into_iter().enumerate() {
        let mut units = UnitTable {
            records: std::array::from_fn(|unit| Unit(filled(unit, filling))),
        };
        oracle_input.extend(units.records.iter().flat_map(|unit| unit.0));
        oracle_input.extend(count.to_le_bytes());
        units_swap_words(&mut units, count);
        ported_results.extend(units.records.iter().flat_map(|unit| unit.0));
    }
    assert_matches_original("units_swap_words", &oracle_input, &ported_results);
}

#[test]
fn colonies_swap_words_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (filling, count) in counts_within(COLONY_TABLE_CAPACITY).into_iter().enumerate() {
        let mut colonies = std::array::from_fn(|colony| Colony(filled(colony, filling)));
        oracle_input.extend(colonies.iter().flat_map(|colony| colony.0));
        oracle_input.extend(count.to_le_bytes());
        colonies_swap_words(&mut colonies, count);
        ported_results.extend(colonies.iter().flat_map(|colony| colony.0));
    }
    assert_matches_original("colonies_swap_words", &oracle_input, &ported_results);
}

#[test]
fn records18_swap_words_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (filling, count) in counts_within(SETTLEMENT_TABLE_CAPACITY)
        .into_iter()
        .enumerate()
    {
        let mut settlements = std::array::from_fn(|place| Settlement(filled(place, filling)));
        oracle_input.extend(settlements.iter().flat_map(|settlement| settlement.0));
        oracle_input.extend(count.to_le_bytes());
        records18_swap_words(&mut settlements, count);
        ported_results.extend(settlements.iter().flat_map(|settlement| settlement.0));
    }
    assert_matches_original("records18_swap_words", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "units_swap_words would pass over 302 records of a table that holds 301")]
fn units_swap_words_refuses_a_count_past_the_table() {
    units_swap_words(&mut UnitTable::empty(), 302);
}

#[test]
#[should_panic(
    expected = "colonies_swap_words would pass over 49 records of a table that holds 48"
)]
fn colonies_swap_words_refuses_a_count_past_the_table() {
    let mut colonies = std::array::from_fn(|colony| Colony(filled(colony, 0)));
    colonies_swap_words(&mut colonies, 49);
}

#[test]
#[should_panic(
    expected = "records18_swap_words would pass over 85 records of a table that holds 84"
)]
fn records18_swap_words_refuses_a_count_past_the_table() {
    let mut settlements = std::array::from_fn(|place| Settlement(filled(place, 0)));
    records18_swap_words(&mut settlements, 85);
}
