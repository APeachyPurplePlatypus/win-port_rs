//! The routines that add the name of something in the game to a line of text give the same
//! results as the original ones.
//!
//! The stored texts are the same for every case, as the oracle's group makes them: text
//! number n is two letters, a capital that goes round the alphabet with n and a small one
//! that counts the rounds. Every line has room for what is added; the routines add through
//! `say_string` and its kind, whose refusal of a line without room has its own tests.
//!
//! The original `say_country` calls the 1995 runtime library to make a letter small. The
//! oracle links a stand-in that covers the characters 0 to 127, so lines that start with a
//! character above that are left out, and the port refuses them, which a test at the end
//! shows.

use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::named_lines::{
    freedom_name, popup_country, say_country, say_special, say_terrain,
};
use colonization_rules::nation_words::get_america_name;
use colonization_rules::text::TextPool;
use original_check::{assert_matches_original, pattern_byte};

const LINE_BYTES: usize = 24;
const TEXT_COUNT: i16 = 64;
const LETTER_COUNT: i16 = 26;
const EUROPEAN_NATION_COUNT: i16 = 4;

type Line = [u8; LINE_BYTES];

fn game_with_stored_texts() -> Game {
    let mut game = Game::blank();
    let bytes = (0..TEXT_COUNT)
        .flat_map(|number| {
            [
                b'A' + (number % LETTER_COUNT) as u8,
                b'a' + (number / LETTER_COUNT) as u8,
                0,
            ]
        })
        .collect();
    game.text_pool = TextPool {
        heap: Heap::locked_over(bytes),
        count: TEXT_COUNT,
        ..TextPool::empty()
    };
    game
}

/// An empty line, and lines that hold a text starting with a capital, with a small letter
/// and with a character that is no letter; after each text come bytes that are not zero.
fn lines() -> Vec<Line> {
    [&b""[..], b"Qrs", b"qrs", b"1. "]
        .map(|text| {
            let mut line: Line = std::array::from_fn(|position| 0x80 + position as u8);
            line[..text.len()].copy_from_slice(text);
            line[text.len()] = 0;
            line
        })
        .to_vec()
}

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

/// Every kind of terrain and three negative kinds, with two choices of the words for a lake
/// and a forest.
///
/// Left out: kinds past the table of terrain, which the port refuses.
#[test]
fn say_terrain_matches_the_original() {
    const TERRAIN_COUNT: i16 = 29;
    const TERRAIN_NAME_OFFSET: usize = 0;
    const MISC_LAKE: usize = 40;
    const FEATURE_FOREST: usize = 0;

    let mut game = game_with_stored_texts();
    for (kind, facts) in game.terrain_facts.iter_mut().enumerate() {
        facts.0[TERRAIN_NAME_OFFSET..TERRAIN_NAME_OFFSET + 2]
            .copy_from_slice(&(kind as i16).to_le_bytes());
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in lines() {
        for kind in (0..TERRAIN_COUNT).chain([-1, -2, i16::MIN]) {
            for (lake, forest) in [(40, 41), (63, 30)] {
                oracle_input.extend(line);
                extend_with_i16s(&mut oracle_input, &[kind, lake, forest]);
                game.misc_words[MISC_LAKE] = lake;
                game.feature_words[FEATURE_FOREST] = forest;
                let mut ported_line = line;
                say_terrain(&mut ported_line, &game, kind);
                ported_results.extend(ported_line);
            }
        }
    }
    assert_matches_original("say_terrain", &oracle_input, &ported_results);
}

/// Each European power, with the capital kept, not kept, and kept by numbers other than
/// one, in two choices of the words.
///
/// Left out: nations that are no European power, which the port refuses.
#[test]
fn say_country_matches_the_original() {
    const MISC_THE: usize = 36;
    const WORD_CHOICES: [(i16, [i16; 4]); 2] = [(20, [10, 11, 12, 13]), (51, [33, 0, 63, 26])];

    let mut game = game_with_stored_texts();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in lines() {
        for nation in 0..EUROPEAN_NATION_COUNT {
            for capital_kept in [0, 1, -1, 0x100] {
                for (the, names) in WORD_CHOICES {
                    oracle_input.extend(line);
                    extend_with_i16s(&mut oracle_input, &[nation, capital_kept, the]);
                    extend_with_i16s(&mut oracle_input, &names);
                    game.misc_words[MISC_THE] = the;
                    game.nation_names = names;
                    let mut ported_line = line;
                    say_country(&game, nation, capital_kept, &mut ported_line);
                    ported_results.extend(ported_line);
                }
            }
        }
    }
    assert_matches_original("say_country", &oracle_input, &ported_results);
}

/// Every kind of unit the routine tells apart and two it does not, with every speciality
/// and the docks' second number for a plain colonist, someone untrained named and not
/// named, and the speciality's name a text, text 0 and no text.
///
/// Left out: specialities outside the table, which the port refuses.
#[test]
fn say_special_matches_the_original() {
    const UNIT_KIND_OFFSET: usize = 2;
    const UNIT_SPECIALTY_OFFSET: usize = 23;
    const SPECIALTY_NAME_OFFSET: usize = 0;
    const SPECIALTY_COUNT: i16 = 28;
    const COLONIST: i16 = 19;
    const COLONIST_FROM_DOCKS: i16 = 28;
    const MISC_EXPERT: usize = 4;
    const MISC_VETERAN: usize = 65;
    const KINDS: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 22];
    const VETERAN: i16 = 40;
    const EXPERT: i16 = 41;

    let mut game = game_with_stored_texts();
    game.misc_words[MISC_VETERAN] = VETERAN;
    game.misc_words[MISC_EXPERT] = EXPERT;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in lines() {
        for kind in KINDS {
            for specialty in 0..=SPECIALTY_COUNT {
                let named_specialty = if specialty == COLONIST_FROM_DOCKS {
                    COLONIST
                } else {
                    specialty
                };
                for untrained_named in [0, 1, -1] {
                    for name in [named_specialty, 0, -1, i16::MIN] {
                        oracle_input.extend(line);
                        oracle_input.extend([kind, specialty as u8]);
                        extend_with_i16s(
                            &mut oracle_input,
                            &[untrained_named, named_specialty, name, VETERAN, EXPERT],
                        );
                        for (index, record) in game.specialties.iter_mut().enumerate() {
                            record.0[SPECIALTY_NAME_OFFSET..SPECIALTY_NAME_OFFSET + 2]
                                .copy_from_slice(&(index as i16).to_le_bytes());
                        }
                        game.specialties[named_specialty as usize].0
                            [SPECIALTY_NAME_OFFSET..SPECIALTY_NAME_OFFSET + 2]
                            .copy_from_slice(&name.to_le_bytes());
                        game.units.records[0].0[UNIT_KIND_OFFSET] = kind;
                        game.units.records[0].0[UNIT_SPECIALTY_OFFSET] = specialty as u8;
                        let mut ported_line = line;
                        say_special(&mut ported_line, &game, 0, untrained_named);
                        ported_results.extend(ported_line);
                    }
                }
            }
        }
    }
    assert_matches_original("say_special", &oracle_input, &ported_results);
}

/// Numbers around where the fathers start in their list, the ends of the 16-bit range, and
/// one that wraps when the start is taken off; over lines that already hold a text, which
/// the routine writes over.
#[test]
fn freedom_name_matches_the_original() {
    const FOUNDING_FREEDOM: usize = 5;
    const NUMBERS: [i16; 9] = [24, 25, 23, 0, 80, 1024, i16::MAX, i16::MIN, i16::MIN + 23];

    let mut game = game_with_stored_texts();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in lines() {
        for number in NUMBERS {
            for word in [30, 63] {
                oracle_input.extend(line);
                extend_with_i16s(&mut oracle_input, &[number, word]);
                game.founding_words[FOUNDING_FREEDOM] = word;
                let mut ported_line = line;
                freedom_name(&game, number, &mut ported_line);
                ported_results.extend(ported_line);
            }
        }
    }
    assert_matches_original("freedom_name", &oracle_input, &ported_results);
}

/// Each European power asked about, with every pair of powers as the two sides and the
/// game's flags with and without independence declared.
///
/// Left out: nations and sides that are no European power, which the port refuses where it
/// would read their land.
#[test]
fn get_america_name_matches_the_original() {
    const HEADER_GAME_FLAGS_OFFSET: usize = 2;
    const HEADER_PLAYER_NATION_OFFSET: usize = 24;
    const HEADER_MOTHER_COUNTRY_OFFSET: usize = 82;
    const FLAGS: [i16; 4] = [0, 1, 2, -1];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for flags in FLAGS {
        for player_nation in 0..EUROPEAN_NATION_COUNT {
            for mother_country in 0..EUROPEAN_NATION_COUNT {
                for nation in 0..EUROPEAN_NATION_COUNT {
                    extend_with_i16s(
                        &mut oracle_input,
                        &[flags, player_nation, mother_country, nation],
                    );
                    for (offset, value) in [
                        (HEADER_GAME_FLAGS_OFFSET, flags),
                        (HEADER_PLAYER_NATION_OFFSET, player_nation),
                        (HEADER_MOTHER_COUNTRY_OFFSET, mother_country),
                    ] {
                        game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
                    }
                    let name = get_america_name(&game, nation);
                    let table_start = game.nation_texts.as_ptr() as usize;
                    let place = (name.as_ptr() as usize - table_start) as i16;
                    ported_results.extend(place.to_le_bytes());
                }
            }
        }
    }
    assert_matches_original("get_america_name", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "say_country makes character 0xc9 small")]
fn say_country_refuses_to_make_a_character_above_0x7f_small() {
    let mut game = game_with_stored_texts();
    game.misc_words[36] = 1;
    let mut line = [0; LINE_BYTES];
    line[0] = 0xc9;
    say_country(&game, 3, 0, &mut line);
}

#[test]
#[should_panic(expected = "say_country reads the name of nation 4")]
fn say_country_refuses_a_nation_that_is_no_european_power() {
    say_country(&game_with_stored_texts(), 4, 1, &mut [0; LINE_BYTES]);
}

#[test]
#[should_panic(expected = "get_america_name reads the land of nation -1")]
fn get_america_name_refuses_a_nation_that_is_no_european_power() {
    get_america_name(&Game::blank(), -1);
}

/// The first name slot, one between and the last, for each European power, with the
/// capital kept and not, and two choices of the words.
#[test]
fn popup_country_matches_the_original() {
    const MISC_THE: usize = 36;
    const WORD_CHOICES: [(i16, [i16; 4]); 2] = [(20, [10, 11, 12, 13]), (51, [33, 0, 63, 26])];
    const SLOTS: [i16; 3] = [0, 3, 6];
    const COUNTRY_SLOTS_PATTERN_SALT: usize = 61;

    let mut patterned_game = game_with_stored_texts();
    for (position, byte) in patterned_game
        .message_arguments
        .names
        .iter_mut()
        .enumerate()
    {
        *byte = pattern_byte(position, COUNTRY_SLOTS_PATTERN_SALT);
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for slot in SLOTS {
        for nation in 0..EUROPEAN_NATION_COUNT {
            for capital_kept in [0, 1, -1, 0x100] {
                for (the, names) in WORD_CHOICES {
                    extend_with_i16s(&mut oracle_input, &[slot, nation, capital_kept, the]);
                    extend_with_i16s(&mut oracle_input, &names);
                    let mut game = patterned_game.clone();
                    game.misc_words[MISC_THE] = the;
                    game.nation_names = names;
                    popup_country(&mut game, slot, capital_kept, nation);
                    ported_results.extend(game.message_arguments.names);
                }
            }
        }
    }
    assert_matches_original("popup_country", &oracle_input, &ported_results);
}
