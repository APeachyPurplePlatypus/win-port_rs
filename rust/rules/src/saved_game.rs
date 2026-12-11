//! Writing the game to a saved-game file.
//!
//! The file is the game's tables and counts one after another, each as the bytes the game
//! keeps it in. Around each block the game passes its numbers through the byte-order pass,
//! which changes nothing in this program (see `byte_order`).

use crate::arithmetic::swap_word_identity;
use crate::byte_order::{
    colonies_swap_words, globals_swap_words, identity_ptr_1008_d74e, nation52_swap_word_at_32,
    nations_swap_words, rec6_swap_words, records18_swap_words, records_swap_words,
    units_swap_words,
};
use crate::colony::COLONY_RECORD_BYTES;
use crate::file_names::build_save_game_name;
use crate::files::{
    disk_file_dtor, file_mscreate_file_1008_d89e, msclose_file_1008_d85e, save_write_field,
    DiskFile,
};
use crate::game::Game;
use crate::host::{FileSystem, TickClock};
use crate::random::random_activate;
use crate::record::Record;
use crate::settlement::SETTLEMENT_RECORD_BYTES;
use crate::text::terminated_text;
use crate::unit::UNIT_RECORD_BYTES;

/// What a saved-game file starts with: the game's name and a zero byte.
pub const SAVE_MAGIC: [u8; 9] = *b"COLONIZE\0";
/// The byte after the name, which ends a file for the system the game was first written
/// for, so that a saved game listed as text shows only its first line.
pub const SAVE_MAGIC_END: u8 = 0x1a;
/// The version of the saved-game layout.
pub const SAVE_VERSION: i16 = 0x49;
/// What [`save_game`] returns: it always reports success.
pub const GAME_SAVED: i16 = 0;
/// How many bytes of the leaders' traits are saved.
pub const SAVED_LEADER_TRAIT_BYTES: usize = 12;

/// The slot saved to when the game is won.
pub const WINNING_SLOT: i16 = 10;
/// The slot saved to at the end of most turns.
pub const TURN_AUTOSAVE_SLOT: i16 = 9;
/// The slot saved to at the start of each decade.
pub const DECADE_AUTOSAVE_SLOT: i16 = 8;

/// The slots with names of their own, and those names.
const NAMED_SLOTS: [(i16, &[u8]); 3] = [
    (WINNING_SLOT, b"youwin.sav"),
    (TURN_AUTOSAVE_SLOT, b"auto01.sav"),
    (DECADE_AUTOSAVE_SLOT, b"auto02.sav"),
];
/// How many bytes the original keeps for the name of a slot's file.
const SLOT_FILE_NAME_BYTES: usize = 0x50;

const ROUTINE: &str = "save_game";

/// The original's `save_game`: writes the whole game to a new file of the given name,
/// block by block, and restarts the random numbers from the time partway through. Nothing
/// that the file system answers is looked at, and success is always reported. The file is
/// closed twice: once by the routine, and again as the file ceases to be.
pub fn save_game(game: &mut Game, host: &mut (impl FileSystem + TickClock), name: &[u8]) -> i16 {
    let mut file = DiskFile::default();
    file_mscreate_file_1008_d89e(host, &mut file, name);
    write_file_heading(host, &file);
    write_word_pair(host, &file, game.map_size.width, game.map_size.height);
    write_records_and_counts(game, host, &file);
    write_standings(game, host, &file);
    write_map_window(game, host, &file);
    write_map(game, host, &file);
    write_regions(game, host, &file);
    random_activate(&mut game.random, host);
    write_seeds(game, host, &file);
    let routes: Vec<u8> = game
        .routes
        .iter()
        .flat_map(|route| route.bytes().to_vec())
        .collect();
    save_write_field(host, &file, &routes);
    msclose_file_1008_d85e(host, &mut file);
    disk_file_dtor(host, &mut file);
    GAME_SAVED
}

/// The original's `perform_save`: saves the game to the file of the given slot. The
/// winning and autosave slots have names of their own; any other slot is named for the
/// player's nation and the year (see [`build_save_game_name`]).
pub fn perform_save(game: &mut Game, host: &mut (impl FileSystem + TickClock), slot: i16) {
    let mut built_name = [0; SLOT_FILE_NAME_BYTES];
    let name = match NAMED_SLOTS
        .iter()
        .find(|(named_slot, _)| *named_slot == slot)
    {
        Some((_, name)) => name,
        None => {
            build_save_game_name(game, &mut built_name);
            terminated_text(&built_name, 0, "perform_save")
        }
    };
    save_game(game, host, name);
}

/// The original's `autosave`: saves the game to the decade's autosave slot in the spring of
/// a year that ends in nought, once more than two turns have been played, and to the
/// turn's autosave slot otherwise.
pub fn autosave(game: &mut Game, host: &mut (impl FileSystem + TickClock)) {
    const YEARS_IN_A_DECADE: i16 = 10;
    const SPRING: i16 = 0;
    const TURNS_BEFORE_DECADE_SAVES: i16 = 2;

    let header = &game.header;
    let is_decade_spring = header.year() % YEARS_IN_A_DECADE == 0
        && header.season() == SPRING
        && header.turn_counter() > TURNS_BEFORE_DECADE_SAVES;
    let slot = if is_decade_spring {
        DECADE_AUTOSAVE_SLOT
    } else {
        TURN_AUTOSAVE_SLOT
    };
    perform_save(game, host, slot);
}

fn write_file_heading(host: &mut impl FileSystem, file: &DiskFile) {
    let version = swap_word_identity(SAVE_VERSION);
    save_write_field(host, file, &SAVE_MAGIC);
    save_write_field(host, file, &[SAVE_MAGIC_END]);
    save_write_field(host, file, &version.to_le_bytes());
}

fn write_word(host: &mut impl FileSystem, file: &DiskFile, word: i16) {
    save_write_field(host, file, &swap_word_identity(word).to_le_bytes());
}

fn write_word_pair(host: &mut impl FileSystem, file: &DiskFile, first: i16, second: i16) {
    let pair = [swap_word_identity(first), swap_word_identity(second)];
    save_write_field(host, file, &words_as_bytes(&pair));
}

fn write_words(host: &mut impl FileSystem, file: &DiskFile, words: &[i16]) {
    let swapped: Vec<i16> = words.iter().map(|word| swap_word_identity(*word)).collect();
    save_write_field(host, file, &words_as_bytes(&swapped));
}

fn words_as_bytes(words: &[i16]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

fn write_records_and_counts(game: &mut Game, host: &mut impl FileSystem, file: &DiskFile) {
    globals_swap_words(&mut game.header);
    save_write_field(host, file, &game.header.0);
    globals_swap_words(&mut game.header);

    nation52_swap_word_at_32(&mut game.nation_texts);
    let nation_texts: Vec<u8> = game.nation_texts.iter().flat_map(|text| text.0).collect();
    save_write_field(host, file, &nation_texts);
    nation52_swap_word_at_32(&mut game.nation_texts);

    rec6_swap_words(&mut game.nation_triples);
    save_write_field(host, file, game.nation_triples.as_flattened());
    rec6_swap_words(&mut game.nation_triples);

    let colony_count = game.header.colony_count();
    if colony_count != 0 {
        colonies_swap_words(&mut game.colonies, colony_count);
        let byte_count = counted_byte_count(colony_count, COLONY_RECORD_BYTES);
        save_write_field(host, file, &leading_bytes(&game.colonies, byte_count));
        colonies_swap_words(&mut game.colonies, colony_count);
    }
    let unit_count = game.header.unit_count();
    if unit_count != 0 {
        units_swap_words(&mut game.units, unit_count);
        let byte_count = counted_byte_count(unit_count, UNIT_RECORD_BYTES);
        save_write_field(host, file, &leading_bytes(&game.units.records, byte_count));
        units_swap_words(&mut game.units, unit_count);
    }

    nations_swap_words(&mut game.nations);
    save_write_field(host, file, &all_bytes(&game.nations));
    nations_swap_words(&mut game.nations);

    let settlement_count = game.header.settlement_count();
    if settlement_count != 0 {
        records18_swap_words(&mut game.settlements, settlement_count);
        let byte_count = counted_byte_count(settlement_count, SETTLEMENT_RECORD_BYTES);
        save_write_field(host, file, &leading_bytes(&game.settlements, byte_count));
        records18_swap_words(&mut game.settlements, settlement_count);
    }

    records_swap_words(&mut game.tribes);
    save_write_field(host, file, &all_bytes(&game.tribes));
    records_swap_words(&mut game.tribes);

    let leader_traits: Vec<u8> = game
        .leader_traits
        .iter()
        .flat_map(|traits| traits.0)
        .collect();
    // BUG(1995) B69: only the first three powers' traits are saved.
    save_write_field(host, file, &leader_traits[..SAVED_LEADER_TRAIT_BYTES]);
}

/// How many bytes `count` records take, worked out in sixteen bits as the original does.
pub(crate) fn counted_byte_count(count: i16, record_bytes: usize) -> usize {
    usize::from(count.wrapping_mul(record_bytes as i16) as u16)
}

fn all_bytes<R: Record>(records: &[R]) -> Vec<u8> {
    records
        .iter()
        .flat_map(|record| record.bytes().to_vec())
        .collect()
}

fn leading_bytes<R: Record>(records: &[R], byte_count: usize) -> Vec<u8> {
    let table = all_bytes(records);
    assert!(
        byte_count <= table.len(),
        "{ROUTINE} writes {byte_count} bytes of a table that holds {}",
        table.len()
    );
    table[..byte_count].to_vec()
}

fn write_standings(game: &Game, host: &mut impl FileSystem, file: &DiskFile) {
    let standings = &game.standings;
    for counts in [
        standings.unit_counts,
        standings.colony_counts,
        standings.free_colonists,
        standings.colony_populations,
        standings.populations,
        standings.defence_strengths,
        standings.cargo_capacities,
        standings.ship_counts,
    ] {
        save_write_field(host, file, &counts);
    }
    write_words(
        host,
        file,
        &standings.military_powers.map(|power| power as i16),
    );
    save_write_field(host, file, &standings.armed_ship_counts);
    save_write_field(host, file, &standings.military_targets);
    save_write_field(host, file, &standings.field_attack_strengths);
    save_write_field(host, file, standings.unit_tallies.as_flattened());

    let regions = &game.regions;
    save_write_field(host, file, &regions.settlement_counts);
    save_write_field(host, file, &regions.flags);
    for table in [
        regions.unit_counts,
        regions.colony_counts,
        regions.field_attacks,
        regions.populations,
        regions.defences,
        regions.attacks,
    ] {
        save_write_field(host, file, table.as_flattened());
    }
    write_words(host, file, &standings.average_colony_sizes);
    save_write_field(host, file, &[game.show_icon_counts]);
    save_write_field(host, file, &game.tribe_strengths);
    save_write_field(host, file, &game.tribe_populations);
    save_write_field(host, file, &game.tribe_settlement_counts);
    save_write_field(host, file, game.tribe_region_strengths.as_flattened());
}

fn write_map_window(game: &Game, host: &mut impl FileSystem, file: &DiskFile) {
    write_word(host, file, game.cursor.column);
    write_word(host, file, game.cursor.row);
    write_word(host, file, game.map_zoom);
    write_word(host, file, game.view.center_column);
    write_word(host, file, game.view.center_row);
}

fn write_map(game: &Game, host: &mut impl FileSystem, file: &DiskFile) {
    let byte_count = game.map_bytes as usize;
    for plane in [
        &game.map.terrain,
        &game.map.features,
        &game.map.continents,
        &game.map.sites,
    ] {
        assert!(
            byte_count <= plane.len(),
            "{ROUTINE} writes {byte_count} bytes of a map plane that holds {}",
            plane.len()
        );
        save_write_field(host, file, &plane[..byte_count]);
    }
    save_write_field(host, file, game.coarse_sea.as_flattened());
    save_write_field(host, file, game.coarse_land.as_flattened());
}

fn write_regions(game: &Game, host: &mut impl FileSystem, file: &DiskFile) {
    let regions = &game.regions;
    let mut farmland_and_beyond = regions.farmland.to_vec();
    // BUG(1995) B70: the farmland is saved as 32 bytes, running on into the settlement counts.
    farmland_and_beyond.extend(regions.settlement_counts);
    save_write_field(host, file, &farmland_and_beyond);
    write_words(host, file, &regions.sizes);
}

/// What the port writes for the four bytes the original takes from a value it never set.
const UNSET_LONG: i32 = 0;

fn write_seeds(game: &Game, host: &mut impl FileSystem, file: &DiskFile) {
    // BUG(1995) B26: the original writes four bytes it never set here.
    save_write_field(
        host,
        file,
        &identity_ptr_1008_d74e(UNSET_LONG).to_le_bytes(),
    );
    save_write_field(
        host,
        file,
        &identity_ptr_1008_d74e(game.seed_base).to_le_bytes(),
    );
    write_word(host, file, game.scenery_seed);
}
