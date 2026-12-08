//! The routines that put a file's name together give the same results as the original ones.
//!
//! Every name is every arrangement, up to a stated length, of a small letter, a capital, a
//! digit, a dot and a backslash, in a buffer whose other bytes are not zero, so a write past
//! the new name shows. Every buffer has room for the result; a result that does not fit is
//! refused by the routines these build on, which have their own tests.
//!
//! The original routines call the 1995 runtime library to copy and join texts, to find the
//! last dot and to make a name capitals. The oracle links stand-ins for those, so these
//! comparisons show that the port agrees with the game's routines on top of the stand-ins.
//! The one for capitals changes the letters a to z and nothing else, which is what the
//! library's documentation says of its own.

use colonization_rules::file_names::{
    build_save_game_name, ensure_extension, join_path, make_data_path, save_slot_file_name,
    set_file_extension, DataFolder, DATA_FOLDER_BYTES,
};
use colonization_rules::game::Game;
use original_check::{assert_matches_original, pattern_byte};

const NAME_BYTES: usize = 24;
const PART_BYTES: usize = 8;
const NAME_CHARACTERS: &[u8] = b"aB1.\\";
const EXTENSIONS: [&[u8]; 4] = [b"", b"sav", b"X", b"a.b"];

fn buffer_holding<const BYTE_COUNT: usize>(text: &[u8]) -> [u8; BYTE_COUNT] {
    let mut buffer: [u8; BYTE_COUNT] =
        std::array::from_fn(|position| pattern_byte(position, text.len()) | 0x80);
    buffer[..text.len()].copy_from_slice(text);
    buffer[text.len()] = 0;
    buffer
}

/// Every text of up to `longest` characters taken from `alphabet`, shortest first.
fn every_text_of(alphabet: &[u8], longest: usize) -> Vec<Vec<u8>> {
    let mut texts = vec![Vec::new()];
    let mut first_of_previous_length = 0;
    for _ in 0..longest {
        let first_of_this_length = texts.len();
        for shorter in first_of_previous_length..first_of_this_length {
            for character in alphabet {
                let mut text = texts[shorter].clone();
                text.push(*character);
                texts.push(text);
            }
        }
        first_of_previous_length = first_of_this_length;
    }
    texts
}

/// Every name of up to four characters with each extension.
#[test]
fn ensure_extension_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for name in every_text_of(NAME_CHARACTERS, 4) {
        for extension in EXTENSIONS {
            let mut path: [u8; NAME_BYTES] = buffer_holding(&name);
            let extension: [u8; PART_BYTES] = buffer_holding(extension);
            oracle_input.extend(path);
            oracle_input.extend(extension);
            ensure_extension(&mut path, &extension);
            ported_results.extend(path);
        }
    }
    assert_matches_original("ensure_extension", &oracle_input, &ported_results);
}

/// Every name of up to four characters with each extension, once copied from a source over
/// a destination that holds another text, and once changed where it stands.
#[test]
fn set_file_extension_matches_the_original() {
    const TEXT_ALREADY_THERE: &[u8] = b"old.name.here";

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for name in every_text_of(NAME_CHARACTERS, 4) {
        for extension in EXTENSIONS {
            let extension: [u8; PART_BYTES] = buffer_holding(extension);
            let source: [u8; NAME_BYTES] = buffer_holding(&name);
            for is_own_source in [false, true] {
                let mut destination: [u8; NAME_BYTES] = if is_own_source {
                    source
                } else {
                    buffer_holding(TEXT_ALREADY_THERE)
                };
                oracle_input.extend(destination);
                oracle_input.extend(source);
                oracle_input.extend(extension);
                oracle_input.push(u8::from(is_own_source));
                let given_source = (!is_own_source).then_some(&source[..]);
                set_file_extension(&mut destination, given_source, &extension);
                ported_results.extend(destination);
            }
        }
    }
    assert_matches_original("set_file_extension", &oracle_input, &ported_results);
}

/// Every folder of one to three characters with a few file names, over a destination that
/// holds another text.
///
/// Left out: an empty folder, where the original looks at the byte before its own buffer,
/// and a folder too long for that buffer; the port refuses both, which the tests at the end
/// show.
#[test]
fn join_path_matches_the_original() {
    const FILE_NAMES: [&[u8]; 4] = [b"", b"f.x", b"Ab", b"\\q"];
    const RETURNED_DESTINATION: u8 = 1;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for folder in every_text_of(NAME_CHARACTERS, 3).into_iter().skip(1) {
        for file_name in FILE_NAMES {
            let mut destination: [u8; NAME_BYTES] = buffer_holding(b"old text");
            let folder: [u8; PART_BYTES] = buffer_holding(&folder);
            let file_name: [u8; PART_BYTES] = buffer_holding(file_name);
            oracle_input.extend(destination);
            oracle_input.extend(folder);
            oracle_input.extend(file_name);
            join_path(&mut destination, &folder, &file_name);
            ported_results.extend(destination);
            ported_results.push(RETURNED_DESTINATION);
        }
    }
    assert_matches_original("join_path", &oracle_input, &ported_results);
}

/// Every file name of up to three characters, with the data folder unused and with
/// folders that end in a backslash and that do not, over a destination that holds another
/// text. An unused folder still has a name, which must not be read.
///
/// Left out: an empty folder that is used, which `join_path` refuses.
#[test]
fn make_data_path_matches_the_original() {
    const FOLDERS: [&[u8]; 3] = [b"d", b"Dat\\", b"a.b"];
    const RETURNED_DESTINATION: u8 = 1;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for file_name in every_text_of(NAME_CHARACTERS, 3) {
        for folder in FOLDERS {
            for is_used in [false, true] {
                let mut destination: [u8; NAME_BYTES] = buffer_holding(b"old text");
                let folder: [u8; PART_BYTES] = buffer_holding(folder);
                let file_name: [u8; PART_BYTES] = buffer_holding(&file_name);
                oracle_input.extend(destination);
                oracle_input.push(u8::from(is_used));
                oracle_input.extend(folder);
                oracle_input.extend(file_name);
                let mut name = [0; DATA_FOLDER_BYTES];
                name[..PART_BYTES].copy_from_slice(&folder);
                let data_folder = DataFolder { is_used, name };
                make_data_path(&data_folder, &mut destination, &file_name);
                ported_results.extend(destination);
                ported_results.push(RETURNED_DESTINATION);
            }
        }
    }
    assert_matches_original("make_data_path", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "join_path reads the character before an empty folder name")]
fn join_path_refuses_an_empty_folder() {
    join_path(&mut [0; NAME_BYTES], b"\0", b"f\0");
}

#[test]
#[should_panic(expected = "join_path would write byte 80 of a buffer that holds 80")]
fn join_path_refuses_a_folder_too_long_for_the_original_buffer() {
    let mut folder = [b'a'; 80];
    folder[79] = 0;
    join_path(&mut [0; 128], &folder, b"f\0");
}

/// A buffer that holds a name already and one that holds none, with each of several values
/// the routine never reads.
#[test]
fn save_slot_file_name_matches_the_original() {
    const NAMES_BEFORE: [&[u8]; 3] = [b"", b"old.dat", b"a_name_longer_than_new"];
    const UNREAD_VALUES: [i16; 4] = [0, 1, -1, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for name_before in NAMES_BEFORE {
        for unread in UNREAD_VALUES {
            let mut name: [u8; NAME_BYTES] = buffer_holding(name_before);
            oracle_input.extend(name);
            oracle_input.extend(unread.to_le_bytes());
            save_slot_file_name(&mut name, unread);
            ported_results.extend(name);
        }
    }
    assert_matches_original("save_slot_file_name", &oracle_input, &ported_results);
}

const HEADER_YEAR_OFFSET: usize = 10;
const HEADER_PLAYER_NATION_OFFSET: usize = 24;

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

/// Each of the four nations with years of every count of digits, the game's first and
/// last, the 16-bit limits and a negative one.
///
/// Left out: a player's nation that is not one of the four, where the original builds the
/// name on whatever its buffer held. The port refuses it.
#[test]
fn build_save_game_name_matches_the_original() {
    const YEARS: [i16; 12] = [
        0,
        1,
        9,
        10,
        999,
        1492,
        1850,
        9999,
        10000,
        i16::MAX,
        -1,
        i16::MIN,
    ];

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for player_nation in 0..4 {
        for year in YEARS {
            set_header_i16(&mut game, HEADER_PLAYER_NATION_OFFSET, player_nation);
            set_header_i16(&mut game, HEADER_YEAR_OFFSET, year);
            let mut name: [u8; NAME_BYTES] = buffer_holding(b"old.dat");
            oracle_input.extend(name);
            oracle_input.extend(player_nation.to_le_bytes());
            oracle_input.extend(year.to_le_bytes());
            build_save_game_name(&game, &mut name);
            ported_results.extend(name);
        }
    }
    assert_matches_original("BuildSaveGameName", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "BuildSaveGameName has no name for player nation 4")]
fn build_save_game_name_refuses_a_nation_that_is_not_one_of_the_four() {
    let mut game = Game::blank();
    set_header_i16(&mut game, HEADER_PLAYER_NATION_OFFSET, 4);
    build_save_game_name(&game, &mut [0; NAME_BYTES]);
}
