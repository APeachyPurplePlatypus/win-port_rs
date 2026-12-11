//! Reading the game from a saved-game file.
//!
//! The file holds the game's tables and counts in the order `save_game` writes them. After
//! each block the game passes its numbers through the byte-order pass, which changes nothing
//! in this program (see `byte_order`).

use crate::arithmetic::swap_word_identity;
use crate::byte_order::{
    colonies_swap_words, globals_swap_words, identity_ptr_1008_d74e, nation52_swap_word_at_32,
    nations_swap_words, rec6_swap_words, records18_swap_words, records_swap_words,
    units_swap_words,
};
use crate::colony::COLONY_RECORD_BYTES;
use crate::files::{
    disk_file_dtor, file_msopen_file_1008_d7e3, msclose_file_1008_d85e, save_read_field, DiskFile,
};
use crate::game::Game;
use crate::host::{CdPlayer, FileSystem, SoundPlayer, TickClock, WindowSystem};
use crate::independence::{anti_revolution, revolution_setup};
use crate::map::MapSize;
use crate::map_memory::{allocate_map_memory, continent_free, feature_free, map_free};
use crate::menu_items::{CHEAT_MENU_POSITION, WHOLE_MENU};
use crate::music::load_tray;
use crate::random::random_activate;
use crate::regions::REGION_COUNT;
use crate::saved_game::{counted_byte_count, SAVED_LEADER_TRAIT_BYTES, SAVE_MAGIC, SAVE_VERSION};
use crate::seam_block::setup_dither_map;
use crate::settlement::SETTLEMENT_RECORD_BYTES;
use crate::sound::{sound_play, STOP_MUSIC};
use crate::unit::UNIT_RECORD_BYTES;
use crate::window_object::{win_redraw_menu_bar_1008_d7b3, Menu};
use crate::window_ref::EventWindow;
use crate::window_system::{
    msdelete_menu_item_1008_d791, win_disable_1008_d766, win_enable_1008_d809,
};

/// What `load_game_file` answers for a game loaded, and for a file it could not open.
pub const GAME_LOADED: i16 = 0;
/// What it answers where a read failed or the map's planes could not be made.
pub const LOAD_FAILED: i16 = 1;
/// What it answers for a file that is not a saved game, or one from a later version.
pub const NOT_A_SAVED_GAME: i16 = 2;
/// What it answers for a saved game from an earlier version.
pub const SAVED_BY_AN_EARLIER_VERSION: i16 = 3;
/// What it answers where the saved map has a different number of squares from the map
/// whose planes are already made.
pub const MAP_SIZE_DIFFERS: i16 = 4;

const SAVE_HEADING_BYTES: usize = 10;
const PLANES_GIVEN: i16 = 0;
const SMALL_MAP: i16 = 0;
const MUSIC_HINT: i16 = 2;
const EVENT_MUSIC_HINT: i16 = 4;
const SOUND_EFFECTS_HINT: i16 = 8;
const ROUTINE: &str = "load_game_file";

/// A failed load, carrying what `load_game_file` answers for it.
type Loading = Result<(), i16>;

/// The original's `load_game_file`: reads the whole game from the file of the given name,
/// with the main window shut to input and the cheat menu taken away meanwhile. Where the
/// map has no planes yet they are made for the saved map's size, and given up again if the
/// load then fails. The file is closed by the routine, and again as it ceases to be.
/// Answers [`GAME_LOADED`] or what went wrong.
pub fn load_game_file(
    game: &mut Game,
    host: &mut (impl FileSystem + WindowSystem + CdPlayer + SoundPlayer + TickClock),
    menu_owner: &Menu,
    main_event_window: &EventWindow,
    name: &[u8],
) -> i16 {
    win_disable_1008_d766(host, &mut game.main_window);
    if game.header.is_cheat_menu_shown() {
        msdelete_menu_item_1008_d791(host, menu_owner, CHEAT_MENU_POSITION, WHOLE_MENU);
        win_redraw_menu_bar_1008_d7b3(host, &game.main_window, main_event_window);
    }
    let mut file = DiskFile::default();
    if file_msopen_file_1008_d7e3(host, &mut file, name) == 0 {
        win_enable_1008_d809(host, &mut game.main_window);
        disk_file_dtor(host, &mut file);
        // BUG(1995) B84: a file that cannot be opened is answered as a game loaded.
        return GAME_LOADED;
    }
    let mut has_made_the_map = false;
    let outcome = read_saved_game(game, host, &file, &mut has_made_the_map);
    msclose_file_1008_d85e(host, &mut file);
    win_enable_1008_d809(host, &mut game.main_window);
    if outcome.is_err() && has_made_the_map {
        give_up_the_map(game);
    }
    disk_file_dtor(host, &mut file);
    match outcome {
        Ok(()) => GAME_LOADED,
        Err(failure) => failure,
    }
}

fn give_up_the_map(game: &mut Game) {
    map_free();
    feature_free();
    continent_free();
    game.map_bytes = 0;
}

fn read_saved_game(
    game: &mut Game,
    host: &mut (impl FileSystem + WindowSystem + CdPlayer + SoundPlayer + TickClock),
    file: &DiskFile,
    has_made_the_map: &mut bool,
) -> Loading {
    check_file_heading(host, file)?;
    read_map_size(game, host, file, has_made_the_map)?;
    read_records_and_counts(game, host, file)?;
    read_standings(game, host, file)?;
    read_map_window(game, host, file)?;
    read_map(game, host, file)?;
    read_regions(game, host, file)?;
    read_seeds(game, host, file)?;
    read_table_start(host, file, &mut game.routes, None)?;
    take_up_the_sound_choices(game, host);
    random_activate(&mut game.random, host);
    if game.header.is_independence_declared() {
        revolution_setup(game);
    } else {
        anti_revolution(game);
    }
    win_enable_1008_d809(host, &mut game.main_window);
    setup_dither_map(game);
    Ok(())
}

/// Fills a buffer from the file, failing the load where the read fails.
fn read(host: &mut impl FileSystem, file: &DiskFile, buffer: &mut [u8]) -> Loading {
    if save_read_field(host, file, buffer) == 0 {
        return Err(LOAD_FAILED);
    }
    Ok(())
}

fn read_words<const COUNT: usize>(
    host: &mut impl FileSystem,
    file: &DiskFile,
) -> Result<[i16; COUNT], i16> {
    let mut bytes = vec![0; COUNT * 2];
    read(host, file, &mut bytes)?;
    Ok(std::array::from_fn(|place| {
        let word = i16::from_le_bytes([bytes[place * 2], bytes[place * 2 + 1]]);
        swap_word_identity(word)
    }))
}

fn read_word(host: &mut impl FileSystem, file: &DiskFile) -> Result<i16, i16> {
    let [word] = read_words::<1>(host, file)?;
    Ok(word)
}

fn read_long(host: &mut impl FileSystem, file: &DiskFile) -> Result<i32, i16> {
    let mut bytes = [0; 4];
    read(host, file, &mut bytes)?;
    Ok(identity_ptr_1008_d74e(i32::from_le_bytes(bytes)))
}

/// The heading is compared up to the zero byte that ends the game's own, and the version
/// as a signed number.
fn check_file_heading(host: &mut impl FileSystem, file: &DiskFile) -> Loading {
    let mut heading = [0; SAVE_HEADING_BYTES];
    read(host, file, &mut heading)?;
    if heading[..SAVE_MAGIC.len()] != SAVE_MAGIC {
        return Err(NOT_A_SAVED_GAME);
    }
    let version = read_word(host, file)?;
    if version > SAVE_VERSION {
        return Err(NOT_A_SAVED_GAME);
    }
    if version < SAVE_VERSION {
        return Err(SAVED_BY_AN_EARLIER_VERSION);
    }
    Ok(())
}

/// Where the map has planes already, the saved map must have as many squares as they have
/// bytes; where it has none, they are made for the saved map's size.
fn read_map_size(
    game: &mut Game,
    host: &mut impl FileSystem,
    file: &DiskFile,
    has_made_the_map: &mut bool,
) -> Loading {
    let [width, height] = read_words::<2>(host, file)?;
    let saved_size = MapSize { width, height };
    let square_count = i32::from(width) * i32::from(height);
    if game.map_bytes != 0 {
        if game.map_bytes != square_count as u32 {
            return Err(MAP_SIZE_DIFFERS);
        }
    } else {
        game.map_size = saved_size;
        if allocate_map_memory(game, SMALL_MAP) != PLANES_GIVEN {
            return Err(LOAD_FAILED);
        }
        *has_made_the_map = true;
    }
    game.map_size = saved_size;
    Ok(())
}

/// Fills the first bytes of a table of records from the file: as many as `byte_count`
/// says, or the whole table.
fn read_table_start<R: AsMut<[u8]>>(
    host: &mut impl FileSystem,
    file: &DiskFile,
    records: &mut [R],
    byte_count: Option<usize>,
) -> Loading {
    let table_bytes: usize = records.iter_mut().map(|record| record.as_mut().len()).sum();
    let byte_count = byte_count.unwrap_or(table_bytes);
    assert!(
        byte_count <= table_bytes,
        "{ROUTINE} reads {byte_count} bytes into a table that holds {table_bytes}"
    );
    let mut bytes = vec![0; byte_count];
    read(host, file, &mut bytes)?;
    let mut unread = bytes.as_slice();
    for record in records.iter_mut() {
        let record_bytes = record.as_mut();
        let taken = record_bytes.len().min(unread.len());
        record_bytes[..taken].copy_from_slice(&unread[..taken]);
        unread = &unread[taken..];
    }
    Ok(())
}

/// Fills the start of a table of as many records as `count` says, where there are any.
fn read_counted_records<R: AsMut<[u8]>>(
    host: &mut impl FileSystem,
    file: &DiskFile,
    records: &mut [R],
    count: i16,
    record_bytes: usize,
) -> Loading {
    if count == 0 {
        return Ok(());
    }
    let byte_count = counted_byte_count(count, record_bytes);
    read_table_start(host, file, records, Some(byte_count))
}

fn read_records_and_counts(
    game: &mut Game,
    host: &mut impl FileSystem,
    file: &DiskFile,
) -> Loading {
    read(host, file, &mut game.header.0)?;
    globals_swap_words(&mut game.header);

    read_table_start(host, file, &mut game.nation_texts, None)?;
    nation52_swap_word_at_32(&mut game.nation_texts);

    read(host, file, game.nation_triples.as_flattened_mut())?;
    rec6_swap_words(&mut game.nation_triples);

    let colony_count = game.header.colony_count();
    read_counted_records(
        host,
        file,
        &mut game.colonies,
        colony_count,
        COLONY_RECORD_BYTES,
    )?;
    colonies_swap_words(&mut game.colonies, colony_count);

    let unit_count = game.header.unit_count();
    read_counted_records(
        host,
        file,
        &mut game.units.records,
        unit_count,
        UNIT_RECORD_BYTES,
    )?;
    units_swap_words(&mut game.units, unit_count);

    read_table_start(host, file, &mut game.nations, None)?;
    nations_swap_words(&mut game.nations);

    let settlement_count = game.header.settlement_count();
    read_counted_records(
        host,
        file,
        &mut game.settlements,
        settlement_count,
        SETTLEMENT_RECORD_BYTES,
    )?;
    records18_swap_words(&mut game.settlements, settlement_count);

    read_table_start(host, file, &mut game.tribes, None)?;
    records_swap_words(&mut game.tribes);

    // BUG(1995) B69: only the first three powers' traits are loaded.
    read_table_start(
        host,
        file,
        &mut game.leader_traits,
        Some(SAVED_LEADER_TRAIT_BYTES),
    )
}

fn read_standings(game: &mut Game, host: &mut impl FileSystem, file: &DiskFile) -> Loading {
    let standings = &mut game.standings;
    for counts in [
        &mut standings.unit_counts,
        &mut standings.colony_counts,
        &mut standings.free_colonists,
        &mut standings.colony_populations,
        &mut standings.populations,
        &mut standings.defence_strengths,
        &mut standings.cargo_capacities,
        &mut standings.ship_counts,
    ] {
        read(host, file, counts)?;
    }
    standings.military_powers = read_words(host, file)?.map(|power| power as u16);
    read(host, file, &mut standings.armed_ship_counts)?;
    read(host, file, &mut standings.military_targets)?;
    read(host, file, &mut standings.field_attack_strengths)?;
    read(host, file, standings.unit_tallies.as_flattened_mut())?;

    let regions = &mut game.regions;
    read(host, file, &mut regions.settlement_counts)?;
    read(host, file, &mut regions.flags)?;
    for table in [
        &mut regions.unit_counts,
        &mut regions.colony_counts,
        &mut regions.field_attacks,
        &mut regions.populations,
        &mut regions.defences,
        &mut regions.attacks,
    ] {
        read(host, file, table.as_flattened_mut())?;
    }
    game.standings.average_colony_sizes = read_words(host, file)?;
    let mut show_icon_counts = [0];
    read(host, file, &mut show_icon_counts)?;
    [game.show_icon_counts] = show_icon_counts;
    read(host, file, &mut game.tribe_strengths)?;
    read(host, file, &mut game.tribe_populations)?;
    read(host, file, &mut game.tribe_settlement_counts)?;
    read(host, file, game.tribe_region_strengths.as_flattened_mut())
}

fn read_map_window(game: &mut Game, host: &mut impl FileSystem, file: &DiskFile) -> Loading {
    game.cursor.column = read_word(host, file)?;
    game.cursor.row = read_word(host, file)?;
    game.map_zoom = read_word(host, file)?;
    game.view.center_column = read_word(host, file)?;
    game.view.center_row = read_word(host, file)?;
    Ok(())
}

fn read_map(game: &mut Game, host: &mut impl FileSystem, file: &DiskFile) -> Loading {
    let byte_count = game.map_bytes as usize;
    for plane in [
        &mut game.map.terrain,
        &mut game.map.features,
        &mut game.map.continents,
        &mut game.map.sites,
    ] {
        assert!(
            byte_count <= plane.len(),
            "{ROUTINE} reads {byte_count} bytes into a map plane that holds {}",
            plane.len()
        );
        read(host, file, &mut plane[..byte_count])?;
    }
    read(host, file, game.coarse_sea.as_flattened_mut())?;
    read(host, file, game.coarse_land.as_flattened_mut())
}

fn read_regions(game: &mut Game, host: &mut impl FileSystem, file: &DiskFile) -> Loading {
    let regions = &mut game.regions;
    let mut farmland_and_beyond = [0; 2 * REGION_COUNT];
    // BUG(1995) B70: the farmland is loaded as 32 bytes, running on into the settlement counts.
    read(host, file, &mut farmland_and_beyond)?;
    let (farmland, beyond) = farmland_and_beyond.split_at(regions.farmland.len());
    regions.farmland.copy_from_slice(farmland);
    regions.settlement_counts.copy_from_slice(beyond);
    regions.sizes = read_words(host, file)?;
    Ok(())
}

fn read_seeds(game: &mut Game, host: &mut impl FileSystem, file: &DiskFile) -> Loading {
    read_long(host, file)?;
    game.seed_base = read_long(host, file)?;
    game.scenery_seed = read_word(host, file)?;
    Ok(())
}

/// The hint flags saved with the game say which of music, event music and sounds are on.
/// Where any is off, the disc's music is stopped.
fn take_up_the_sound_choices(game: &mut Game, host: &mut (impl CdPlayer + SoundPlayer)) {
    let hint_flags = game.header.hint_flags();
    game.background_music_on = hint_flags & MUSIC_HINT;
    game.event_music_on = hint_flags & EVENT_MUSIC_HINT;
    game.sound_effects_on = hint_flags & SOUND_EFFECTS_HINT;
    let is_any_sound_off =
        game.event_music_on == 0 || game.background_music_on == 0 || game.sound_effects_on == 0;
    if is_any_sound_off {
        sound_play(game, host, STOP_MUSIC);
    }
    if game.background_music_on != 0 {
        load_tray(game);
    }
}
