//! The names the game suggests for new colonies.

use crate::host::Resources;
use crate::nation::NationTextTable;
use crate::text::{text_close, TERMINATOR};
use crate::text_reader::{
    text_get, text_item_get, text_open, TextReader, READER_BUFFER_BYTES, TEXT_OPENED,
};

const NAME_BEFORE_ANY_IS_READ: &[u8] = b"?";
const END_OF_NAMES: u8 = b'@';
const LONGEST_COLONY_NAME: usize = 23;
/// The texts the names are read from, by the number of the European power.
const NAME_TEXTS: [&[u8]; 4] = [b"ENGLISH", b"FRENCH", b"SPANISH", b"DUTCH"];

fn store_name(name: &mut [u8; READER_BUFFER_BYTES], letters: &[u8]) {
    name[..letters.len()].copy_from_slice(letters);
    name[letters.len()] = TERMINATOR;
}

/// The original's `get_colony_name`: gives the name the game suggests for a European
/// power's next colony, the next unused line of the power's list of names, cut to 23
/// letters, and counts the name as used. Bytes of `name` past the end of what is stored
/// stay as they were.
///
/// Where the list has run out, which a line starting with `@` says, the name is the
/// first of the list, not cut, and nothing is counted. With no line read the name is `?`.
///
/// Panics for a nation that is not one of the four European powers: the original then
/// looks a text up under a name it never set and reads past the table of the powers.
pub fn get_colony_name(
    reader: &mut TextReader,
    resources: &mut impl Resources,
    nation_texts: &mut NationTextTable,
    nation: i16,
    name: &mut [u8; READER_BUFFER_BYTES],
) {
    store_name(name, NAME_BEFORE_ANY_IS_READ);
    let power = usize::try_from(nation)
        .ok()
        .filter(|&power| power < NAME_TEXTS.len())
        .unwrap_or_else(|| {
            panic!("get_colony_name would read the colony names of nation {nation}, which has none")
        });
    if text_open(reader, resources, Some(NAME_TEXTS[power])) != TEXT_OPENED {
        text_close();
        return;
    }
    let names_used = nation_texts[power].colony_names_used();
    let mut line_number: i16 = 0;
    while names_used >= line_number {
        text_get(reader);
        let line = text_item_get(reader).to_vec();
        if line.first() == Some(&END_OF_NAMES) {
            text_close();
            return;
        }
        if line_number == 0 || line_number == names_used {
            store_name(name, &line);
        }
        line_number = line_number.wrapping_add(1);
    }
    name[LONGEST_COLONY_NAME] = TERMINATOR;
    nation_texts[power].set_colony_names_used(names_used.wrapping_add(1));
    text_close();
}
