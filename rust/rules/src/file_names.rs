//! Putting the name of one of the game's files together.
//!
//! A name is a text ended by a zero byte, in a buffer the caller owns. Every routine here
//! ends by turning the small letters a to z of the whole name into capitals, as the 1995
//! runtime library's routine for that does; no other character changes.

use crate::text::{append_text, terminated_text, TERMINATOR};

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
