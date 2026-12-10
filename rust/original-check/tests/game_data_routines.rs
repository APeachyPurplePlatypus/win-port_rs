//! The routines that fill the game's tables from the lines of its loaded text file give
//! the same results as the original ones.
//!
//! The original routines read numbers through the 1995 runtime library; the oracle links
//! stand-ins for it, as the comparisons of the text reader's routines say.

use colonization_rules::far_pointer::FarPointer;
use colonization_rules::game::Game;
use colonization_rules::game_data::{load_data, load_terrain};
use colonization_rules::heap::Heap;
use colonization_rules::host::Resources;
use colonization_rules::system_resources::{ResourceKind, ResourceRef};
use colonization_rules::terrain::{TerrainFacts, TERRAIN_FACTS_COUNT, TERRAIN_FACTS_RECORD_BYTES};
use original_check::{assert_matches_original, pattern_byte};

/// The sizes of the loaded text and of the pool's block the oracle's runner reads.
const LOADED_TEXT_BYTES: usize = 128;
const POOL_BLOCK_BYTES: usize = 128;
const TERRAIN_FACTS_PATTERN_SALT: usize = 293;

/// A game whose terrain facts hold their pattern, whose pool has a block that is not
/// locked yet with `used` bytes handed out, and whose loaded text is `line` and a newline
/// followed by bytes that are no part of it.
fn game_about_to_read(line: &[u8], used: u16, text_count: i16) -> Game {
    let mut game = Game::blank();
    for (kind, facts) in game.terrain_facts.iter_mut().enumerate() {
        *facts = TerrainFacts(std::array::from_fn(|offset| {
            pattern_byte(
                kind * TERRAIN_FACTS_RECORD_BYTES + offset,
                TERRAIN_FACTS_PATTERN_SALT,
            )
        }));
    }
    let block = (0..POOL_BLOCK_BYTES)
        .map(|position| pattern_byte(position, line.len()) | 0x80)
        .collect();
    game.text_pool.heap = Heap::locked_over(block);
    game.text_pool.heap.is_locked = false;
    game.text_pool.heap.used = used;
    game.text_pool.heap.avail = POOL_BLOCK_BYTES as u16 - used;
    game.text_pool.count = text_count;

    let mut loaded_text = vec![b'~'; LOADED_TEXT_BYTES];
    loaded_text[..line.len()].copy_from_slice(line);
    loaded_text[line.len()] = b'\n';
    game.text_reader.loaded_text = loaded_text;
    game
}

/// A full line, one with numbers in each base and blanks to tidy, one whose numbers do
/// not fit a byte or are negative, one with too few fields and an empty one; read into the
/// first kind of terrain, one in the middle and the last, with the name stored at the
/// start of the pool's block and further in.
///
/// Left out: a kind of terrain outside the table, which the port refuses.
#[test]
fn load_terrain_matches_the_original() {
    const LINES: [&[u8]; 5] = [
        b"Tundra,1,2,3,4,5,6,7,8,9,10,11,12,13",
        b" Mixed_Forest , 0x1f,0b101, 0d9 ,7, 0,1,2,3,4,5,6,7,8, 99",
        b"Hills,256,300,-1,-128,255,0x1ff,1000,32767,-32768,65535,65536,1,2",
        b"Ocean,4,2",
        b"",
    ];
    const ROWS: [i16; 3] = [0, 14, TERRAIN_FACTS_COUNT as i16 - 1];
    const POOL_STATES: [(u16, i16); 2] = [(0, 0), (20, 7)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in LINES {
        for row in ROWS {
            for (used, text_count) in POOL_STATES {
                let mut game = game_about_to_read(line, used, text_count);
                oracle_input.extend(&game.text_reader.loaded_text);
                oracle_input.extend(game.text_pool.heap.memory.as_ref().expect("a block"));
                oracle_input.extend(used.to_le_bytes());
                oracle_input.extend(text_count.to_le_bytes());
                oracle_input.extend(row.to_le_bytes());

                load_terrain(&mut game, row);

                for facts in &game.terrain_facts {
                    ported_results.extend(facts.0);
                }
                ported_results.extend(game.text_pool.heap.memory.as_ref().expect("a block"));
                ported_results.extend(game.text_pool.heap.used.to_le_bytes());
                ported_results.extend(game.text_pool.count.to_le_bytes());
                let reader = &game.text_reader;
                ported_results.extend((reader.read_position as i16).to_le_bytes());
                ported_results.extend((reader.line_cursor as i16).to_le_bytes());
                ported_results.extend(reader.line);
                ported_results.extend(reader.field);
            }
        }
    }
    assert_matches_original("load_terrain", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "load_terrain")]
fn load_terrain_refuses_a_kind_of_terrain_outside_the_table() {
    let mut game = game_about_to_read(b"Nowhere,1", 0, 0);
    load_terrain(&mut game, TERRAIN_FACTS_COUNT as i16);
}

/// These match `oracle/groups/game_data.c`.
const DATA_FILE_BYTES: usize = 16384;
const LOAD_DATA_PATTERN_SALT: usize = 307;

/// The texts of a data file by name, served as the system serves resources: a text found
/// is the resource of its number, counted from one, and is held in place at that number.
struct DataFile {
    texts: Vec<(Vec<u8>, Vec<u8>)>,
}

impl DataFile {
    fn text_numbered(&self, number: u32) -> &[u8] {
        &self.texts[number as usize - 1].1
    }

    /// The file as the oracle's `serve_named_texts` takes it.
    fn as_oracle_input(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (name, text) in &self.texts {
            bytes.extend(name);
            bytes.push(0);
            bytes.extend(text);
            bytes.push(0);
        }
        bytes.push(0);
        assert!(
            bytes.len() <= DATA_FILE_BYTES,
            "a data file of {} bytes",
            bytes.len()
        );
        bytes.resize(DATA_FILE_BYTES, 0);
        bytes
    }
}

impl Resources for DataFile {
    fn resource(&mut self, _kind: &ResourceKind, _number: i16) -> ResourceRef {
        unreachable!("load_data finds its texts by name")
    }

    fn named_resource(&mut self, _kind: &ResourceKind, name: &mut [u8]) -> ResourceRef {
        let name_length = name
            .iter()
            .position(|letter| *letter == 0)
            .unwrap_or(name.len());
        let wanted = &name[..name_length];
        self.texts
            .iter()
            .position(|(text_name, _)| text_name == wanted)
            .map_or(ResourceRef::NONE, |index| ResourceRef(index as u32 + 1))
    }

    fn lock_resource(&mut self, resource: ResourceRef) -> FarPointer {
        FarPointer(resource.0)
    }

    fn unlock_resource(&mut self, _resource: ResourceRef) {}

    fn release_resource(&mut self, _resource: ResourceRef) {}

    fn resource_size(&mut self, resource: ResourceRef) -> u32 {
        self.text_numbered(resource.0).len() as u32
    }

    fn copy_resource_bytes(&mut self, place: FarPointer, into: &mut [u8]) {
        let text = self.text_numbered(place.0);
        into.copy_from_slice(&text[..into.len()]);
    }

    fn open_resource_file(&mut self, _name: &[u8]) -> i16 {
        panic!("no routine checked here opens a file of resources")
    }

    fn close_resource_file(&mut self, _file: i16) {
        panic!("no routine checked here closes a file of resources")
    }
}

/// Numbers in each base the reader takes, past a byte, below nought and at the ends of 16
/// bits.
const NUMBERS: [&str; 16] = [
    "0", "1", "7", "127", "128", "255", "256", "300", "-1", "-128", "1000", "32767", "-32768",
    "0x1f", "0b101", "0d9",
];

/// Hands out the numbers in turn, from a place that differs from file to file.
struct Numbers {
    next: usize,
}

impl Numbers {
    fn take(&mut self) -> &'static str {
        let number = NUMBERS[self.next % NUMBERS.len()];
        self.next += 1;
        number
    }

    /// Lines named with the prefix and their place, each with `fields` numbers.
    fn numbered_lines(&mut self, prefix: &str, count: usize, fields: usize) -> Vec<String> {
        (0..count)
            .map(|index| self.line(&format!("{prefix}{index}"), fields))
            .collect()
    }

    fn line(&mut self, name: &str, count: usize) -> String {
        let mut line = name.to_string();
        for _ in 0..count {
            line.push(',');
            line.push_str(self.take());
        }
        line
    }
}

/// What makes one data file differ from another.
struct Variant {
    first_number: usize,
    has_colours: bool,
    pedia_count: &'static str,
    pedia_lines: usize,
    long_names: bool,
    /// Whether every kind of goods but food opens below nought, so that every yield of a
    /// terrain is worth less than nothing.
    has_prices_below_nought: bool,
}

fn lines(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|index| format!("{prefix}{index}")).collect()
}

fn data_file(variant: &Variant) -> DataFile {
    let mut numbers = Numbers {
        next: variant.first_number,
    };
    let mut texts: Vec<(&str, Vec<String>)> = Vec::new();

    texts.push(("SEASONS", vec!["Spring".into(), "Autumn,6".into()]));
    for (heading, prefix, count) in [
        ("UNFORESTED", "Plain_", 8),
        ("FORESTED", "Wood ", 8),
        ("OTHER", "Hill", 5),
    ] {
        let terrain = if variant.has_prices_below_nought {
            (0..count)
                .map(|index| format!("{prefix}{index},1,2,3,4,9,8,7,6,5,4,3,2,1"))
                .collect()
        } else {
            numbers.numbered_lines(prefix, count, 13)
        };
        texts.push((heading, terrain));
    }
    texts.push(("OTHER_NAMES", lines("River", 5)));
    texts.push(("RESOURCE", numbers.numbered_lines("Ore", 14, 1)));
    texts.push(("COUNTRY", numbers.numbered_lines("Land", 4, 1)));
    texts.push(("NATIONALITY", lines("Adj ", 4)));
    texts.push(("NATIONABBREV", lines("A", 4)));
    texts.push(("HOMEPORT", lines("Port", 4)));
    let colony_names = if variant.long_names {
        vec![
            "A country named at length, past its room".into(),
            "Short".into(),
            "Exactly twenty-three ch".into(),
            "Last".into(),
        ]
    } else {
        lines("New Land ", 4)
    };
    texts.push(("COLONYNAME", colony_names));
    let leader_names: Vec<String> = if variant.long_names {
        vec![
            "A leader whose name runs on".into(),
            "Short".into(),
            "Exactly twenty-four chrs".into(),
            "Last".into(),
        ]
    } else {
        lines("Leader ", 4)
    };
    texts.push((
        "LEADERNAME2",
        leader_names
            .iter()
            .map(|name| numbers.line(name, 3))
            .collect(),
    ));
    texts.push(("MISSION", lines("Mission", 4)));
    texts.push(("DIFFICULTY", lines("Level", 5)));
    texts.push(("CLASS", numbers.numbered_lines("Class", 8, 1)));
    texts.push(("BUILDING", numbers.numbered_lines("Hall", 42, 5)));
    texts.push(("SCENARIO", numbers.numbered_lines("Start", 1, 8)));
    texts.push((
        "JOB",
        (0..28)
            .map(|index| {
                let expert = format!("Job{index},Expert{index}");
                numbers.line(&expert, 2)
            })
            .collect(),
    ));
    let mut cargo: Vec<String> = (0..16)
        .map(|index| numbers.line(&format!("Goods{index}"), 9))
        .collect();
    if variant.has_prices_below_nought {
        cargo = (0..16)
            .map(|index| format!("Goods{index},-3,-5,1,2,3,4,5,6,7"))
            .collect();
    }
    cargo.extend(lines("Wares", 4));
    texts.push(("CARGO", cargo));
    const FLAG_FIELDS: [&str; 4] = ["0101", "11111111", "", "1x1"];
    texts.push((
        "UNITS",
        (0..23)
            .map(|index| {
                let line = numbers.line(&format!("Unit{index}"), 11);
                format!("{line},{}", FLAG_FIELDS[index % FLAG_FIELDS.len()])
            })
            .collect(),
    ));
    const KEYS: [&str; 5] = ["F", "  b", "    ", "", " xyz"];
    texts.push((
        "ORDERS",
        (0..13)
            .map(|index| format!("Order{index},{}", KEYS[index % KEYS.len()]))
            .collect(),
    ));
    texts.push(("ACTIONS", lines("Act", 10)));
    texts.push(("VALUES", lines("Value", 4)));
    texts.push(("ATTITUDE", lines("Mood", 5)));
    texts.push(("ATTITUDINAL", lines("Moody", 5)));
    texts.push((
        "LEVELS",
        (0..5)
            .map(|index| format!("Level{index},Town{index},Towns{index}"))
            .collect(),
    ));
    texts.push((
        "TRIBES",
        (0..8)
            .map(|index| {
                let words = format!("Tribe{index},Tribal{index},Gold{index}");
                numbers.line(&words, 2)
            })
            .collect(),
    ));
    texts.push(("FOUNDING", lines("Found", 6)));
    texts.push((
        "FATHERS",
        (0..25)
            .map(|index| numbers.line(&format!("Father{index}"), 4))
            .collect(),
    ));
    if variant.has_colours {
        texts.push(("COLORS", vec![numbers.line("", 9)[1..].to_string()]));
    }
    texts.push(("INFO", lines("Info", 4)));
    texts.push(("MISC", lines("m", 221)));
    texts.push(("ROUTE", lines("Route", 9)));
    texts.push(("CMISC", lines("Cm", 3)));
    texts.push(("CTITLE", lines("Title", 10)));
    texts.push(("CMESSAGE", lines("Message", 19)));
    texts.push(("EUROLABEL", lines("Euro", 3)));
    let mut pedia = vec![variant.pedia_count.to_string()];
    pedia.extend(lines("Pedia", variant.pedia_lines));
    texts.push(("MISCELLANEOUS", pedia));

    DataFile {
        texts: texts
            .into_iter()
            .map(|(name, lines)| {
                let mut text = lines.join("\n").into_bytes();
                text.push(b'\n');
                (name.as_bytes().to_vec(), text)
            })
            .collect(),
    }
}

/// One table of the game as the oracle fills and gives it.
enum Table<'game> {
    Bytes(Vec<&'game mut [u8]>),
    Words(&'game mut [i16]),
}

fn records<R, const N: usize>(
    records: &mut [R],
    bytes_of: fn(&mut R) -> &mut [u8; N],
) -> Table<'_> {
    Table::Bytes(
        records
            .iter_mut()
            .map(|record| &mut bytes_of(record)[..])
            .collect(),
    )
}

/// Every table the routine fills, in the order the oracle's `LOADED_TABLES` lists them.
fn tables(game: &mut Game) -> Vec<Table<'_>> {
    let words = &mut game.data_words;
    let data_tables = &mut game.data_tables;
    vec![
        Table::Words(&mut words.seasons),
        records(&mut game.terrain_facts, |facts| &mut facts.0),
        Table::Words(&mut game.feature_words),
        Table::Words(&mut words.resource_names),
        Table::Bytes(vec![&mut data_tables.resource_values]),
        Table::Words(&mut game.nation_names),
        Table::Bytes(vec![&mut game.nation_colours]),
        Table::Words(&mut game.nation_adjectives),
        Table::Words(&mut words.nation_abbreviations),
        Table::Words(&mut words.home_ports),
        records(&mut game.nation_texts, |text| &mut text.0),
        records(&mut game.leader_traits, |traits| &mut traits.0),
        Table::Words(&mut words.missions),
        Table::Words(&mut game.difficulty_words),
        records(&mut data_tables.transport_classes, |class| &mut class.0),
        records(&mut game.buildings, |building| &mut building.0),
        records(&mut game.nations, |nation| &mut nation.0),
        records(&mut game.specialties, |specialty| &mut specialty.0),
        Table::Words(&mut game.goods_name_words),
        records(&mut game.goods_trade, |goods| &mut goods.0),
        records(&mut game.unit_types, |unit_type| &mut unit_type.0),
        Table::Words(&mut words.orders),
        Table::Bytes(vec![&mut data_tables.order_letters]),
        Table::Words(&mut words.actions),
        Table::Words(&mut words.values),
        Table::Words(&mut words.attitudes),
        Table::Words(&mut words.attitudinal),
        records(&mut data_tables.settlement_levels, |level| &mut level.0),
        records(&mut game.tribe_words, |tribe| &mut tribe.0),
        Table::Bytes(vec![&mut data_tables.tribe_colours]),
        Table::Words(&mut game.founding_words),
        records(&mut game.fathers, |father| &mut father.0),
        Table::Bytes(vec![&mut data_tables.colour_table]),
        Table::Words(&mut words.info_labels),
        Table::Words(&mut game.misc_words),
        Table::Words(&mut words.route_labels),
        Table::Words(&mut words.colony_misc),
        Table::Words(&mut words.colony_titles),
        Table::Words(&mut game.colony_message_words),
        Table::Words(&mut words.europe_labels),
        Table::Words(std::slice::from_mut(&mut words.pedia_count)),
        Table::Words(&mut words.pedia),
    ]
}

fn fill_tables(game: &mut Game) {
    for (index, table) in tables(game).into_iter().enumerate() {
        let salt = LOAD_DATA_PATTERN_SALT + index;
        match table {
            Table::Bytes(slices) => {
                let bytes = slices.into_iter().flat_map(|slice| slice.iter_mut());
                for (position, byte) in bytes.enumerate() {
                    *byte = pattern_byte(position, salt);
                }
            }
            Table::Words(words) => {
                for (place, word) in words.iter_mut().enumerate() {
                    let low = pattern_byte(2 * place, salt);
                    let high = pattern_byte(2 * place + 1, salt);
                    *word = i16::from_le_bytes([low, high]);
                }
            }
        }
    }
}

fn tables_as_bytes(game: &mut Game) -> Vec<u8> {
    let mut answer = Vec::new();
    for table in tables(game) {
        match table {
            Table::Bytes(slices) => {
                for slice in slices {
                    answer.extend(slice.iter());
                }
            }
            Table::Words(words) => answer.extend(words.iter().flat_map(|word| word.to_le_bytes())),
        }
    }
    answer
}

fn ported_answer(data_file: &mut DataFile) -> Vec<u8> {
    let mut game = Game::blank();
    fill_tables(&mut game);
    load_data(&mut game, data_file);

    let pool = &game.text_pool;
    let mut answer = pool.heap.used.to_le_bytes().to_vec();
    answer.extend(pool.count.to_le_bytes());
    answer.extend(pool.heap.memory.as_ref().expect("the pool has a block"));
    answer.extend(tables_as_bytes(&mut game));
    answer
}

const VARIANTS: [Variant; 4] = [
    Variant {
        first_number: 0,
        has_colours: true,
        pedia_count: "12",
        pedia_lines: 12,
        long_names: false,
        has_prices_below_nought: false,
    },
    Variant {
        first_number: 5,
        has_colours: false,
        pedia_count: "0",
        pedia_lines: 2,
        long_names: true,
        has_prices_below_nought: false,
    },
    Variant {
        first_number: 11,
        has_colours: true,
        pedia_count: "30",
        pedia_lines: 30,
        long_names: true,
        has_prices_below_nought: false,
    },
    Variant {
        first_number: 3,
        has_colours: true,
        pedia_count: "-3",
        pedia_lines: 1,
        long_names: false,
        has_prices_below_nought: true,
    },
];

/// Filling the game's tables from its data file gives the same tables and the same text
/// pool as the original routine.
///
/// The data files are made up here: every heading the routine reads, with lines that hold
/// each kind of number the reader tells apart. Left out: names of nations and leaders that
/// run past the last nation's text, and more encyclopedia words than there is room for,
/// which the port refuses (see the tests at the end); and headings missing but for the
/// colours, the one heading whose absence the routine looks at.
#[test]
fn load_data_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for variant in &VARIANTS {
        let mut file = data_file(variant);
        oracle_input.extend(file.as_oracle_input());
        ported_results.extend(ported_answer(&mut file));
    }
    assert_matches_original("load_data", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "load_data writes encyclopedia word 30 of 30")]
fn more_encyclopedia_words_than_there_is_room_for_are_refused() {
    let variant = Variant {
        pedia_count: "31",
        pedia_lines: 31,
        ..VARIANTS[0]
    };
    ported_answer(&mut data_file(&variant));
}

#[test]
#[should_panic(expected = "load_data writes byte 208 of a table that holds 208")]
fn a_last_country_name_past_the_nations_texts_is_refused() {
    let mut file = data_file(&VARIANTS[0]);
    let (_, colony_names) = file
        .texts
        .iter_mut()
        .find(|(name, _)| name == b"COLONYNAME")
        .expect("the file has colony names");
    *colony_names = b"One\nTwo\nThree\nA last country named at length, past the table\n".to_vec();
    ported_answer(&mut file);
}
