//! Filling the game's tables from the lines of its loaded text file.

use crate::game::Game;
use crate::record::{field_position, table_byte_mut, write_table_i16};
use crate::terrain::{self, TerrainFacts};
use crate::text_reader::{text_get, text_item_number, text_item_string};

/// The fields of a terrain's line that follow its name, a byte each, in the order the
/// line has them.
const TERRAIN_BYTE_FIELD_OFFSETS: [usize; 4] = [
    terrain::MOVEMENT_OFFSET,
    terrain::DEFENCE_OFFSET,
    terrain::WORK_TURNS_OFFSET,
    terrain::VALUE_OFFSET,
];
/// A terrain's line ends with this many yields. The record names five and the lumber after
/// them; the last three fill the bytes that end the record.
const TERRAIN_YIELD_FIELD_COUNT: usize = 9;

/// The original's `load_terrain`: reads the next line of the loaded text into the facts
/// of one kind of terrain: its name, which goes to the text pool, then thirteen numbers,
/// of each of which the low eight bits are kept.
///
/// Panics when `row` is no kind of terrain: the original would write beside the table.
pub fn load_terrain(game: &mut Game, row: i16) {
    const ROUTINE: &str = "load_terrain";

    text_get(&mut game.text_reader);
    let name = text_item_string(&mut game.text_reader, &mut game.text_pool);
    let name_position = field_position::<TerrainFacts>(row, terrain::NAME_OFFSET);
    write_table_i16(&mut game.terrain_facts, name_position, name, ROUTINE);

    let yield_offsets =
        (0..TERRAIN_YIELD_FIELD_COUNT).map(|yield_index| terrain::YIELDS_OFFSET + yield_index);
    for offset in TERRAIN_BYTE_FIELD_OFFSETS.into_iter().chain(yield_offsets) {
        let number = text_item_number(&mut game.text_reader);
        let position = field_position::<TerrainFacts>(row, offset);
        *table_byte_mut(&mut game.terrain_facts, position, ROUTINE) = number as u8;
    }
}
