//! Sizing the map from its file and making its planes, and reading a map from its file into
//! the planes made for it.

use crate::byte_order::swap_word_identity_1038_e4e2;
use crate::files::{
    disk_file_dtor, file_msopen_file_1038_e492, msclose_file_1038_e4f7, read_file_1038_e4b8,
    DiskFile,
};
use crate::game::Game;
use crate::host::FileSystem;
use crate::map::{map_check, MapSize};
use crate::map_memory::allocate_map_memory;
use crate::text::terminated_text;

/// The only version of the map file taken once a map has been read.
pub const MAP_FILE_VERSION: i16 = 4;
pub const MAP_FILE_NAME_BYTES: usize = 80;

/// What [`load_map_file`] gives.
pub const MAP_LOADED: i16 = 0;
pub const MAP_NOT_LOADED: i16 = 1;

/// Which step of reading a map failed, as [`load_map_file`] notes it; nought for none.
pub const MAP_FILE_NOT_OPENED: i16 = 1;
pub const MAP_HEADING_CUT_SHORT: i16 = 2;
pub const MAP_VERSION_REFUSED: i16 = 3;
/// The first plane cut short; the next two follow it.
pub const MAP_PLANE_CUT_SHORT: i16 = 4;
const NO_MAP_ERROR: i16 = 0;

const ROUTINE: &str = "load_map_file";
const STARTUP_ROUTINE: &str = "map_startup";

/// What [`map_startup`] gives.
pub const MAP_STARTED: i16 = 0;
pub const MAP_NOT_STARTED: i16 = 1;
/// The game's map error where the map's planes could not be made.
pub const MAP_PLANES_NOT_MADE: i16 = 0x13;
/// The size of the game's standard map, which a map file may change.
const STANDARD_MAP_SIZE: MapSize = MapSize {
    width: 120,
    height: 75,
};
const PLANES_GIVEN: i16 = 0;
/// How many bytes the original copies the file's name into.
const NAME_BYTES: usize = 0x14;
const NO_ERROR_ANSWER: i16 = 0;

/// The original's `load_map_file`: reads the map file the game names into the three planes
/// made for it: the map's width and height, the file's version, then each plane's bytes.
/// Gives [`MAP_LOADED`], or [`MAP_NOT_LOADED`] with the step that failed noted in the
/// game's map error. The first map read takes any version and sets the one later maps
/// must have.
///
/// Panics, naming the routine, where the name does not fit the bytes the original copies
/// it into, and where a plane holds fewer bytes than the map has squares: the original
/// would write on past them.
pub fn load_map_file(game: &mut Game, files: &mut impl FileSystem) -> i16 {
    let mut file = DiskFile::default();
    let name = terminated_text(&game.map_file_name, 0, ROUTINE);
    assert!(
        name.len() < NAME_BYTES,
        "{ROUTINE} copies a name of {} letters into {NAME_BYTES} bytes",
        name.len()
    );
    let mut copied_name = [0; NAME_BYTES];
    copied_name[..name.len()].copy_from_slice(name);
    let name_length = name.len();
    let outcome = read_map(game, files, &mut file, &copied_name[..name_length]);
    match outcome {
        MapRead::Loaded => game.map_load_error = NO_MAP_ERROR,
        MapRead::Failed(step) => game.map_load_error = step,
        MapRead::RefusedByCheck => {}
    }
    msclose_file_1038_e4f7(files, &mut file);
    disk_file_dtor(files, &mut file);
    if outcome == MapRead::Loaded {
        MAP_LOADED
    } else {
        MAP_NOT_LOADED
    }
}

/// The original's `map_startup`: sizes the map, at the standard size unless the map file
/// the game names gives another in its first four bytes, then makes the map's planes, of a
/// fixed size where `big` is not nought. Gives [`MAP_STARTED`], or [`MAP_NOT_STARTED`] with
/// [`MAP_PLANES_NOT_MADE`] noted where the planes could not be made. The file is closed
/// where it was opened, and again as it ceases to be.
///
/// The original reads the file only while a mark that nothing in the game ever sets is
/// clear; the port always reads it.
pub fn map_startup(game: &mut Game, files: &mut impl FileSystem, big: i16) -> i16 {
    let mut file = DiskFile::default();
    let name = terminated_text(&game.map_file_name, 0, STARTUP_ROUTINE);
    let is_opened = file_msopen_file_1038_e492(files, &mut file, name) != 0;
    game.map_size = STANDARD_MAP_SIZE;
    count_map_cells(game);
    if is_opened && read_map_size(game, files, &file) {
        count_map_cells(game);
    }
    let outcome = make_map_planes(game, big);
    if is_opened {
        msclose_file_1038_e4f7(files, &mut file);
    }
    disk_file_dtor(files, &mut file);
    outcome
}

/// The map's count of squares, worked out in 32 bits from its size.
fn count_map_cells(game: &mut Game) {
    let size = game.map_size;
    game.map_cells = i32::from(size.width) * i32::from(size.height);
}

fn make_map_planes(game: &mut Game, big: i16) -> i16 {
    if map_check() != 0 {
        return MAP_NOT_STARTED;
    }
    if allocate_map_memory(game, big) != PLANES_GIVEN {
        game.map_load_error = MAP_PLANES_NOT_MADE;
        return MAP_NOT_STARTED;
    }
    MAP_STARTED
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MapRead {
    Loaded,
    /// A step failed; the step is noted.
    Failed(i16),
    /// The map's size was refused; nothing is noted. The check refuses no size.
    RefusedByCheck,
}

fn read_map(
    game: &mut Game,
    files: &mut impl FileSystem,
    file: &mut DiskFile,
    name: &[u8],
) -> MapRead {
    if file_msopen_file_1038_e492(files, file, name) == NO_ERROR_ANSWER {
        return MapRead::Failed(MAP_FILE_NOT_OPENED);
    }
    if !read_map_size(game, files, file) {
        return MapRead::Failed(MAP_HEADING_CUT_SHORT);
    }
    let mut version = [0; 2];
    if read_file_1038_e4b8(files, file, &mut version) == NO_ERROR_ANSWER {
        return MapRead::Failed(MAP_HEADING_CUT_SHORT);
    }
    let version = swap_word_identity_1038_e4e2(i16::from_le_bytes(version));
    let is_first_map = game.map_version < 0;
    if version != MAP_FILE_VERSION && !is_first_map {
        return MapRead::Failed(MAP_VERSION_REFUSED);
    }
    game.map_version = version;
    count_map_cells(game);
    if map_check() != 0 {
        return MapRead::RefusedByCheck;
    }
    let cells = plane_bytes_to_read(game);
    let planes = [
        &mut game.map.terrain,
        &mut game.map.features,
        &mut game.map.continents,
    ];
    for (plane_number, plane) in (0..).zip(planes) {
        if read_file_1038_e4b8(files, file, &mut plane[..cells]) == NO_ERROR_ANSWER {
            return MapRead::Failed(MAP_PLANE_CUT_SHORT + plane_number);
        }
    }
    MapRead::Loaded
}

/// Reads the width and height into the game's map size, where the original reads them,
/// and gives whether that worked.
fn read_map_size(game: &mut Game, files: &mut impl FileSystem, file: &DiskFile) -> bool {
    let size = game.map_size;
    let mut bytes = [0; 4];
    bytes[..2].copy_from_slice(&size.width.to_le_bytes());
    bytes[2..].copy_from_slice(&size.height.to_le_bytes());
    let has_read = read_file_1038_e4b8(files, file, &mut bytes) != NO_ERROR_ANSWER;
    game.map_size.width = swap_word_identity_1038_e4e2(i16::from_le_bytes([bytes[0], bytes[1]]));
    game.map_size.height = swap_word_identity_1038_e4e2(i16::from_le_bytes([bytes[2], bytes[3]]));
    has_read
}

/// How many bytes each plane is read into: one for each square.
fn plane_bytes_to_read(game: &Game) -> usize {
    let cells = game.map_cells;
    let shortest_plane = [&game.map.terrain, &game.map.features, &game.map.continents]
        .iter()
        .map(|plane| plane.len())
        .min()
        .unwrap_or(0);
    usize::try_from(cells)
        .ok()
        .filter(|cells| *cells <= shortest_plane)
        .unwrap_or_else(|| {
            panic!("{ROUTINE} reads {cells} bytes into a map plane that holds {shortest_plane}")
        })
}
