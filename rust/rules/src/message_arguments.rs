//! What a message is filled in with: the names and numbers the game sets before it shows a
//! text that has places for them.

use crate::game::Game;
use crate::text::{
    append_text, say_string, strings, terminated_text, write_decimal, LONGEST_NUMBER_BYTES,
};
use crate::text_edit::atol_1050_8de2;

pub const NAME_SLOT_COUNT: usize = 7;
pub const NAME_SLOT_BYTES: usize = 80;
pub const NUMBER_COUNT: usize = 6;

const NAME_TABLE_BYTES: usize = NAME_SLOT_COUNT * NAME_SLOT_BYTES;
const NUMBER_BYTES: usize = 4;
const TERMINATOR: u8 = 0;

/// The names and numbers waiting to be put into the next message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageArguments {
    /// The name slots end to end, each a text ended by a zero byte.
    pub names: [u8; NAME_TABLE_BYTES],
    pub numbers: [i32; NUMBER_COUNT],
}

impl MessageArguments {
    pub const BLANK: MessageArguments = MessageArguments {
        names: [0; NAME_TABLE_BYTES],
        numbers: [0; NUMBER_COUNT],
    };
}

/// Where entry `index` of a table starts, in bytes from the table's start, as the original's
/// 16-bit arithmetic leaves it.
fn entry_position(index: i16, entry_bytes: usize) -> usize {
    usize::from(index.wrapping_mul(entry_bytes as i16) as u16)
}

/// Copies `name` and a terminator to the start of a name slot. The original checks neither
/// the slot nor the length, so a name too long for its slot runs on into the next one.
///
/// Panics, naming `routine`, when the copy would leave the name slots: the original would
/// write over whatever lies beside them, and no routine has been shown to do so.
fn store_name(arguments: &mut MessageArguments, slot: i16, name: &[u8], routine: &str) {
    let start = entry_position(slot, NAME_SLOT_BYTES);
    let terminator_position = start + name.len();
    assert!(
        terminator_position < NAME_TABLE_BYTES,
        "{routine} would write byte {terminator_position} of name slots that hold \
         {NAME_TABLE_BYTES}"
    );
    arguments.names[start..terminator_position].copy_from_slice(name);
    arguments.names[terminator_position] = TERMINATOR;
}

/// Panics, naming `routine`, when the number is not one of the message's: the original
/// would write over whatever lies beside them, and no routine has been shown to do so.
fn store_number(arguments: &mut MessageArguments, index: i16, number: i32, routine: &str) {
    let position = entry_position(index, NUMBER_BYTES);
    assert!(
        position < NUMBER_COUNT * NUMBER_BYTES,
        "{routine} would write number {index} of a message that takes {NUMBER_COUNT}"
    );
    arguments.numbers[position / NUMBER_BYTES] = number;
}

/// The original's `set_name_slot`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot");
}

/// The original's `set_name_slot_1008_cdca`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1008_cdca(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1008_cdca");
}

/// The original's `set_name_slot_1010_e658`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1010_e658(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1010_e658");
}

/// The original's `set_name_slot_1018_b3f6`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1018_b3f6(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1018_b3f6");
}

/// The original's `set_name_slot_1020_a94a`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1020_a94a(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1020_a94a");
}

/// The original's `set_name_slot_1028_e412`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1028_e412(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1028_e412");
}

/// The original's `set_name_slot_1038_8775`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1038_8775(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1038_8775");
}

/// The original's `set_name_slot_1048_de36`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1048_de36(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1048_de36");
}

/// The original's `set_name_slot_1050_8e3a`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1050_8e3a(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1050_8e3a");
}

/// The original's `set_name_slot_1058_c2a5`: sets one of the names for the next message. `name` is the text
/// without its terminator.
pub fn set_name_slot_1058_c2a5(arguments: &mut MessageArguments, slot: i16, name: &[u8]) {
    store_name(arguments, slot, name, "set_name_slot_1058_c2a5");
}

/// The original's `set_text_arg`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(arguments, index, i32::from(number), "set_text_arg");
}

/// The original's `set_text_arg_i_1008_cda6`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg_i_1008_cda6(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_i_1008_cda6",
    );
}

/// The original's `set_text_arg_i_1010_ebb0`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg_i_1010_ebb0(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_i_1010_ebb0",
    );
}

/// The original's `set_text_arg_i_1018_b472`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg_i_1018_b472(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_i_1018_b472",
    );
}

/// The original's `set_text_arg_i_1020_a926`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg_i_1020_a926(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_i_1020_a926",
    );
}

/// The original's `set_text_arg_i_1028_e3ee`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg_i_1028_e3ee(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_i_1028_e3ee",
    );
}

/// The original's `set_text_arg_i_1030_eb46`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg_i_1030_eb46(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_i_1030_eb46",
    );
}

/// The original's `set_text_arg_i_1038_86cc`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg_i_1038_86cc(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_i_1038_86cc",
    );
}

/// The original's `set_text_arg_i_1048_db6a`: sets one of the numbers for the next message from a 16-bit number.
pub fn set_text_arg_i_1048_db6a(arguments: &mut MessageArguments, index: i16, number: i16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_i_1048_db6a",
    );
}

/// The original's `set_text_arg_b_1008_ce52`: sets one of the numbers for the next message from an unsigned byte.
pub fn set_text_arg_b_1008_ce52(arguments: &mut MessageArguments, index: i16, number: u8) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_b_1008_ce52",
    );
}

/// The original's `set_text_arg_b_1030_eb6a`: sets one of the numbers for the next message from an unsigned byte.
pub fn set_text_arg_b_1030_eb6a(arguments: &mut MessageArguments, index: i16, number: u8) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_b_1030_eb6a",
    );
}

/// The original's `set_text_arg_char_1020_a973`: sets one of the numbers for the next message from a signed byte.
pub fn set_text_arg_char_1020_a973(arguments: &mut MessageArguments, index: i16, number: i8) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_char_1020_a973",
    );
}

/// The original's `set_text_arg_char_1048_de8f`: sets one of the numbers for the next message from a signed byte.
pub fn set_text_arg_char_1048_de8f(arguments: &mut MessageArguments, index: i16, number: i8) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_char_1048_de8f",
    );
}

/// The original's `set_text_arg_l_1020_aa27`: sets one of the numbers for the next message from a 32-bit number.
pub fn set_text_arg_l_1020_aa27(arguments: &mut MessageArguments, index: i16, number: i32) {
    store_number(arguments, index, number, "set_text_arg_l_1020_aa27");
}

/// The original's `set_text_arg_l_1030_ec2f`: sets one of the numbers for the next message from a 32-bit number.
pub fn set_text_arg_l_1030_ec2f(arguments: &mut MessageArguments, index: i16, number: i32) {
    store_number(arguments, index, number, "set_text_arg_l_1030_ec2f");
}

/// The original's `set_text_arg_l_1048_db8e`: sets one of the numbers for the next message from a 32-bit number.
pub fn set_text_arg_l_1048_db8e(arguments: &mut MessageArguments, index: i16, number: i32) {
    store_number(arguments, index, number, "set_text_arg_l_1048_db8e");
}

/// The original's `set_text_arg_u_1020_a9de`: sets one of the numbers for the next message from an unsigned 16-bit number.
pub fn set_text_arg_u_1020_a9de(arguments: &mut MessageArguments, index: i16, number: u16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_u_1020_a9de",
    );
}

/// The original's `set_text_arg_u_1028_e3ca`: sets one of the numbers for the next message from an unsigned 16-bit number.
pub fn set_text_arg_u_1028_e3ca(arguments: &mut MessageArguments, index: i16, number: u16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_u_1028_e3ca",
    );
}

/// The original's `set_text_arg_u_1030_eafc`: sets one of the numbers for the next message from an unsigned 16-bit number.
pub fn set_text_arg_u_1030_eafc(arguments: &mut MessageArguments, index: i16, number: u16) {
    store_number(
        arguments,
        index,
        i32::from(number),
        "set_text_arg_u_1030_eafc",
    );
}

/// The original's `popup_say`: puts the stored text with the given number into a name slot.
pub fn popup_say(game: &mut Game, slot: i16, text_number: i16) {
    let text = strings(&game.text_pool, text_number).to_vec();
    set_name_slot_1050_8e3a(&mut game.message_arguments, slot, &text);
}

/// The character that starts a place to fill in a message's text.
const PLACE_MARK: u8 = b'%';
/// The original builds what goes into a place in a buffer of this many bytes.
const PLACE_BUFFER_BYTES: usize = 0x28;
/// A number written in hexadecimal is given leading zeros up to this many digits.
const SHORTEST_HEXADECIMAL: usize = 4;

/// The text in a name slot.
///
/// Panics, naming `routine`, when the slot is not one of the message's: the original
/// would read whatever lies beside the name slots, and no routine has been shown to do so.
fn name_in_slot<'names>(
    arguments: &'names MessageArguments,
    slot: i16,
    routine: &str,
) -> &'names [u8] {
    let start = entry_position(slot, NAME_SLOT_BYTES);
    assert!(
        start < NAME_TABLE_BYTES,
        "{routine} would read name slot {slot} of a message that has {NAME_SLOT_COUNT}"
    );
    terminated_text(&arguments.names, start, routine)
}

/// One of the message's numbers. Panics as [`name_in_slot`] does.
fn number_at(arguments: &MessageArguments, index: i16, routine: &str) -> i32 {
    let position = entry_position(index, NUMBER_BYTES);
    assert!(
        position < NUMBER_COUNT * NUMBER_BYTES,
        "{routine} would read number {index} of a message that takes {NUMBER_COUNT}"
    );
    arguments.numbers[position / NUMBER_BYTES]
}

fn starts_with(text: &[u8], word: &[u8]) -> bool {
    text.len() >= word.len() && &text[..word.len()] == word
}

fn starts_with_in_either_case(text: &[u8], word: &[u8]) -> bool {
    text.len() >= word.len() && text[..word.len()].eq_ignore_ascii_case(word)
}

/// Adds to the message what the place named at the start of `place` stands for, and gives
/// how many characters of the template the place takes up after its mark.
fn fill_place(game: &Game, place: &[u8], message: &mut [u8]) -> usize {
    const ROUTINE: &str = "expand_text_template";
    const NAME_WORD: &[u8] = b"STRING";
    const NUMBER_WORD: &[u8] = b"NUMBER";
    const HEXADECIMAL_WORD: &[u8] = b"HEX";
    const COUNTRY_WORD: &[u8] = b"COUNTRY";
    const YEAR_WORD: &[u8] = b"YEAR";
    const ONE_DIGIT: usize = 1;

    let arguments = &game.message_arguments;
    let named = terminated_text(place, 0, ROUTINE);
    let (addition, length_in_template) = if starts_with_in_either_case(named, NAME_WORD) {
        let slot = atol_1050_8de2(&place[NAME_WORD.len()..]);
        let name = name_in_slot(arguments, slot, ROUTINE).to_vec();
        (name, NAME_WORD.len() + ONE_DIGIT)
    } else if starts_with(named, NUMBER_WORD) {
        let index = atol_1050_8de2(&place[NUMBER_WORD.len()..]);
        let number = number_at(arguments, index, ROUTINE);
        (decimal_of(number), NUMBER_WORD.len() + ONE_DIGIT)
    } else if starts_with(named, HEXADECIMAL_WORD) {
        let index = atol_1050_8de2(&place[HEXADECIMAL_WORD.len()..]);
        let number = number_at(arguments, index, ROUTINE);
        (hexadecimal_of(number), HEXADECIMAL_WORD.len() + ONE_DIGIT)
    } else if starts_with(named, COUNTRY_WORD) {
        (player_country(game), COUNTRY_WORD.len())
    } else if starts_with(named, YEAR_WORD) {
        let year = i32::from(game.header.year());
        (decimal_of(year), YEAR_WORD.len())
    } else if starts_with(named, &[PLACE_MARK]) {
        (vec![PLACE_MARK], 1)
    } else {
        (Vec::new(), 0)
    };
    append_text(message, &addition, ROUTINE);
    assert!(
        length_in_template <= named.len(),
        "{ROUTINE} steps past the end of its template after a place with no digit"
    );
    length_in_template
}

fn decimal_of(number: i32) -> Vec<u8> {
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    write_decimal(number, &mut number_bytes).to_vec()
}

/// The number in small hexadecimal digits, with zeros before it up to four digits.
fn hexadecimal_of(number: i32) -> Vec<u8> {
    let digits = format!("{:x}", number as u32);
    // BUG(1995) B62: the count of zeros to put before the digits is worked out without a
    // sign, so for a number of more than four digits it comes out near 65,536 and the zeros
    // run far past the end of the message.
    assert!(
        digits.len() <= SHORTEST_HEXADECIMAL,
        "expand_text_template would write tens of thousands of zeros before the hexadecimal \
         number {digits}"
    );
    format!("{digits:0>SHORTEST_HEXADECIMAL$}").into_bytes()
}

/// The name of the country the player leads.
///
/// Panics when the player's nation is not one of the four, or the name does not fit the
/// buffer the original builds it in: the original would read or write beside its tables.
fn player_country(game: &Game) -> Vec<u8> {
    const ROUTINE: &str = "expand_text_template";

    let player_nation = game.header.player_nation();
    let name_number = usize::try_from(player_nation)
        .ok()
        .and_then(|nation| game.nation_names.get(nation))
        .unwrap_or_else(|| panic!("{ROUTINE} has no country for player nation {player_nation}"));
    let mut country = [TERMINATOR; PLACE_BUFFER_BYTES];
    say_string(&mut country, &game.text_pool, *name_number);
    terminated_text(&country, 0, ROUTINE).to_vec()
}

/// The original's `expand_text_template`: writes the template to `message` with its places
/// filled in. A place is a `%` and a word: `STRING` and a digit for one of the message's
/// names, in either case of letter; `NUMBER` and a digit for one of its numbers; `HEX`
/// and a digit for a number in hexadecimal; `COUNTRY` for the player's country; `YEAR`
/// for the year; a second `%` for the mark itself. A `%` before anything else is dropped.
///
/// The template is changed: every `%` that starts a place becomes a zero byte.
///
/// Panics where the original would read or write beside what it was given: a place whose
/// digit is missing at the end of the template, a name or number that is not one of the
/// message's, a hexadecimal number of more than four digits (B62), and a message that
/// does not fit its buffer.
pub fn expand_text_template(game: &Game, template: &mut [u8], message: &mut [u8]) {
    const ROUTINE: &str = "expand_text_template";

    message[0] = TERMINATOR;
    let mut start = 0;
    loop {
        let rest = terminated_text(template, start, ROUTINE);
        let mark = rest.iter().position(|character| *character == PLACE_MARK);
        let plain_length = mark.unwrap_or(rest.len());
        append_text(message, &rest[..plain_length], ROUTINE);
        let Some(mark) = mark else {
            break;
        };
        template[start + mark] = TERMINATOR;
        start += mark + 1;
        start += fill_place(game, &template[start..], message);
    }
}

const VERSION: &[u8] = b"3.1415926";
const RELEASE_DATE: &[u8] = b"24-May-95";

/// The original's `say_version`: puts the game's version and the date of its release into
/// the first two name slots.
pub fn say_version(arguments: &mut MessageArguments) {
    set_name_slot_1008_cdca(arguments, 0, VERSION);
    set_name_slot_1008_cdca(arguments, 1, RELEASE_DATE);
}

/// The original's `set_text_word`: puts one of the game's general words into a name slot.
pub fn set_text_word(game: &mut Game, slot: i16, word: i16) {
    let text_number = usize::try_from(word)
        .ok()
        .and_then(|word| game.misc_words.get(word).copied())
        .unwrap_or_else(|| {
            panic!(
                "set_text_word reads word {word} of the {} general words",
                game.misc_words.len()
            )
        });
    popup_say(game, slot, text_number);
}
