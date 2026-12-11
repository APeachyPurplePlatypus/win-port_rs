//! Reading a map from its file, and sizing the map from it, give the same map, the same
//! error and the same calls on the file system as the original routines.
//!
//! Left out: maps with more squares than the planes hold, and names that do not fit the
//! bytes the original copies them into, both of which the port refuses (see the tests at
//! the end).

use colonization_rules::files::DiskFile;
use colonization_rules::game::Game;
use colonization_rules::host::FileSystem;
use colonization_rules::map_file::{load_map_file, map_startup};
use colonization_rules::map_planes::MapPlanes;
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/map_file.c`.
const PLANE_BYTES: usize = 64;
const FILE_BYTES: usize = 256;
const NAME_BYTES: usize = 20;
const PLANE_PATTERN_SALT: usize = 331;
const MAP_CELLS_NOT_SET: i32 = 0x5a5a_5a5a;
const MAP_ERROR_NOT_SET: i16 = 0x77;

const MAP_BYTES_NOT_SET: u32 = 0x5a5a_5a5a;
const VIEW_NOT_SET: i16 = 0x7777;

/// These match `oracle/groups/files.c`.
const NOTED_NAME_BYTES: usize = 16;
const OPEN_FILE_CALL: u8 = 1;
const CLOSE_FILE_CALL: u8 = 3;

/// A map file whose reads hand out its bytes in turn, the read numbered `failing_read`
/// failing, and whose other calls answer as the case says and are noted as the oracle's
/// stand-ins note them.
struct MapFile {
    bytes: Vec<u8>,
    position: usize,
    failing_read: i16,
    reads_asked: i16,
    open_answer: i16,
    last_call: u8,
    calls_made: u8,
    name: [u8; NOTED_NAME_BYTES],
}

impl MapFile {
    fn note(&mut self, call: u8) {
        self.last_call = call;
        self.calls_made = self.calls_made.wrapping_add(1);
    }

    /// The calls noted as the oracle's `struct noted_file_call` holds them: the routine's
    /// file is its own, and it neither moves in the file nor writes to it.
    fn noted_calls(&self) -> Vec<u8> {
        let mut noted = vec![self.last_call, 0, self.calls_made, 0];
        noted.extend(0i32.to_le_bytes());
        noted.extend(0i32.to_le_bytes());
        noted.extend(self.name);
        noted.extend([0; 16]);
        noted
    }
}

impl FileSystem for MapFile {
    fn open_file(&mut self, name: &[u8], _file: &mut DiskFile) -> i16 {
        self.note(OPEN_FILE_CALL);
        let kept = name.len().min(NOTED_NAME_BYTES - 1);
        self.name[..kept].copy_from_slice(&name[..kept]);
        self.open_answer
    }

    fn create_file(&mut self, _name: &[u8], _file: &mut DiskFile) -> i16 {
        unreachable!("load_map_file makes no file")
    }

    fn close_file(&mut self, _file: &mut DiskFile) -> i16 {
        self.note(CLOSE_FILE_CALL);
        self.open_answer
    }

    fn read_file(&mut self, _file: &DiskFile, buffer: &mut [u8]) -> i16 {
        let read_number = self.reads_asked;
        self.reads_asked += 1;
        if read_number == self.failing_read {
            return 0;
        }
        let end = self.position + buffer.len();
        buffer.copy_from_slice(&self.bytes[self.position..end]);
        self.position = end;
        1
    }

    fn write_file(&mut self, _file: &DiskFile, _bytes: &[u8]) -> i16 {
        unreachable!("load_map_file writes nothing")
    }

    fn seek_file(&mut self, _file: &DiskFile, _offset: i32) -> i16 {
        unreachable!("load_map_file moves in no file")
    }

    fn file_size(&mut self, _file: &DiskFile) -> i32 {
        unreachable!("load_map_file asks no file's size")
    }

    fn read_text_line(&mut self, _file: &DiskFile, _line: &mut [u8], _most: i16) -> i16 {
        unreachable!("load_map_file reads no line of text")
    }
}

#[derive(Clone, Copy)]
struct Case {
    open_answer: i16,
    failing_read: i16,
    map_version: i16,
    map_size: (i16, i16),
    name: &'static [u8],
    file_size: (i16, i16),
    file_version: i16,
}

impl Case {
    fn file_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(self.file_size.0.to_le_bytes());
        bytes.extend(self.file_size.1.to_le_bytes());
        bytes.extend(self.file_version.to_le_bytes());
        bytes.extend((0..FILE_BYTES - bytes.len()).map(|position| position as u8 ^ 0xa5));
        bytes
    }

    fn name_bytes(&self) -> [u8; NAME_BYTES] {
        let mut name = [0; NAME_BYTES];
        name[..self.name.len()].copy_from_slice(self.name);
        name
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        for word in [
            self.open_answer,
            self.failing_read,
            self.map_version,
            self.map_size.0,
            self.map_size.1,
        ] {
            input.extend(word.to_le_bytes());
        }
        input.extend(self.name_bytes());
        input.extend(self.file_bytes());
        input
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        let mut planes = MapPlanes::with_byte_count(PLANE_BYTES);
        let pattern: Vec<u8> = (0..3 * PLANE_BYTES)
            .map(|position| pattern_byte(position, PLANE_PATTERN_SALT))
            .collect();
        planes.terrain = pattern[..PLANE_BYTES].to_vec();
        planes.features = pattern[PLANE_BYTES..2 * PLANE_BYTES].to_vec();
        planes.continents = pattern[2 * PLANE_BYTES..].to_vec();
        game.map = planes;
        game.map_cells = MAP_CELLS_NOT_SET;
        game.map_load_error = MAP_ERROR_NOT_SET;
        game.map_version = self.map_version;
        game.map_size.width = self.map_size.0;
        game.map_size.height = self.map_size.1;
        game.map_file_name[..NAME_BYTES].copy_from_slice(&self.name_bytes());
        game
    }

    fn ported_answer(&self) -> Vec<u8> {
        let mut game = self.game();
        let mut file = MapFile {
            bytes: self.file_bytes(),
            position: 0,
            failing_read: self.failing_read,
            reads_asked: 0,
            open_answer: self.open_answer,
            last_call: 0,
            calls_made: 0,
            name: [0; NOTED_NAME_BYTES],
        };
        let result = load_map_file(&mut game, &mut file);

        let mut answer = Vec::new();
        for word in [
            result,
            game.map_load_error,
            game.map_size.width,
            game.map_size.height,
            game.map_version,
        ] {
            answer.extend(word.to_le_bytes());
        }
        answer.extend(game.map_cells.to_le_bytes());
        answer.extend(&game.map.terrain);
        answer.extend(&game.map.features);
        answer.extend(&game.map.continents);
        answer.extend(file.reads_asked.to_le_bytes());
        answer.extend(file.noted_calls());
        answer
    }
}

const NO_READ_FAILS: i16 = 99;
/// A map that loads, filling the planes.
const BASE: Case = Case {
    open_answer: 1,
    failing_read: NO_READ_FAILS,
    map_version: 4,
    map_size: (58, 72),
    name: b"AMER2.MP",
    file_size: (8, 8),
    file_version: 4,
};

/// The file opening or not, with an answer below nought too; each read failing, and none;
/// the version the loader takes, one on either side of it and one below nought, after a
/// map of each version and before any; maps filling the planes, smaller, of no squares,
/// and of a size the game had before; names empty, short and as long as fits.
fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for open_answer in [0, 1, -1] {
        for failing_read in [0, 1, 2, 3, 4, NO_READ_FAILS] {
            cases.push(Case {
                open_answer,
                failing_read,
                ..BASE
            });
        }
    }
    for map_version in [-1, 0, 3, 4, 5] {
        for file_version in [-1, 3, 4, 5] {
            cases.push(Case {
                map_version,
                file_version,
                ..BASE
            });
        }
    }
    for file_size in [(5, 3), (1, 1), (0, 10), (10, 0), (16, 4)] {
        cases.push(Case { file_size, ..BASE });
    }
    for name in [&b""[..], b"NEWWORLD.MP", b"nineteen_letters_xx"] {
        cases.push(Case { name, ..BASE });
    }
    cases
}

#[test]
fn load_map_file_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases() {
        oracle_input.extend(case.oracle_input());
        ported_results.extend(case.ported_answer());
    }
    assert_matches_original("load_map_file", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "load_map_file reads 65 bytes into a map plane that holds 64")]
fn a_map_with_more_squares_than_its_planes_is_refused() {
    let case = Case {
        file_size: (13, 5),
        ..BASE
    };
    case.ported_answer();
}

#[test]
#[should_panic(expected = "load_map_file copies a name of 20 letters into 20 bytes")]
fn a_name_longer_than_the_original_copies_is_refused() {
    let mut game = Game::blank();
    game.map_file_name[..20].copy_from_slice(b"twenty_letters_name_");
    let mut file = MapFile {
        bytes: Vec::new(),
        position: 0,
        failing_read: 0,
        reads_asked: 0,
        open_answer: 1,
        last_call: 0,
        calls_made: 0,
        name: [0; NOTED_NAME_BYTES],
    };
    load_map_file(&mut game, &mut file);
}

struct StartupCase {
    open_answer: i16,
    failing_read: i16,
    big: i16,
    name: &'static [u8],
    size_in_the_file: (i16, i16),
}

impl StartupCase {
    fn name_bytes(&self) -> [u8; NAME_BYTES] {
        let mut name = [0; NAME_BYTES];
        name[..self.name.len()].copy_from_slice(self.name);
        name
    }

    fn file_bytes(&self) -> Vec<u8> {
        let (width, height) = self.size_in_the_file;
        [width.to_le_bytes(), height.to_le_bytes()].concat()
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        for word in [self.open_answer, self.failing_read, self.big] {
            input.extend(word.to_le_bytes());
        }
        input.extend(self.name_bytes());
        input.extend(self.file_bytes());
        input
    }

    fn ported_answer(&self) -> Vec<u8> {
        let mut game = Game::blank();
        game.map_size.width = VIEW_NOT_SET;
        game.map_size.height = VIEW_NOT_SET;
        game.map_cells = MAP_CELLS_NOT_SET;
        game.map_bytes = MAP_BYTES_NOT_SET;
        game.view_pixel_width = VIEW_NOT_SET;
        game.view_pixel_height = VIEW_NOT_SET;
        game.map_load_error = MAP_ERROR_NOT_SET;
        game.map_file_name[..NAME_BYTES].copy_from_slice(&self.name_bytes());
        let mut file = MapFile {
            bytes: self.file_bytes(),
            position: 0,
            failing_read: self.failing_read,
            reads_asked: 0,
            open_answer: self.open_answer,
            last_call: 0,
            calls_made: 0,
            name: [0; NOTED_NAME_BYTES],
        };
        let result = map_startup(&mut game, &mut file, self.big);

        let mut answer = Vec::new();
        for word in [
            result,
            game.map_load_error,
            game.map_size.width,
            game.map_size.height,
        ] {
            answer.extend(word.to_le_bytes());
        }
        answer.extend(game.map_cells.to_le_bytes());
        answer.extend(game.map_bytes.to_le_bytes());
        answer.extend(game.view_pixel_width.to_le_bytes());
        answer.extend(game.view_pixel_height.to_le_bytes());
        answer.extend(file.reads_asked.to_le_bytes());
        answer.extend(file.noted_calls());
        answer
    }
}

/// The file opening or not, with answers above one and below nought; its read failing and
/// not; the standard map, the big map and a big map asked for with every bit; sizes in the
/// file of the standard map, others, none and one of two sides below nought, and for the
/// big map counts of squares beyond 16 bits. Left out: such counts for the standard map,
/// whose planes the original would ask Windows for and be refused, and which the port
/// refuses.
#[test]
fn map_startup_matches_the_original() {
    const SIZES_IN_THE_FILE: [(i16, i16); 7] = [
        (120, 75),
        (58, 72),
        (1, 1),
        (0, 0),
        (181, 181),
        (-1, -7),
        (0, -5),
    ];
    /// Counts of squares beyond 16 bits, which only the big map's planes, of a size of
    /// their own, can be made for.
    const SIZES_ONLY_OF_THE_BIG_MAP: [(i16, i16); 2] = [(200, 200), (300, -300)];
    let mut cases = Vec::new();
    for open_answer in [1, 0, 2, -1] {
        for failing_read in [NO_READ_FAILS, 0] {
            for big in [0, 1, -1] {
                let sizes_of_the_big_map = if big != 0 {
                    &SIZES_ONLY_OF_THE_BIG_MAP[..]
                } else {
                    &[]
                };
                for &size_in_the_file in SIZES_IN_THE_FILE.iter().chain(sizes_of_the_big_map) {
                    cases.push(StartupCase {
                        open_answer,
                        failing_read,
                        big,
                        name: b"AMER2.MP",
                        size_in_the_file,
                    });
                }
            }
        }
    }
    for name in [&b""[..], b"nineteen_letters_xx"] {
        cases.push(StartupCase {
            open_answer: 1,
            failing_read: NO_READ_FAILS,
            big: 0,
            name,
            size_in_the_file: (40, 30),
        });
    }
    let oracle_input: Vec<u8> = cases.iter().flat_map(StartupCase::oracle_input).collect();
    let ported_results: Vec<u8> = cases.iter().flat_map(StartupCase::ported_answer).collect();
    assert_matches_original("map_startup", &oracle_input, &ported_results);
}
