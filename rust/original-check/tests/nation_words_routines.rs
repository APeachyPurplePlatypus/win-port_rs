//! The routines that give the word for a nation give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::nation_words::{
    get_adjective, get_name, get_true_adjective, get_true_name, TRIBE_WORDS_RECORD_BYTES,
};
use original_check::{assert_matches_original, pattern_byte};

const GAME_FLAGS_OFFSET: usize = 2;
const PLAYER_NATION_OFFSET: usize = 24;
const MOTHER_COUNTRY_OFFSET: usize = 82;

/// These match `oracle/groups/nation_words.c`.
const TRIBE_WORDS_PATTERN_SALT: usize = 17;
const NATION_ADJECTIVE_PATTERN_SALT: usize = 29;
const MISC_WORDS_PATTERN_SALT: usize = 43;

const WORD_BYTES: usize = 2;
const FIRST_TRIBE_NATION: i16 = 4;
const LAST_TRIBE_NATION: i16 = 11;

fn fill_words_with_pattern(words: &mut [i16], salt: usize) {
    for (index, word) in words.iter_mut().enumerate() {
        let position = index * WORD_BYTES;
        *word = i16::from_le_bytes([
            pattern_byte(position, salt),
            pattern_byte(position + 1, salt),
        ]);
    }
}

fn game_with_patterned_words() -> Game {
    let mut game = Game::blank();
    for (tribe, record) in game.tribe_words.iter_mut().enumerate() {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            let position = tribe * TRIBE_WORDS_RECORD_BYTES + offset;
            *byte = pattern_byte(position, TRIBE_WORDS_PATTERN_SALT);
        }
    }
    fill_words_with_pattern(&mut game.nation_adjectives, NATION_ADJECTIVE_PATTERN_SALT);
    fill_words_with_pattern(&mut game.misc_words, MISC_WORDS_PATTERN_SALT);
    game
}

fn write_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + WORD_BYTES].copy_from_slice(&value.to_le_bytes());
}

/// Flags with the independence bit clear and set, alone and among every other bit; the
/// player and the mother country each as every European power, as a tribe and as a negative
/// number; and every nation from the negative ones to the last tribe.
///
/// Left out: a negative nation that is neither side of a declared war of independence. The
/// original reads before its adjective table there, and the port refuses. Also left out:
/// nations past the last tribe, which read past the tribes' words. Nothing is left out for
/// width: the routines do no arithmetic that could overflow.
fn assert_word_routine_matches(routine: &str, ported_routine: fn(&Game, i16) -> i16) {
    const FLAGS: [i16; 6] = [0, 1, 2, 3, -2, -1];
    const INDEPENDENCE_DECLARED_FLAG: i16 = 1;
    const SIDES: std::ops::RangeInclusive<i16> = -2..=5;
    const NATIONS: std::ops::RangeInclusive<i16> = -2..=LAST_TRIBE_NATION;

    let mut game = game_with_patterned_words();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for flags in FLAGS {
        let is_independence_declared = flags & INDEPENDENCE_DECLARED_FLAG != 0;
        for player_nation in SIDES {
            for mother_country in SIDES {
                for nation in NATIONS {
                    let is_a_side = nation == player_nation || nation == mother_country;
                    let takes_word_of_a_side = is_independence_declared && is_a_side;
                    if nation < 0 && !takes_word_of_a_side {
                        continue;
                    }
                    for value in [flags, player_nation, mother_country, nation] {
                        oracle_input.extend(value.to_le_bytes());
                    }
                    write_header_i16(&mut game, GAME_FLAGS_OFFSET, flags);
                    write_header_i16(&mut game, PLAYER_NATION_OFFSET, player_nation);
                    write_header_i16(&mut game, MOTHER_COUNTRY_OFFSET, mother_country);
                    ported_results.extend(ported_routine(&game, nation).to_le_bytes());
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn get_name_matches_the_original() {
    assert_word_routine_matches("get_name", get_name);
}

#[test]
fn get_adjective_matches_the_original() {
    assert_word_routine_matches("get_adjective", get_adjective);
}

/// Every nation from the first European power to the last tribe, with the game's flags and
/// the two sides set every way `get_adjective` tells apart, none of which may change the
/// answer here.
///
/// Left out: negative nations and nations past the last tribe, which the port refuses.
fn assert_true_word_routine_matches(routine: &str, ported_routine: fn(&Game, i16) -> i16) {
    const FLAGS: [i16; 3] = [0, 1, -1];
    const SIDES: std::ops::RangeInclusive<i16> = -1..=4;

    let mut game = game_with_patterned_words();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for flags in FLAGS {
        for player_nation in SIDES {
            for mother_country in SIDES {
                for nation in 0..=LAST_TRIBE_NATION {
                    for value in [flags, player_nation, mother_country, nation] {
                        oracle_input.extend(value.to_le_bytes());
                    }
                    write_header_i16(&mut game, GAME_FLAGS_OFFSET, flags);
                    write_header_i16(&mut game, PLAYER_NATION_OFFSET, player_nation);
                    write_header_i16(&mut game, MOTHER_COUNTRY_OFFSET, mother_country);
                    ported_results.extend(ported_routine(&game, nation).to_le_bytes());
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn get_true_adjective_matches_the_original() {
    assert_true_word_routine_matches("get_true_adjective", get_true_adjective);
}

#[test]
fn get_true_name_matches_the_original() {
    assert_true_word_routine_matches("get_true_name", get_true_name);
}

#[test]
#[should_panic(expected = "get_true_adjective reads adjective -1")]
fn a_negative_nation_has_no_true_adjective() {
    get_true_adjective(&Game::blank(), -1);
}

#[test]
#[should_panic(expected = "get_name reads adjective -1")]
fn a_negative_nation_without_a_word_of_its_own_is_refused() {
    get_name(&Game::blank(), -1);
}

#[test]
#[should_panic(expected = "get_adjective reads byte 50")]
fn a_nation_past_the_last_tribe_is_refused() {
    get_adjective(&Game::blank(), LAST_TRIBE_NATION + 1);
}

#[test]
fn the_first_tribe_is_the_first_record_of_the_tribes_words() {
    let game = game_with_patterned_words();
    let first_record = game.tribe_words[0].0;
    let plural_noun = i16::from_le_bytes([first_record[0], first_record[1]]);
    assert_eq!(get_name(&game, FIRST_TRIBE_NATION), plural_noun);
}

#[test]
#[should_panic(expected = "get_true_name reads adjective -1")]
fn a_negative_nation_has_no_true_name() {
    get_true_name(&Game::blank(), -1);
}
