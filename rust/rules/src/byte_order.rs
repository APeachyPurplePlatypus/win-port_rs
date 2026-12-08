//! The byte-order pass over a saved game's numbers.
//!
//! The game was first written for a computer that keeps the two bytes of a number the other
//! way round. After reading a saved game, and around writing one, it passes every number of
//! more than one byte through a routine meant to turn it round. In this program that routine
//! gives the number back as it was, so the pass over each table changes nothing. A pass told
//! to cover more records than its table holds would run into whatever lies beside the table,
//! and is refused.

use crate::colony::{ColonyTable, COLONY_TABLE_CAPACITY};
use crate::game::GameHeader;
use crate::nation::{NationTable, NationTextTable, EUROPEAN_NATION_COUNT};
use crate::settlement::{SettlementTable, SETTLEMENT_TABLE_CAPACITY};
use crate::tribe::TribeTable;
use crate::unit_table::{UnitTable, UNIT_TABLE_CAPACITY};

/// The original's `swap_word_identity_1038_e4e2`: the number it is given, unchanged.
pub fn swap_word_identity_1038_e4e2(word: i16) -> i16 {
    word
}

/// The original's `identity_ptr_1008_d74e`: the 32-bit number it is given, unchanged.
pub fn identity_ptr_1008_d74e(long: i32) -> i32 {
    long
}

/// The original's `globals_swap_words`: the pass over the game header, which changes nothing.
pub fn globals_swap_words(_header: &mut GameHeader) {}

/// The original's `nations_swap_words`: the pass over the four powers, which changes nothing.
pub fn nations_swap_words(_nations: &mut NationTable) {}

/// The original's `nation52_swap_word_at_32`: the pass over the four powers' names, which
/// changes nothing.
pub fn nation52_swap_word_at_32(_nation_texts: &mut NationTextTable) {}

/// The original's `records_swap_words`: the pass over the eight tribes, which changes nothing.
pub fn records_swap_words(_tribes: &mut TribeTable) {}

/// The original's `units_swap_words`: the pass over the first `unit_count` units, which
/// changes nothing.
pub fn units_swap_words(_units: &mut UnitTable, unit_count: i16) {
    refuse_a_pass_beyond_the_table("units_swap_words", unit_count, UNIT_TABLE_CAPACITY);
}

/// The original's `colonies_swap_words`: the pass over the first `colony_count` colonies,
/// which changes nothing.
pub fn colonies_swap_words(_colonies: &mut ColonyTable, colony_count: i16) {
    refuse_a_pass_beyond_the_table("colonies_swap_words", colony_count, COLONY_TABLE_CAPACITY);
}

/// The original's `records18_swap_words`: the pass over the first `settlement_count`
/// settlements, which changes nothing.
pub fn records18_swap_words(_settlements: &mut SettlementTable, settlement_count: i16) {
    refuse_a_pass_beyond_the_table(
        "records18_swap_words",
        settlement_count,
        SETTLEMENT_TABLE_CAPACITY,
    );
}

fn refuse_a_pass_beyond_the_table(routine: &str, record_count: i16, table_capacity: usize) {
    assert!(
        i32::from(record_count) <= table_capacity as i32,
        "{routine} would pass over {record_count} records of a table that holds {table_capacity}"
    );
}

pub const NATION_TRIPLE_BYTES: usize = 6;

/// The three 16-bit numbers a saved game keeps for each of the four powers after their
/// names, as their bytes.
pub type NationTripleTable = [[u8; NATION_TRIPLE_BYTES]; EUROPEAN_NATION_COUNT as usize];

/// The original's `rec6_swap_words`: the pass over the four powers' triples of numbers,
/// which changes nothing.
pub fn rec6_swap_words(_triples: &mut NationTripleTable) {}
