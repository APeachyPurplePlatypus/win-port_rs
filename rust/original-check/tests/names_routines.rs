//! The routines that look up what a nation or a construction item is called, add a stored
//! text to a line, and store the names and numbers a message mentions give the same results
//! as the original ones.
//!
//! The tables of text numbers, the pool and the buffers are filled by the cases themselves,
//! never with the game's own data. Cases in which the original would read or write outside
//! the table or the buffer it was given are left out of the comparison: the port refuses
//! those, which the tests at the end show, and what the original does there depends on what
//! lies beside the table.
//!
//! The original routines call two routines of the 1995 runtime library, one that appends a
//! text and one that copies it. The oracle links stand-ins for them, so these comparisons
//! show that the port agrees with the game's routines on top of those stand-ins, not with
//! the 1995 library itself.

use colonization_rules::building::{Building, NAME_OFFSET as BUILDING_NAME_OFFSET};
use colonization_rules::game::Game;
use colonization_rules::message_slots::{
    set_name_slot, set_name_slot_1008_cdca, set_name_slot_1010_e658, set_name_slot_1018_b3f6,
    set_name_slot_1020_a94a, set_name_slot_1028_e412, set_name_slot_1038_8775,
    set_name_slot_1048_de36, set_text_arg_i_1010_ebb0, set_text_arg_i_1020_a926,
    set_text_arg_i_1030_eb46, set_text_arg_i_1038_86cc, set_text_arg_i_1048_db6a, MessageSlots,
    NAME_SLOT_BYTES, NAME_SLOT_COUNT, NUMBER_SLOT_COUNT,
};
use colonization_rules::names::{get_adjective, get_name, get_production_name, TextNumber};
use colonization_rules::record::{write_i16, Record};
use colonization_rules::text::{
    period_string, plus_string, say_string, strings, TextPool, BEYOND_COUNT_TEXT_BYTES,
};
use colonization_rules::unit_type::{UnitType, NAME_OFFSET as UNIT_TYPE_NAME_OFFSET};
use original_check::{assert_matches_original, pattern_byte};

/// The line buffer size the oracle's line runners read with each case.
const LINE_BYTES: usize = 24;

type Line = [u8; LINE_BYTES];

/// What a line buffer holds after the terminator of its text.
#[derive(Clone, Copy)]
enum AfterText {
    /// Bytes that all differ and are not zero, so a write past the new terminator shows.
    DistinctBytes,
    Zeros,
    /// Distinct bytes with one more terminator in the buffer's last byte.
    SecondTerminator,
}

const AFTER_TEXTS: [AfterText; 3] = [
    AfterText::DistinctBytes,
    AfterText::Zeros,
    AfterText::SecondTerminator,
];

/// A line buffer holding a text of `text_length` bytes that all differ.
fn line_holding(text_length: usize, after_text: AfterText) -> Line {
    const FIRST_BYTE_AFTER_TEXT: u8 = 0x80;

    let mut line: Line = std::array::from_fn(|position| match after_text {
        _ if position < text_length => position as u8 + 1,
        AfterText::Zeros => 0,
        _ => FIRST_BYTE_AFTER_TEXT + position as u8,
    });
    line[text_length] = 0;
    if matches!(after_text, AfterText::SecondTerminator) {
        line[LINE_BYTES - 1] = 0;
    }
    line
}

/// Every line an addition of `addition_length` bytes still fits: each text length from empty
/// to the longest that leaves room, with each kind of content after the text.
///
/// Left out: longer texts, where the original writes past the buffer.
fn lines_with_room_for(addition_length: usize) -> Vec<Line> {
    let longest_text = LINE_BYTES - 1 - addition_length;
    let mut lines = Vec::new();
    for text_length in 0..=longest_text {
        lines.extend(AFTER_TEXTS.map(|after_text| line_holding(text_length, after_text)));
    }
    lines
}

fn assert_piece_matches(routine: &str, piece_length: usize, add_piece: fn(&mut [u8])) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut line in lines_with_room_for(piece_length) {
        oracle_input.extend(line);
        add_piece(&mut line);
        ported_results.extend(line);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn period_string_matches_the_original() {
    assert_piece_matches("period_string", 3, period_string);
}

#[test]
fn plus_string_matches_the_original() {
    assert_piece_matches("plus_string", 1, plus_string);
}

/// The pool size the oracle's `say_string` runner reads with each case.
const SAY_STRING_POOL_BYTES: usize = 32;

/// A pool whose bytes all differ and are not zero, except for a terminator at each of
/// `terminator_positions`.
fn pool_with_terminators_at(terminator_positions: &[usize]) -> Vec<u8> {
    let mut pool: Vec<u8> = (0..SAY_STRING_POOL_BYTES)
        .map(|position| 0xc0 + position as u8)
        .collect();
    for position in terminator_positions {
        pool[*position] = 0;
    }
    pool
}

struct SayStringCase {
    pool: TextPool,
    line: Line,
    number: i16,
}

/// Texts of several lengths (empty ones among them) added to every line they still fit,
/// with the count at, below and above the number, so that the text comes from the pool, from
/// the pool at the number equal to the count (B60), and from the text for a number past the
/// count.
///
/// Left out: what `strings` itself is not compared on (a negative number not above the
/// count, a number that steps past the pool's last terminator), a text too long for the
/// 24-byte line, and lines the text does not fit, where the original writes past the buffer.
fn say_string_cases() -> Vec<SayStringCase> {
    const TERMINATOR_LAYOUTS: [&[usize]; 3] = [
        &[3, 4, 10, 31],
        &[0, 1, 2, 31],
        &[5, 11, 17, 23, 29, 30, 31],
    ];
    const BEYOND_COUNT_TEXTS: [[u8; BEYOND_COUNT_TEXT_BYTES]; 2] =
        [[0, 0x91, 0x92, 0x93, 0x94], [0xa1, 0xa2, 0xa3, 0xa4, 0]];

    let mut cases = Vec::new();
    for terminator_positions in TERMINATOR_LAYOUTS {
        let texts_in_pool = terminator_positions.len() as i16;
        for beyond_count_text in BEYOND_COUNT_TEXTS {
            for number in 0..texts_in_pool {
                for count in [number - 1, number, texts_in_pool] {
                    let pool = TextPool {
                        bytes: pool_with_terminators_at(terminator_positions),
                        count,
                        beyond_count_text,
                    };
                    let addition_length = strings(&pool, number).len();
                    if addition_length > LINE_BYTES - 1 {
                        continue;
                    }
                    for line in lines_with_room_for(addition_length) {
                        cases.push(SayStringCase {
                            pool: pool.clone(),
                            line,
                            number,
                        });
                    }
                }
            }
        }
    }
    cases
}

#[test]
fn say_string_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in say_string_cases() {
        oracle_input.extend(&case.pool.bytes);
        oracle_input.extend(case.pool.count.to_le_bytes());
        oracle_input.extend(case.pool.beyond_count_text);
        oracle_input.extend(case.line);
        oracle_input.extend(case.number.to_le_bytes());

        let mut line = case.line;
        say_string(&mut line, &case.pool, case.number);
        ported_results.extend(line);
    }
    assert_matches_original("say_string", &oracle_input, &ported_results);
}

/// Salts for the name tables the oracle's nation-word runners fill. They match
/// `oracle/groups/names.c`.
const TRIBE_NAME_PATTERN_SALT: usize = 11;
const NATION_ADJECTIVE_PATTERN_SALT: usize = 13;
const MISC_WORD_PATTERN_SALT: usize = 17;

fn fill_with_pattern<R: Record + AsMut<[u8]>>(table: &mut [R], salt: usize) {
    for (record_index, record) in table.iter_mut().enumerate() {
        for (offset, byte) in record.as_mut().iter_mut().enumerate() {
            *byte = pattern_byte(record_index * R::BYTE_COUNT + offset, salt);
        }
    }
}

const GAME_FLAGS_OFFSET: usize = 2;
const PLAYER_NATION_OFFSET: usize = 24;
const MOTHER_COUNTRY_OFFSET: usize = 82;

#[derive(Clone, Copy)]
struct NationWordCase {
    game_flags: i16,
    player_nation: i16,
    mother_country: i16,
    nation: i16,
}

/// Every nation from 0 to 11 with every player's nation and mother country from -1 to 12,
/// under flag words that have the independence bit clear and set with other bits around it;
/// then the negative nations that the original answers without reading a table, because
/// independence is declared and the nation is the player's or the mother country.
///
/// Left out: a nation of 12 or more, which reads past the tribes' names, and a negative
/// nation that no war word applies to, which reads before the adjective table.
fn nation_word_cases() -> Vec<NationWordCase> {
    const FLAG_WORDS: [i16; 6] = [0, 1, 2, 3, -2, -1];
    const DECLARED: i16 = 1;

    let mut cases = Vec::new();
    for game_flags in FLAG_WORDS {
        for player_nation in -1..=12 {
            for mother_country in -1..=12 {
                for nation in 0..=11 {
                    cases.push(NationWordCase {
                        game_flags,
                        player_nation,
                        mother_country,
                        nation,
                    });
                }
            }
        }
    }
    for nation in [-1, -2, i16::MIN] {
        for other_nation in [nation, 0, 5] {
            cases.push(NationWordCase {
                game_flags: DECLARED,
                player_nation: nation,
                mother_country: other_nation,
                nation,
            });
            cases.push(NationWordCase {
                game_flags: DECLARED,
                player_nation: other_nation,
                mother_country: nation,
                nation,
            });
        }
    }
    cases
}

fn game_with_patterned_name_tables() -> Game {
    let mut game = Game::blank();
    fill_with_pattern(&mut game.tribe_names, TRIBE_NAME_PATTERN_SALT);
    fill_with_pattern(&mut game.nation_adjectives, NATION_ADJECTIVE_PATTERN_SALT);
    fill_with_pattern(&mut game.misc_words, MISC_WORD_PATTERN_SALT);
    game
}

fn assert_nation_word_matches(routine: &str, look_up: fn(&Game, i16) -> i16) {
    let mut game = game_with_patterned_name_tables();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in nation_word_cases() {
        oracle_input.extend(case.game_flags.to_le_bytes());
        oracle_input.extend(case.player_nation.to_le_bytes());
        oracle_input.extend(case.mother_country.to_le_bytes());
        oracle_input.extend(case.nation.to_le_bytes());

        write_i16(&mut game.header.0, GAME_FLAGS_OFFSET, case.game_flags);
        write_i16(&mut game.header.0, PLAYER_NATION_OFFSET, case.player_nation);
        write_i16(
            &mut game.header.0,
            MOTHER_COUNTRY_OFFSET,
            case.mother_country,
        );
        ported_results.extend(look_up(&game, case.nation).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn get_name_matches_the_original() {
    assert_nation_word_matches("get_name", get_name);
}

#[test]
fn get_adjective_matches_the_original() {
    assert_nation_word_matches("get_adjective", get_adjective);
}

/// The pool size the oracle's `get_production_name` runner reads with each case.
const PRODUCTION_POOL_BYTES: usize = 256;
const PRODUCTION_TEXT_BYTES: usize = 3;
/// The texts of three bytes that fit the pool; the pool's last byte is one more, empty.
const PRODUCTION_TEXT_COUNT: i16 = (PRODUCTION_POOL_BYTES / PRODUCTION_TEXT_BYTES) as i16;
const ANSWER_FROM_BEYOND_COUNT_TEXT: i16 = -1;

/// A pool of two-byte texts, so that where a text starts says which number it has.
fn production_pool(count: i16) -> TextPool {
    let bytes = (0..PRODUCTION_POOL_BYTES)
        .map(|position| match position % PRODUCTION_TEXT_BYTES {
            2 => 0,
            _ if position == PRODUCTION_POOL_BYTES - 1 => 0,
            _ => 0x40 + (position % 0x80) as u8,
        })
        .collect();
    TextPool {
        bytes,
        count,
        beyond_count_text: [0xb1, 0xb2, 0xb3, 0, 0xb4],
    }
}

const BUILDING_PATTERN_SALT: usize = 19;
const UNIT_TYPE_PATTERN_SALT: usize = 23;
const FIRST_UNIT_TYPE_NAME: i16 = 42;

/// How a case numbers the names: which text each building, unit type and misc word has.
struct NameNumbering {
    count: i16,
    building_name: fn(i16) -> i16,
    unit_type_name: fn(i16) -> i16,
    misc_word: fn(i16) -> i16,
}

/// Every record with a name of its own, all inside the count; then the buildings' names in
/// reverse with a count that puts some past it (the text for a number past the count), one
/// equal to it (B60) and the rest below, and the unit types' names where the buildings' were.
const NAME_NUMBERINGS: [NameNumbering; 2] = [
    NameNumbering {
        count: PRODUCTION_TEXT_COUNT,
        building_name: |building| building,
        unit_type_name: |unit_type| FIRST_UNIT_TYPE_NAME + unit_type,
        misc_word: |word| 66 + word % 19,
    },
    NameNumbering {
        count: 60,
        building_name: |building| 84 - building,
        unit_type_name: |unit_type| unit_type,
        misc_word: |word| 30 + word % 7,
    },
];

fn game_with_names_numbered(numbering: &NameNumbering) -> Game {
    let mut game = Game::blank();
    fill_with_pattern(&mut game.buildings, BUILDING_PATTERN_SALT);
    fill_with_pattern(&mut game.unit_types, UNIT_TYPE_PATTERN_SALT);
    for (index, building) in game.buildings.iter_mut().enumerate() {
        let name = (numbering.building_name)(index as i16);
        write_i16(&mut building.0, BUILDING_NAME_OFFSET, name);
    }
    for (index, unit_type) in game.unit_types.iter_mut().enumerate() {
        let name = (numbering.unit_type_name)(index as i16);
        write_i16(&mut unit_type.0, UNIT_TYPE_NAME_OFFSET, name);
    }
    for (index, word) in game.misc_words.iter_mut().enumerate() {
        write_i16(&mut word.0, 0, (numbering.misc_word)(index as i16));
    }
    game.text_pool = production_pool(numbering.count);
    game
}

fn table_bytes<R: Record>(table: &[R]) -> Vec<u8> {
    table
        .iter()
        .flat_map(|record| record.bytes().to_vec())
        .collect()
}

fn production_oracle_input(game: &Game, item: i16) -> Vec<u8> {
    let mut input = table_bytes::<Building>(&game.buildings);
    input.extend(table_bytes::<UnitType>(&game.unit_types));
    input.extend(table_bytes::<TextNumber>(&game.misc_words));
    input.extend(&game.text_pool.bytes);
    input.extend(game.text_pool.count.to_le_bytes());
    input.extend(game.text_pool.beyond_count_text);
    input.extend(item.to_le_bytes());
    input
}

fn ported_production_name(game: &Game, item: i16) -> Vec<u8> {
    let name = get_production_name(game, item);

    let pool_addresses = game.text_pool.bytes.as_ptr_range();
    let start_in_pool = if pool_addresses.contains(&name.as_ptr()) {
        (name.as_ptr() as usize - pool_addresses.start as usize) as i16
    } else {
        ANSWER_FROM_BEYOND_COUNT_TEXT
    };
    let mut result = start_in_pool.to_le_bytes().to_vec();
    result.extend((name.len() as i16).to_le_bytes());
    result
}

/// Every item from below zero to past the last unit, and the ends of the 16-bit range, under
/// each numbering of the names. Nothing is left out for width: the one subtraction is on an
/// item that is not negative.
#[test]
fn get_production_name_matches_the_original() {
    const ITEMS_AROUND_THE_REAL_ONES: std::ops::RangeInclusive<i16> = -3..=60;
    const FAR_ITEMS: [i16; 4] = [i16::MIN, -1000, 1000, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for numbering in &NAME_NUMBERINGS {
        let game = game_with_names_numbered(numbering);
        for item in ITEMS_AROUND_THE_REAL_ONES.chain(FAR_ITEMS) {
            oracle_input.extend(production_oracle_input(&game, item));
            ported_results.extend(ported_production_name(&game, item));
        }
    }
    assert_matches_original("get_production_name", &oracle_input, &ported_results);
}

const NAME_SLOT_PATTERN_SALT: usize = 29;
const NUMBER_SLOT_PATTERN_SALT: usize = 37;

/// Slots in which every byte is set and depends on where it is, so a stray write shows.
fn patterned_message_slots() -> MessageSlots {
    let mut slots = MessageSlots::EMPTY;
    for (position, byte) in slots.names.iter_mut().enumerate() {
        *byte = pattern_byte(position, NAME_SLOT_PATTERN_SALT) | 1;
    }
    for (slot, number) in slots.numbers.iter_mut().enumerate() {
        let number_bytes: [u8; 4] =
            std::array::from_fn(|byte| pattern_byte(slot * 4 + byte, NUMBER_SLOT_PATTERN_SALT));
        *number = i32::from_le_bytes(number_bytes);
    }
    slots
}

fn message_slot_bytes(slots: &MessageSlots) -> Vec<u8> {
    let mut bytes = slots.names.to_vec();
    for number in slots.numbers {
        bytes.extend(number.to_le_bytes());
    }
    bytes
}

/// The bytes the oracle's name-slot runners read the name from.
const NAME_ARGUMENT_BYTES: usize = 96;

/// A name of `length` bytes that all differ, its terminator, and then bytes that are not
/// part of it.
fn name_argument(length: usize) -> [u8; NAME_ARGUMENT_BYTES] {
    let mut argument: [u8; NAME_ARGUMENT_BYTES] =
        std::array::from_fn(|position| 0x21 + position as u8);
    argument[length] = 0;
    argument
}

/// Every slot with every name length from empty to 79 bytes, which fills the slot exactly;
/// and for every slot but the last, the lengths from 80 to 95, which run on into the next
/// slot.
///
/// Left out: a slot number outside the seven, and a name of 80 bytes or more in the last
/// slot. The original writes outside the name slots there.
fn name_slot_cases() -> Vec<(i16, [u8; NAME_ARGUMENT_BYTES])> {
    let last_slot = NAME_SLOT_COUNT - 1;
    let mut cases = Vec::new();
    for slot in 0..NAME_SLOT_COUNT {
        let longest_name = if slot == last_slot {
            NAME_SLOT_BYTES - 1
        } else {
            NAME_ARGUMENT_BYTES - 1
        };
        for length in 0..=longest_name {
            cases.push((slot as i16, name_argument(length)));
        }
    }
    cases
}

fn assert_name_slot_routine_matches(routine: &str, store_name: fn(&mut MessageSlots, i16, &[u8])) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (slot, name) in name_slot_cases() {
        let mut slots = patterned_message_slots();
        oracle_input.extend(message_slot_bytes(&slots));
        oracle_input.extend(slot.to_le_bytes());
        oracle_input.extend(name);

        store_name(&mut slots, slot, &name);
        ported_results.extend(message_slot_bytes(&slots));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn set_name_slot_matches_the_original() {
    assert_name_slot_routine_matches("set_name_slot", set_name_slot);
}

#[test]
fn set_name_slot_1008_cdca_matches_the_original() {
    assert_name_slot_routine_matches("set_name_slot_1008_cdca", set_name_slot_1008_cdca);
}

#[test]
fn set_name_slot_1010_e658_matches_the_original() {
    assert_name_slot_routine_matches("set_name_slot_1010_e658", set_name_slot_1010_e658);
}

#[test]
fn set_name_slot_1018_b3f6_matches_the_original() {
    assert_name_slot_routine_matches("set_name_slot_1018_b3f6", set_name_slot_1018_b3f6);
}

#[test]
fn set_name_slot_1020_a94a_matches_the_original() {
    assert_name_slot_routine_matches("set_name_slot_1020_a94a", set_name_slot_1020_a94a);
}

#[test]
fn set_name_slot_1028_e412_matches_the_original() {
    assert_name_slot_routine_matches("set_name_slot_1028_e412", set_name_slot_1028_e412);
}

#[test]
fn set_name_slot_1038_8775_matches_the_original() {
    assert_name_slot_routine_matches("set_name_slot_1038_8775", set_name_slot_1038_8775);
}

#[test]
fn set_name_slot_1048_de36_matches_the_original() {
    assert_name_slot_routine_matches("set_name_slot_1048_de36", set_name_slot_1048_de36);
}

/// Every 16-bit number, each in the slot its value picks so that all six slots take numbers
/// of both signs; then the ends of the range and the numbers around zero in every slot.
/// Nothing is left out for width: the number is widened, not calculated with.
///
/// Left out: a slot number outside the six, where the original writes outside the slots.
fn number_slot_cases() -> Vec<(i16, i16)> {
    const NUMBERS_FOR_EVERY_SLOT: [i16; 6] = [i16::MIN, -256, -1, 0, 1, i16::MAX];

    let slot_count = NUMBER_SLOT_COUNT as i16;
    let mut cases: Vec<(i16, i16)> = (i16::MIN..=i16::MAX)
        .map(|number| (number.rem_euclid(slot_count), number))
        .collect();
    for slot in 0..slot_count {
        cases.extend(NUMBERS_FOR_EVERY_SLOT.map(|number| (slot, number)));
    }
    cases
}

fn assert_number_slot_routine_matches(
    routine: &str,
    store_number: fn(&mut MessageSlots, i16, i16),
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (slot, number) in number_slot_cases() {
        let mut slots = patterned_message_slots();
        oracle_input.extend(message_slot_bytes(&slots));
        oracle_input.extend(slot.to_le_bytes());
        oracle_input.extend(number.to_le_bytes());

        store_number(&mut slots, slot, number);
        ported_results.extend(message_slot_bytes(&slots));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn set_text_arg_i_1010_ebb0_matches_the_original() {
    assert_number_slot_routine_matches("set_text_arg_i_1010_ebb0", set_text_arg_i_1010_ebb0);
}

#[test]
fn set_text_arg_i_1020_a926_matches_the_original() {
    assert_number_slot_routine_matches("set_text_arg_i_1020_a926", set_text_arg_i_1020_a926);
}

#[test]
fn set_text_arg_i_1030_eb46_matches_the_original() {
    assert_number_slot_routine_matches("set_text_arg_i_1030_eb46", set_text_arg_i_1030_eb46);
}

#[test]
fn set_text_arg_i_1038_86cc_matches_the_original() {
    assert_number_slot_routine_matches("set_text_arg_i_1038_86cc", set_text_arg_i_1038_86cc);
}

#[test]
fn set_text_arg_i_1048_db6a_matches_the_original() {
    assert_number_slot_routine_matches("set_text_arg_i_1048_db6a", set_text_arg_i_1048_db6a);
}

#[test]
fn a_name_without_a_terminator_is_stored_whole() {
    let mut slots = patterned_message_slots();
    set_name_slot(&mut slots, 2, b"abc");
    let start = 2 * NAME_SLOT_BYTES;
    assert_eq!(&slots.names[start..start + 4], b"abc\0");
}

#[test]
#[should_panic(expected = "say_string would write byte 24")]
fn a_stored_text_that_does_not_fit_the_line_is_refused() {
    let pool = TextPool {
        bytes: pool_with_terminators_at(&[3, 31]),
        count: 2,
        beyond_count_text: [0; BEYOND_COUNT_TEXT_BYTES],
    };
    let mut line = line_holding(LINE_BYTES - 3, AfterText::Zeros);
    say_string(&mut line, &pool, 0);
}

#[test]
#[should_panic(expected = "get_adjective reads byte 50 of a table that holds 48")]
fn a_nation_past_the_last_tribe_is_refused() {
    get_adjective(&game_with_patterned_name_tables(), 12);
}

#[test]
#[should_panic(expected = "get_name reads byte -2 of a table that holds 8")]
fn a_negative_nation_with_no_war_word_is_refused() {
    get_name(&game_with_patterned_name_tables(), -1);
}

#[test]
#[should_panic(expected = "set_name_slot_1038_8775 writes name slot 7 of 7")]
fn a_name_slot_past_the_last_is_refused() {
    set_name_slot_1038_8775(&mut patterned_message_slots(), 7, b"");
}

#[test]
#[should_panic(expected = "set_name_slot would write byte 560")]
fn a_name_that_runs_past_the_last_slot_is_refused() {
    let name = [b'a'; NAME_SLOT_BYTES];
    set_name_slot(&mut patterned_message_slots(), 6, &name);
}

#[test]
#[should_panic(expected = "set_text_arg_i_1048_db6a writes number slot -1 of 6")]
fn a_number_slot_outside_the_six_is_refused() {
    set_text_arg_i_1048_db6a(&mut patterned_message_slots(), -1, 5);
}
