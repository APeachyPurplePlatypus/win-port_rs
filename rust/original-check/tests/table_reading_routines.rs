//! The routines that read one value out of the unit, nation and tribe tables give the same
//! results as the original ones.
//!
//! Both sides read tables filled with the same position-dependent pattern, so a read from the
//! wrong byte shows. Arguments that would read outside a table are left out: the port refuses
//! those, and what the original finds there is whatever lies beside the table.

use colonization_rules::cargo::{get_cargo, get_cargo_amount};
use colonization_rules::diplomacy::get_treaty;
use colonization_rules::game::Game;
use colonization_rules::nation::has_father;
use colonization_rules::record::Record;
use colonization_rules::tribe::{piss_factor, pissed};
use original_check::{
    assert_matches_original, pattern_byte, NATION_PATTERN_SALT, TRIBE_PATTERN_SALT,
    UNIT_PATTERN_SALT,
};

fn fill_with_pattern<R: Record + AsMut<[u8]>>(table: &mut [R], salt: usize) {
    for (record_index, record) in table.iter_mut().enumerate() {
        for (offset, byte) in record.as_mut().iter_mut().enumerate() {
            *byte = pattern_byte(record_index * R::BYTE_COUNT + offset, salt);
        }
    }
}

fn game_with_patterned_tables() -> Game {
    let mut game = Game::blank();
    fill_with_pattern(&mut game.units.records, UNIT_PATTERN_SALT);
    fill_with_pattern(&mut game.nations, NATION_PATTERN_SALT);
    fill_with_pattern(&mut game.tribes, TRIBE_PATTERN_SALT);
    game
}

/// Runs `ported_routine` and the original over every pair of arguments and compares.
fn assert_reader_matches(
    routine: &str,
    argument_pairs: &[(i16, i16)],
    ported_routine: impl Fn(&Game, i16, i16) -> Vec<u8>,
) {
    let game = game_with_patterned_tables();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (first, second) in argument_pairs {
        oracle_input.extend(first.to_le_bytes());
        oracle_input.extend(second.to_le_bytes());
        ported_results.extend(ported_routine(&game, *first, *second));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

fn every_pair(firsts: std::ops::Range<i16>, seconds: std::ops::Range<i16>) -> Vec<(i16, i16)> {
    firsts
        .flat_map(|first| seconds.clone().map(move |second| (first, second)))
        .collect()
}

#[test]
fn has_father_matches_the_original() {
    /// Every father bit of a nation record's four bytes, and the bytes that follow them in
    /// the record, which a larger number reaches.
    const FATHERS: std::ops::Range<i16> = -3..64;
    /// The European powers, and native nations, which have no fathers.
    const NATIONS: std::ops::Range<i16> = 0..12;

    assert_reader_matches(
        "has_father",
        &every_pair(NATIONS, FATHERS),
        |game, nation, father| vec![u8::from(has_father(&game.nations, nation, father))],
    );
}

#[test]
fn get_treaty_matches_the_original() {
    const NATIONS: std::ops::Range<i16> = 0..12;
    /// The twelve nations a treaty can be with, and a few past them that stay in the record.
    const OTHER_NATIONS: std::ops::Range<i16> = 0..16;

    assert_reader_matches(
        "get_treaty",
        &every_pair(NATIONS, OTHER_NATIONS),
        |game, nation, other| {
            get_treaty(&game.nations, &game.tribes, nation, other)
                .to_le_bytes()
                .to_vec()
        },
    );
}

#[test]
fn pissed_matches_the_original() {
    const TRIBES: std::ops::Range<i16> = 0..8;
    const EUROPEAN_NATIONS: std::ops::Range<i16> = 0..4;

    assert_reader_matches(
        "pissed",
        &every_pair(TRIBES, EUROPEAN_NATIONS),
        |game, tribe, nation| pissed(&game.tribes, tribe, nation).to_le_bytes().to_vec(),
    );
}

/// Units whose records the pattern gives every kind of cargo count.
const UNITS: std::ops::Range<i16> = 0..40;

#[test]
fn get_cargo_matches_the_original() {
    /// Every slot a unit could report, below and past the six that exist.
    const SLOTS: std::ops::Range<i16> = -4..12;

    assert_reader_matches(
        "get_cargo",
        &every_pair(UNITS, SLOTS),
        |game, unit_index, slot| {
            get_cargo(&game.units, unit_index, slot)
                .to_le_bytes()
                .to_vec()
        },
    );
}

#[test]
fn get_cargo_amount_matches_the_original() {
    const SLOTS: std::ops::Range<i16> = -4..12;

    assert_reader_matches(
        "get_cargo_amount",
        &every_pair(UNITS, SLOTS),
        |game, unit_index, slot| {
            get_cargo_amount(&game.units, unit_index, slot)
                .to_le_bytes()
                .to_vec()
        },
    );
}

#[test]
fn piss_factor_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for anger in i16::MIN..=i16::MAX {
        oracle_input.extend(anger.to_le_bytes());
        ported_results.extend(piss_factor(anger).to_le_bytes());
    }
    assert_matches_original("piss_factor", &oracle_input, &ported_results);
}
