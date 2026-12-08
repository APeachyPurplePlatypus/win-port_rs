//! Putting the name of one of the game's files together.
//!
//! A name is a text ended by a zero byte, in a buffer the caller owns. The routines that
//! take a name from the caller end by turning the small letters a to z of the whole name
//! into capitals, as the 1995 runtime library's routine for that does; no other character
//! changes. The two that name a saved game write their own letters as they are.

use crate::game::Game;
use crate::text::{append_text, terminated_text, write_decimal, LONGEST_NUMBER_BYTES, TERMINATOR};

const DOT: u8 = b'.';
const BACKSLASH: u8 = b'\\';
/// The original joins a path in a buffer of this many bytes before copying it out.
const JOINING_BUFFER_BYTES: usize = 0x50;

fn capitalise(name: &mut [u8], routine: &str) {
    let length = terminated_text(name, 0, routine).len();
    name[..length].make_ascii_uppercase();
}

fn append_extension(name: &mut [u8], extension: &[u8], routine: &str) {
    append_text(name, &[DOT], routine);
    append_text(name, terminated_text(extension, 0, routine), routine);
}

/// The original's `ensure_extension`: gives a file name the extension when the name has no
/// dot anywhere in it, a dot in a folder's name included.
pub fn ensure_extension(path: &mut [u8], extension: &[u8]) {
    const ROUTINE: &str = "ensure_extension";

    if !terminated_text(path, 0, ROUTINE).contains(&DOT) {
        append_extension(path, extension, ROUTINE);
    }
    capitalise(path, ROUTINE);
}

/// The original's `set_file_extension`: the file name `source` with whatever follows its
/// last dot replaced by the extension, written to `destination`. Without a `source` the
/// name already in `destination` is changed, which is how the original is called with one
/// buffer for both.
pub fn set_file_extension(destination: &mut [u8], source: Option<&[u8]>, extension: &[u8]) {
    const ROUTINE: &str = "set_file_extension";

    if let Some(source) = source {
        destination[0] = TERMINATOR;
        append_text(destination, terminated_text(source, 0, ROUTINE), ROUTINE);
    }
    let name = terminated_text(destination, 0, ROUTINE);
    if let Some(last_dot) = name.iter().rposition(|character| *character == DOT) {
        destination[last_dot] = TERMINATOR;
    }
    append_extension(destination, extension, ROUTINE);
    capitalise(destination, ROUTINE);
}

/// The original's `join_path`: writes a folder and a file name to `destination` as one
/// path, with a backslash between them unless the folder ends in one.
///
/// Panics for an empty folder, where the original looks at the byte before its buffer, and
/// for a folder that does not fit that buffer with its backslash.
pub fn join_path(destination: &mut [u8], folder: &[u8], file_name: &[u8]) {
    const ROUTINE: &str = "join_path";

    let folder = terminated_text(folder, 0, ROUTINE);
    let last_character = *folder
        .last()
        .unwrap_or_else(|| panic!("{ROUTINE} reads the character before an empty folder name"));
    let has_backslash = last_character == BACKSLASH;
    let joined_length = folder.len() + usize::from(!has_backslash);
    assert!(
        joined_length < JOINING_BUFFER_BYTES,
        "{ROUTINE} would write byte {joined_length} of a buffer that holds \
         {JOINING_BUFFER_BYTES}"
    );

    destination[0] = TERMINATOR;
    append_text(destination, folder, ROUTINE);
    if !has_backslash {
        append_text(destination, &[BACKSLASH], ROUTINE);
    }
    append_text(destination, terminated_text(file_name, 0, ROUTINE), ROUTINE);
    capitalise(destination, ROUTINE);
}

pub const DATA_FOLDER_BYTES: usize = 60;

/// The folder the game's data files are in, when they are not where the program runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataFolder {
    pub is_used: bool,
    /// The folder's name, ended by a zero byte.
    pub name: [u8; DATA_FOLDER_BYTES],
}

impl DataFolder {
    pub const UNUSED: DataFolder = DataFolder {
        is_used: false,
        name: [TERMINATOR; DATA_FOLDER_BYTES],
    };
}

/// The original's `make_data_path`: writes to `destination` where a data file is: its
/// name as given, or, when the data folder is used, the folder and the name as one path,
/// which `join_path` makes capitals.
pub fn make_data_path(data_folder: &DataFolder, destination: &mut [u8], file_name: &[u8]) {
    const ROUTINE: &str = "make_data_path";

    if data_folder.is_used {
        join_path(destination, &data_folder.name, file_name);
        return;
    }
    destination[0] = TERMINATOR;
    append_text(destination, terminated_text(file_name, 0, ROUTINE), ROUTINE);
}

const SAVE_SLOT_FILE_NAME: &[u8] = b"COLONY.SAV";

/// The original's `save_slot_file_name`: writes the name the saved games' files share. The
/// original takes a second value and never reads it.
pub fn save_slot_file_name(name: &mut [u8], _unread: i16) {
    name[0] = TERMINATOR;
    append_text(name, SAVE_SLOT_FILE_NAME, "save_slot_file_name");
}

/// What a saved game's name starts with, by the nation the player leads.
const NATION_PREFIXES: [&[u8]; 4] = [b"eng", b"fra", b"spa", b"dut"];
const SAVED_GAME_EXTENSION: &[u8] = b".sav";

/// The original's `BuildSaveGameName`: writes the name of the file for saving this game:
/// the player's nation, the year and the extension.
///
/// Panics when the player's nation is not one of the four: the original would then build
/// the name on whatever its own buffer happened to hold.
pub fn build_save_game_name(game: &Game, name: &mut [u8]) {
    const ROUTINE: &str = "BuildSaveGameName";

    let player_nation = game.header.player_nation();
    let prefix = usize::try_from(player_nation)
        .ok()
        .and_then(|nation| NATION_PREFIXES.get(nation))
        .unwrap_or_else(|| panic!("{ROUTINE} has no name for player nation {player_nation}"));
    let mut year_bytes = [0; LONGEST_NUMBER_BYTES];
    let year = write_decimal(i32::from(game.header.year()), &mut year_bytes);

    name[0] = TERMINATOR;
    append_text(name, prefix, ROUTINE);
    append_text(name, year, ROUTINE);
    append_text(name, SAVED_GAME_EXTENSION, ROUTINE);
}
