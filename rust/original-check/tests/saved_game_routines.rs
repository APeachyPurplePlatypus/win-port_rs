//! Writing the game to a saved-game file gives the same bytes, through the same calls on the
//! file system, as the original routine.
//!
//! Left out: counts of records beyond the four filled with a pattern, whose bytes would only
//! repeat what the blank records give, and the four bytes the original takes from a value it
//! never set (entry B26 of the original's bugs), which the oracle answers as nought.

use colonization_rules::files::DiskFile;
use colonization_rules::game::Game;
use colonization_rules::host::{FileSystem, TickClock};
use colonization_rules::saved_game::{
    autosave, perform_save, save_game, DECADE_AUTOSAVE_SLOT, TURN_AUTOSAVE_SLOT, WINNING_SLOT,
};
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/saved_game.c`.
const SAVED_GAME_PATTERN_SALT: usize = 229;
const PATTERNED_RECORD_COUNT: usize = 4;
const PLANE_BYTES: usize = 64;
const STREAM_BYTES: usize = 8192;
const FILE_NAME: &[u8] = b"GAME01.SAV";

/// These match `oracle/groups/files.c`.
const NAME_BYTES: usize = 16;
const NOTED_BYTES: usize = 16;
const CLOSE_FILE_CALL: u8 = 3;

const HEADER_YEAR_OFFSET: usize = 10;
const HEADER_SEASON_OFFSET: usize = 12;
const HEADER_TURN_COUNTER_OFFSET: usize = 14;
const HEADER_PLAYER_NATION_OFFSET: usize = 24;
const HEADER_SETTLEMENT_COUNT_OFFSET: usize = 26;
const HEADER_UNIT_COUNT_OFFSET: usize = 28;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;

/// A file system that keeps every byte written and notes the last call made, as the
/// oracle's stand-ins do; every call answers 1.
#[derive(Default)]
struct CollectingFiles {
    ticks: i32,
    written: Vec<u8>,
    last_call: u8,
    calls_made: u8,
    last_byte_count: i32,
    name: [u8; NAME_BYTES],
    last_bytes: [u8; NOTED_BYTES],
}

const SYSTEM_ANSWER: i16 = 1;

impl CollectingFiles {
    fn note(&mut self, call: u8) {
        self.last_call = call;
        self.calls_made = self.calls_made.wrapping_add(1);
    }

    /// The call noted as the oracle's `struct noted_file_call` holds it. The routine's file
    /// is its own, never the one the oracle hands its file routines, and it moves nowhere.
    fn noted_call(&self) -> Vec<u8> {
        const ON_ANOTHER_FILE: u8 = 0;
        const UNUSED: u8 = 0;
        const NO_OFFSET: i32 = 0;
        let mut noted = vec![self.last_call, ON_ANOTHER_FILE, self.calls_made, UNUSED];
        noted.extend(self.last_byte_count.to_le_bytes());
        noted.extend(NO_OFFSET.to_le_bytes());
        noted.extend(self.name);
        noted.extend(self.last_bytes);
        noted
    }
}

impl FileSystem for CollectingFiles {
    fn open_file(&mut self, _name: &[u8], _file: &mut DiskFile) -> i16 {
        unreachable!("save_game opens no file to read")
    }

    fn create_file(&mut self, name: &[u8], _file: &mut DiskFile) -> i16 {
        const CREATE_FILE_CALL: u8 = 2;
        self.note(CREATE_FILE_CALL);
        let kept = name.len().min(NAME_BYTES - 1);
        self.name[..kept].copy_from_slice(&name[..kept]);
        SYSTEM_ANSWER
    }

    fn close_file(&mut self, _file: &mut DiskFile) -> i16 {
        self.note(CLOSE_FILE_CALL);
        SYSTEM_ANSWER
    }

    fn read_file(&mut self, _file: &DiskFile, _buffer: &mut [u8]) -> i16 {
        unreachable!("save_game reads nothing")
    }

    fn write_file(&mut self, _file: &DiskFile, bytes: &[u8]) -> i16 {
        const WRITE_FILE_CALL: u8 = 5;
        self.note(WRITE_FILE_CALL);
        self.last_byte_count = bytes.len() as i32;
        let noted = bytes.len().min(NOTED_BYTES);
        self.last_bytes[..noted].copy_from_slice(&bytes[..noted]);
        self.written.extend(bytes);
        SYSTEM_ANSWER
    }

    fn seek_file(&mut self, _file: &DiskFile, _offset: i32) -> i16 {
        unreachable!("save_game moves in no file")
    }

    fn file_size(&mut self, _file: &DiskFile) -> i32 {
        unreachable!("save_game asks no file's size")
    }

    fn read_text_line(&mut self, _file: &DiskFile, _line: &mut [u8], _most: i16) -> i16 {
        unreachable!("save_game reads no line of text")
    }
}

impl TickClock for CollectingFiles {
    fn ticks(&mut self) -> i32 {
        self.ticks
    }
}

/// Hands out the pattern for each global in the order the oracle fills them, each salted
/// with its place in that order.
struct Patterns {
    next_salt: usize,
}

impl Patterns {
    fn next(&mut self, byte_count: usize) -> Vec<u8> {
        let salt = self.next_salt;
        self.next_salt += 1;
        (0..byte_count)
            .map(|position| pattern_byte(position, salt))
            .collect()
    }

    fn fill(&mut self, bytes: &mut [u8]) {
        let pattern = self.next(bytes.len());
        bytes.copy_from_slice(&pattern);
    }

    /// Fills the records as one block of bytes, as the original's tables are held.
    fn fill_records<R, const N: usize>(
        &mut self,
        records: &mut [R],
        bytes_of: fn(&mut R) -> &mut [u8; N],
    ) {
        let pattern = self.next(records.len() * N);
        for (record, bytes) in records.iter_mut().zip(pattern.chunks(N)) {
            bytes_of(record).copy_from_slice(bytes);
        }
    }

    fn fill_flattened<const N: usize>(&mut self, rows: &mut [[u8; N]]) {
        self.fill(rows.as_flattened_mut());
    }

    fn fill_words(&mut self, words: &mut [i16]) {
        let pattern = self.next(words.len() * 2);
        for (word, bytes) in words.iter_mut().zip(pattern.chunks(2)) {
            *word = i16::from_le_bytes([bytes[0], bytes[1]]);
        }
    }

    fn next_word(&mut self) -> i16 {
        let mut word = [0];
        self.fill_words(&mut word);
        word[0]
    }
}

/// The game as the oracle fills it, global by global (see `fill_saved_globals`).
fn patterned_game() -> Game {
    let mut game = Game::blank();
    let mut patterns = Patterns {
        next_salt: SAVED_GAME_PATTERN_SALT,
    };
    patterns.fill(&mut game.header.0);
    patterns.fill_records(&mut game.nation_texts, |text| &mut text.0);
    patterns.fill_flattened(&mut game.nation_triples);
    patterns.fill_records(&mut game.colonies[..PATTERNED_RECORD_COUNT], |colony| {
        &mut colony.0
    });
    patterns.fill_records(&mut game.units.records[..PATTERNED_RECORD_COUNT], |unit| {
        &mut unit.0
    });
    patterns.fill_records(&mut game.nations, |nation| &mut nation.0);
    patterns.fill_records(
        &mut game.settlements[..PATTERNED_RECORD_COUNT],
        |settlement| &mut settlement.0,
    );
    patterns.fill_records(&mut game.tribes, |tribe| &mut tribe.0);
    patterns.fill_records(&mut game.leader_traits, |traits| &mut traits.0);

    let standings = &mut game.standings;
    patterns.fill(&mut standings.unit_counts);
    patterns.fill(&mut standings.colony_counts);
    patterns.fill(&mut standings.free_colonists);
    patterns.fill(&mut standings.colony_populations);
    patterns.fill(&mut standings.populations);
    patterns.fill(&mut standings.defence_strengths);
    patterns.fill(&mut standings.cargo_capacities);
    patterns.fill(&mut standings.ship_counts);
    let mut military_powers = [0; 4];
    patterns.fill_words(&mut military_powers);
    standings.military_powers = military_powers.map(|power| power as u16);
    patterns.fill(&mut standings.armed_ship_counts);
    patterns.fill(&mut standings.military_targets);
    patterns.fill(&mut standings.field_attack_strengths);
    patterns.fill_flattened(&mut standings.unit_tallies);

    let regions = &mut game.regions;
    patterns.fill(&mut regions.settlement_counts);
    patterns.fill(&mut regions.flags);
    patterns.fill_flattened(&mut regions.unit_counts);
    patterns.fill_flattened(&mut regions.colony_counts);
    patterns.fill_flattened(&mut regions.field_attacks);
    patterns.fill_flattened(&mut regions.populations);
    patterns.fill_flattened(&mut regions.defences);
    patterns.fill_flattened(&mut regions.attacks);
    patterns.fill_words(&mut game.standings.average_colony_sizes);
    let mut show_icon_counts = [0];
    patterns.fill(&mut show_icon_counts);
    game.show_icon_counts = show_icon_counts[0];
    patterns.fill(&mut game.tribe_strengths);
    patterns.fill(&mut game.tribe_populations);
    patterns.fill(&mut game.tribe_settlement_counts);
    patterns.fill_flattened(&mut game.tribe_region_strengths);

    game.cursor.column = patterns.next_word();
    game.cursor.row = patterns.next_word();
    game.map_zoom = patterns.next_word();
    game.view.center_column = patterns.next_word();
    game.view.center_row = patterns.next_word();
    game.map.terrain = patterns.next(PLANE_BYTES);
    game.map.features = patterns.next(PLANE_BYTES);
    game.map.continents = patterns.next(PLANE_BYTES);
    game.map.sites = patterns.next(PLANE_BYTES);
    patterns.fill_flattened(&mut game.coarse_sea);
    patterns.fill_flattened(&mut game.coarse_land);
    patterns.fill(&mut game.regions.farmland);
    patterns.fill_words(&mut game.regions.sizes);
    let seed_base = patterns.next(4);
    game.seed_base = i32::from_le_bytes([seed_base[0], seed_base[1], seed_base[2], seed_base[3]]);
    game.scenery_seed = patterns.next_word();
    patterns.fill_records(&mut game.routes, |route| &mut route.0);
    game
}

/// What a case sets beside the patterns.
#[derive(Clone, Copy)]
struct Case {
    colony_count: i16,
    unit_count: i16,
    settlement_count: i16,
    map_width: i16,
    map_height: i16,
    map_bytes: i16,
    ticks: i32,
}

impl Case {
    fn oracle_input(&self) -> Vec<u8> {
        let words = [
            self.colony_count,
            self.unit_count,
            self.settlement_count,
            self.map_width,
            self.map_height,
            self.map_bytes,
        ];
        let mut input: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        input.extend(self.ticks.to_le_bytes());
        input
    }

    fn game(&self) -> Game {
        let mut game = patterned_game();
        for (offset, count) in [
            (HEADER_COLONY_COUNT_OFFSET, self.colony_count),
            (HEADER_UNIT_COUNT_OFFSET, self.unit_count),
            (HEADER_SETTLEMENT_COUNT_OFFSET, self.settlement_count),
        ] {
            game.header.0[offset..offset + 2].copy_from_slice(&count.to_le_bytes());
        }
        game.map_size.width = self.map_width;
        game.map_size.height = self.map_height;
        game.map_bytes = u32::from(self.map_bytes as u16);
        game
    }
}

fn ported_answer(case: &Case) -> Vec<u8> {
    let mut game = case.game();
    let mut files = CollectingFiles {
        ticks: case.ticks,
        ..CollectingFiles::default()
    };
    let result = save_game(&mut game, &mut files, FILE_NAME);

    let mut answer = result.to_le_bytes().to_vec();
    answer.extend(files.noted_call());
    answer.extend((files.written.len() as i32).to_le_bytes());
    let mut stream = files.written.clone();
    stream.resize(STREAM_BYTES, 0);
    answer.extend(stream);
    answer.extend(game.random.state.to_le_bytes());
    answer
}

/// No records, one, and as many as are filled, in each of the three counted tables alone
/// and together; map planes with nothing, one byte, and all of their bytes in use; a map
/// size that is not the planes'; and clocks at nought, in the middle, past 16 bits and
/// below nought.
fn cases() -> Vec<Case> {
    const PATTERNED: i16 = PATTERNED_RECORD_COUNT as i16;
    const COUNTS: [(i16, i16, i16); 8] = [
        (0, 0, 0),
        (1, 0, 0),
        (0, 1, 0),
        (0, 0, 1),
        (1, 1, 1),
        (2, 0, 3),
        (PATTERNED, PATTERNED, PATTERNED),
        (PATTERNED, 3, 2),
    ];
    const MAP_BYTES: [i16; 3] = [0, 1, PLANE_BYTES as i16];
    const TICKS: [i32; 4] = [0, 12345, 0x0001_8001, -1];

    let mut cases = Vec::new();
    for (colony_count, unit_count, settlement_count) in COUNTS {
        for map_bytes in MAP_BYTES {
            for ticks in TICKS {
                cases.push(Case {
                    colony_count,
                    unit_count,
                    settlement_count,
                    map_width: 58,
                    map_height: 72,
                    map_bytes,
                    ticks,
                });
            }
        }
    }
    cases
}

#[test]
fn save_game_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases() {
        oracle_input.extend(case.oracle_input());
        ported_results.extend(ported_answer(&case));
    }
    assert_matches_original("save_game", &oracle_input, &ported_results);
}

/// The slots with names of their own, the slots on either side of them, nought and below
/// nought, for each of the four powers and over years of two to four digits and below
/// nought. A slot named for the year with a player that is none of the four is refused (see
/// `BuildSaveGameName`), so those cases are given only the slots with names of their own.
#[test]
fn perform_save_matches_the_original() {
    const NAMED_SLOTS: [i16; 3] = [DECADE_AUTOSAVE_SLOT, TURN_AUTOSAVE_SLOT, WINNING_SLOT];
    const OTHER_SLOTS: [i16; 5] = [0, 1, 7, 11, -1];
    const YEARS: [i16; 5] = [1492, 1600, 1850, 99, -5];
    const PLAYERS_OF_NO_POWER: [i16; 2] = [4, -1];

    let mut cases = Vec::new();
    for player_nation in 0..4 {
        for slot in NAMED_SLOTS.into_iter().chain(OTHER_SLOTS) {
            cases.extend(YEARS.map(|year| [slot, player_nation, year]));
        }
    }
    for player_nation in PLAYERS_OF_NO_POWER {
        for slot in NAMED_SLOTS {
            cases.push([slot, player_nation, YEARS[0]]);
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for [slot, player_nation, year] in cases {
        oracle_input.extend(
            [slot, player_nation, year]
                .iter()
                .flat_map(|word| word.to_le_bytes()),
        );

        let mut game = small_save_game(&[
            (HEADER_PLAYER_NATION_OFFSET, player_nation),
            (HEADER_YEAR_OFFSET, year),
        ]);
        let mut files = CollectingFiles::default();
        perform_save(&mut game, &mut files, slot);
        ported_results.extend(small_save_answer(&files));
    }
    assert_matches_original("perform_save", &oracle_input, &ported_results);
}

/// Years that end in nought and years that do not, below nought too; both seasons and one
/// beyond them; and turn counts on either side of the two after which the decade is saved.
#[test]
fn autosave_matches_the_original() {
    const YEARS: [i16; 6] = [1500, 1620, 1621, 1625, -10, -7];
    const SEASONS: [i16; 3] = [0, 1, 2];
    const TURN_COUNTS: [i16; 5] = [0, 2, 3, 200, -1];
    const PLAYER_NATIONS: [i16; 2] = [0, 3];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for player_nation in PLAYER_NATIONS {
        for year in YEARS {
            for season in SEASONS {
                for turn_count in TURN_COUNTS {
                    let fields = [
                        (HEADER_PLAYER_NATION_OFFSET, player_nation),
                        (HEADER_YEAR_OFFSET, year),
                        (HEADER_SEASON_OFFSET, season),
                        (HEADER_TURN_COUNTER_OFFSET, turn_count),
                    ];
                    oracle_input.extend(fields.iter().flat_map(|(_, value)| value.to_le_bytes()));

                    let mut game = small_save_game(&fields);
                    let mut files = CollectingFiles::default();
                    autosave(&mut game, &mut files);
                    ported_results.extend(small_save_answer(&files));
                }
            }
        }
    }
    assert_matches_original("autosave", &oracle_input, &ported_results);
}

/// The game as the oracle's `prepare_small_save` leaves it, with the given 16-bit fields of
/// its header set.
fn small_save_game(header_fields: &[(usize, i16)]) -> Game {
    let mut game = Case {
        colony_count: 0,
        unit_count: 0,
        settlement_count: 0,
        map_width: 58,
        map_height: 72,
        map_bytes: 0,
        ticks: 0,
    }
    .game();
    for (offset, value) in header_fields {
        game.header.0[*offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    game
}

/// The answer the oracle's `write_small_save` gives.
fn small_save_answer(files: &CollectingFiles) -> Vec<u8> {
    let mut answer = files.noted_call();
    answer.extend((files.written.len() as i32).to_le_bytes());
    answer
}

#[test]
#[should_panic(expected = "save_game writes 65 bytes of a map plane that holds 64")]
fn a_map_plane_shorter_than_its_count_is_refused() {
    let case = Case {
        map_bytes: PLANE_BYTES as i16 + 1,
        ..cases()[0]
    };
    ported_answer(&case);
}

#[test]
#[should_panic(expected = "save_game writes 65334 bytes of a table that holds 9696")]
fn a_negative_record_count_is_refused() {
    let case = Case {
        colony_count: -1,
        ..cases()[0]
    };
    ported_answer(&case);
}
