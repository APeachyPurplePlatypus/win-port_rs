//! Filling the game's tables from the lines of its loaded text file.

use crate::building;
use crate::colonist::{self, SPECIALTY_COUNT};
use crate::colony_facts::BUILDING_COUNT;
use crate::data_words::{
    COLOUR_TABLE_BYTES, ORDER_WORD_COUNT, PEDIA_WORD_CAPACITY, RESOURCE_COUNT,
    SETTLEMENT_LEVEL_COUNT, SETTLEMENT_LEVEL_WORD_OFFSETS, TRANSPORT_CLASS_COUNT,
    TRANSPORT_CLASS_NAME_OFFSET, TRANSPORT_COST_OFFSET,
};
use crate::fathers::{self, FATHER_COUNT};
use crate::game::{Game, GOODS_NAME_WORD_COUNT};
use crate::host::Resources;
use crate::leader;
use crate::market::{self, GOODS_KIND_COUNT};
use crate::nation::{self, NationText, EUROPEAN_NATION_COUNT};
use crate::nation_words;
use crate::record::{field_position, table_byte_mut, write_i16, write_table_i16, Record};
use crate::terrain::{self, TerrainFacts, TERRAIN_FACTS_COUNT};
use crate::text::{strings_init, TERMINATOR};
use crate::text_edit::atol_1008_d87e;
use crate::text_reader::{
    text_get, text_item_binary, text_item_get, text_item_number, text_item_string, text_open,
    text_string,
};
use crate::tribe::TRIBE_COUNT;
use crate::unit_type;

const EUROPEANS: usize = EUROPEAN_NATION_COUNT as usize;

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

/// How many bytes the text pool is made to hold before the data file is read.
const TEXT_POOL_BYTES: u16 = 0x1af4;
const UNFORESTED_ROWS: i16 = 8;
const FORESTED_ROWS: i16 = 8;
/// The rows after the forested ones keep a copy of them that nothing in the file writes.
const FORESTED_COPY_DISTANCE: usize = 8;
const OTHER_TERRAIN_FIRST_ROW: i16 = 0x18;
const OTHER_TERRAIN_ROWS: i16 = 5;
const LOADED_UNIT_TYPE_COUNT: usize = 0x17;
/// Each move a unit type's line gives is worth this many of the thirds the game counts in.
const THIRDS_PER_MOVE: i16 = 3;
/// The goods whose yields a terrain's best value is worked out over: those after food,
/// up to the last the terrain yields.
const VALUED_GOODS: std::ops::Range<usize> = 1..9;
/// The place in the colour table the data file's line does not fill.
const UNLISTED_COLOUR: usize = 6;

/// The original's `load_data`: fills the game's tables from the texts of its data file,
/// heading by heading, each heading's lines in the order the tables keep them, with the
/// names going to the text pool, made anew. Nothing read is checked, and every table's
/// count is fixed but the encyclopedia's, which the file gives.
///
/// Panics, naming the routine, where a name of a nation or its leader runs past the
/// nations' texts, and where the file lists more encyclopedia words than there is room for:
/// the original would write on past them, and the game's own file has not been shown to.
pub fn load_data(game: &mut Game, resources: &mut impl Resources) {
    strings_init(&mut game.text_pool, TEXT_POOL_BYTES);
    load_first_field_words(game, resources, b"SEASONS", |game| {
        &mut game.data_words.seasons
    });
    load_terrain_kinds(game, resources);
    load_first_field_words(game, resources, b"OTHER_NAMES", |game| {
        &mut game.feature_words
    });
    load_resources(game, resources);
    load_countries(game, resources);
    load_line_words(game, resources, b"NATIONALITY", |game| {
        &mut game.nation_adjectives
    });
    load_line_words(game, resources, b"NATIONABBREV", |game| {
        &mut game.data_words.nation_abbreviations
    });
    load_line_words(game, resources, b"HOMEPORT", |game| {
        &mut game.data_words.home_ports
    });
    load_colony_names(game, resources);
    load_leaders(game, resources);
    load_line_words(game, resources, b"MISSION", |game| {
        &mut game.data_words.missions
    });
    load_line_words(game, resources, b"DIFFICULTY", |game| {
        &mut game.difficulty_words
    });
    load_transport_classes(game, resources);
    load_buildings(game, resources);
    load_start_squares(game, resources);
    load_specialties(game, resources);
    load_goods(game, resources);
    note_best_goods_values(game);
    load_unit_types(game, resources);
    load_orders(game, resources);
    load_line_words(game, resources, b"ACTIONS", |game| {
        &mut game.data_words.actions
    });
    load_line_words(game, resources, b"VALUES", |game| {
        &mut game.data_words.values
    });
    load_line_words(game, resources, b"ATTITUDE", |game| {
        &mut game.data_words.attitudes
    });
    load_line_words(game, resources, b"ATTITUDINAL", |game| {
        &mut game.data_words.attitudinal
    });
    load_settlement_levels(game, resources);
    load_tribes(game, resources);
    load_line_words(game, resources, b"FOUNDING", |game| {
        &mut game.founding_words
    });
    load_fathers(game, resources);
    load_colours(game, resources);
    load_line_words(game, resources, b"INFO", |game| {
        &mut game.data_words.info_labels
    });
    load_line_words(game, resources, b"MISC", |game| &mut game.misc_words);
    load_line_words(game, resources, b"ROUTE", |game| {
        &mut game.data_words.route_labels
    });
    load_line_words(game, resources, b"CMISC", |game| {
        &mut game.data_words.colony_misc
    });
    load_line_words(game, resources, b"CTITLE", |game| {
        &mut game.data_words.colony_titles
    });
    load_line_words(game, resources, b"CMESSAGE", |game| {
        &mut game.colony_message_words
    });
    load_line_words(game, resources, b"EUROLABEL", |game| {
        &mut game.data_words.europe_labels
    });
    load_pedia_words(game, resources);
}

const ROUTINE: &str = "load_data";

fn open_heading(game: &mut Game, resources: &mut impl Resources, heading: &[u8]) -> i16 {
    text_open(&mut game.text_reader, resources, Some(heading))
}

fn next_line(game: &mut Game) {
    text_get(&mut game.text_reader);
}

fn next_word(game: &mut Game) -> i16 {
    text_item_string(&mut game.text_reader, &mut game.text_pool)
}

fn next_number(game: &mut Game) -> i16 {
    text_item_number(&mut game.text_reader)
}

/// The next number, of which the low eight bits are kept.
fn next_byte(game: &mut Game) -> u8 {
    next_number(game) as u8
}

/// Stores each of the heading's lines whole as a word.
fn load_line_words<const N: usize>(
    game: &mut Game,
    resources: &mut impl Resources,
    heading: &[u8],
    words_of: fn(&mut Game) -> &mut [i16; N],
) {
    open_heading(game, resources, heading);
    for index in 0..N {
        let word = text_string(&mut game.text_reader, &mut game.text_pool);
        words_of(game)[index] = word;
    }
}

/// Stores the first field of each of the heading's lines as a word.
fn load_first_field_words<const N: usize>(
    game: &mut Game,
    resources: &mut impl Resources,
    heading: &[u8],
    words_of: fn(&mut Game) -> &mut [i16; N],
) {
    open_heading(game, resources, heading);
    for index in 0..N {
        next_line(game);
        let word = next_word(game);
        words_of(game)[index] = word;
    }
}

fn load_terrain_kinds(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"UNFORESTED");
    for row in 0..UNFORESTED_ROWS {
        load_terrain(game, row);
    }
    open_heading(game, resources, b"FORESTED");
    for index in 0..FORESTED_ROWS {
        let row = UNFORESTED_ROWS + index;
        load_terrain(game, row);
        let forested = game.terrain_facts[row as usize];
        game.terrain_facts[row as usize + FORESTED_COPY_DISTANCE] = forested;
    }
    open_heading(game, resources, b"OTHER");
    for index in 0..OTHER_TERRAIN_ROWS {
        load_terrain(game, OTHER_TERRAIN_FIRST_ROW + index);
    }
}

fn load_resources(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"RESOURCE");
    for resource in 0..RESOURCE_COUNT {
        next_line(game);
        game.data_words.resource_names[resource] = next_word(game);
        game.data_tables.resource_values[resource] = next_byte(game);
    }
}

fn load_countries(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"COUNTRY");
    for nation in 0..EUROPEANS {
        next_line(game);
        game.nation_names[nation] = next_word(game);
        game.nation_colours[nation] = next_byte(game);
    }
}

fn load_colony_names(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"COLONYNAME");
    for nation in 0..EUROPEANS {
        let country = text_get(&mut game.text_reader);
        let start = field_position::<NationText>(nation as i16, nation::COUNTRY_OFFSET);
        copy_text_into_table(&mut game.nation_texts, start, country);
    }
}

fn load_leaders(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"LEADERNAME2");
    for nation in 0..EUROPEANS {
        next_line(game);
        let leader = text_item_get(&mut game.text_reader);
        let start = field_position::<NationText>(nation as i16, nation::LEADER_NAME_OFFSET);
        copy_text_into_table(&mut game.nation_texts, start, leader);
        for offset in leader::LOADED_TRAIT_OFFSETS {
            game.leader_traits[nation].0[offset] = next_byte(game);
        }
    }
}

/// Copies a text and its terminator into a table from a byte position on, as far as the
/// text runs.
fn copy_text_into_table<R: Record + AsMut<[u8]>>(table: &mut [R], start: i32, text: &[u8]) {
    for (position, byte) in (start..).zip(text.iter().chain([&TERMINATOR])) {
        *table_byte_mut(table, position, ROUTINE) = *byte;
    }
}

fn load_transport_classes(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"CLASS");
    for class in 0..TRANSPORT_CLASS_COUNT {
        next_line(game);
        let name = next_word(game);
        let cost = next_number(game);
        let record = &mut game.data_tables.transport_classes[class].0;
        write_i16(record, TRANSPORT_CLASS_NAME_OFFSET, name);
        write_i16(record, TRANSPORT_COST_OFFSET, cost);
    }
}

fn load_buildings(game: &mut Game, resources: &mut impl Resources) {
    const BYTE_FIELD_OFFSETS: [usize; 4] = [
        building::TOOLS_OFFSET,
        building::KIND_OFFSET,
        building::LEAST_POPULATION_OFFSET,
        building::UPKEEP_OFFSET,
    ];

    open_heading(game, resources, b"BUILDING");
    for building in 0..BUILDING_COUNT as usize {
        next_line(game);
        let name = next_word(game);
        let hammers = next_number(game);
        write_i16(&mut game.buildings[building].0, building::NAME_OFFSET, name);
        write_i16(
            &mut game.buildings[building].0,
            building::HAMMERS_OFFSET,
            hammers,
        );
        for offset in BYTE_FIELD_OFFSETS {
            game.buildings[building].0[offset] = next_byte(game);
        }
    }
}

fn load_start_squares(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"SCENARIO");
    next_line(game);
    text_item_get(&mut game.text_reader);
    for nation in 0..EUROPEANS {
        game.nations[nation].0[nation::START_COLUMN_OFFSET] = next_byte(game);
        game.nations[nation].0[nation::START_ROW_OFFSET] = next_byte(game);
    }
}

fn load_specialties(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"JOB");
    for specialty in 0..SPECIALTY_COUNT {
        next_line(game);
        let name = next_word(game);
        let expert_name = next_word(game);
        let school = i16::from(next_byte(game));
        let price = next_number(game);
        let record = &mut game.specialties[specialty].0;
        write_i16(record, colonist::NAME_OFFSET, name);
        write_i16(record, colonist::EXPERT_NAME_OFFSET, expert_name);
        write_i16(record, colonist::SCHOOL_OFFSET, school);
        write_i16(record, colonist::PRICE_OFFSET, price);
    }
}

fn load_goods(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"CARGO");
    for goods in 0..GOODS_NAME_WORD_COUNT {
        next_line(game);
        game.goods_name_words[goods] = next_word(game);
        if goods >= GOODS_KIND_COUNT {
            continue;
        }
        for offset in market::LOADED_TRADE_OFFSETS {
            game.goods_trade[goods].0[offset] = next_byte(game);
        }
    }
}

/// Notes for each kind of terrain the most any one of its yields is worth at the start of
/// the game: the yield times the goods' starting price.
fn note_best_goods_values(game: &mut Game) {
    for row in 0..TERRAIN_FACTS_COUNT {
        let best = VALUED_GOODS
            .map(|goods| {
                let starting_price_high =
                    i16::from(game.goods_trade[goods].0[market::STARTING_PRICE_HIGH_OFFSET] as i8);
                let terrain_yield =
                    i16::from(game.terrain_facts[row].0[terrain::YIELDS_OFFSET + goods]);
                starting_price_high * terrain_yield
            })
            .fold(0, i16::max);
        game.terrain_facts[row].0[terrain::BEST_GOODS_VALUE_OFFSET] = best as u8;
    }
}

fn load_unit_types(game: &mut Game, resources: &mut impl Resources) {
    const BYTE_FIELD_OFFSETS: [usize; 8] = [
        unit_type::ATTACK_OFFSET,
        unit_type::DEFENCE_OFFSET,
        unit_type::HOLDS_OFFSET,
        unit_type::SIZE_OFFSET,
        unit_type::HAMMERS_OFFSET,
        unit_type::TOOLS_OFFSET,
        unit_type::GUNS_OFFSET,
        unit_type::HULL_OFFSET,
    ];

    open_heading(game, resources, b"UNITS");
    for unit_type in 0..LOADED_UNIT_TYPE_COUNT {
        next_line(game);
        let name = next_word(game);
        write_i16(
            &mut game.unit_types[unit_type].0,
            unit_type::NAME_OFFSET,
            name,
        );
        game.unit_types[unit_type].0[unit_type::ICON_OFFSET] = next_byte(game);
        let moves = i16::from(next_byte(game)) * THIRDS_PER_MOVE;
        game.unit_types[unit_type].0[unit_type::MOVES_OFFSET] = moves as u8;
        for offset in BYTE_FIELD_OFFSETS {
            game.unit_types[unit_type].0[offset] = next_byte(game);
        }
        game.unit_types[unit_type].0[unit_type::FLAGS_OFFSET] =
            text_item_binary(&mut game.text_reader);
    }
}

fn load_orders(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"ORDERS");
    for order in 0..ORDER_WORD_COUNT {
        next_line(game);
        game.data_words.orders[order] = next_word(game);
        // The original skips the spaces the key starts with, but the field reader has
        // already taken them off.
        let key = text_item_get(&mut game.text_reader);
        game.data_tables.order_letters[order] = key.first().copied().unwrap_or(TERMINATOR);
    }
}

fn load_settlement_levels(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"LEVELS");
    for level in 0..SETTLEMENT_LEVEL_COUNT {
        next_line(game);
        for offset in SETTLEMENT_LEVEL_WORD_OFFSETS {
            let word = next_word(game);
            write_i16(
                &mut game.data_tables.settlement_levels[level].0,
                offset,
                word,
            );
        }
    }
}

fn load_tribes(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"TRIBES");
    for tribe in 0..TRIBE_COUNT {
        next_line(game);
        for offset in nation_words::TRIBE_WORD_OFFSETS {
            let word = next_word(game);
            write_i16(&mut game.tribe_words[tribe].0, offset, word);
        }
        next_number(game);
        game.data_tables.tribe_colours[tribe] = next_byte(game);
    }
}

fn load_fathers(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"FATHERS");
    for father in 0..FATHER_COUNT {
        next_line(game);
        let name = next_word(game);
        write_i16(&mut game.fathers[father].0, fathers::NAME_OFFSET, name);
        game.fathers[father].0[fathers::CATEGORY_OFFSET] = next_byte(game);
        for century in 0..fathers::CENTURY_COUNT {
            game.fathers[father].0[fathers::WEIGHTS_OFFSET + century] = next_byte(game);
        }
    }
}

/// The original reads the colours only where their heading opens, but opening a heading
/// always reports success: without the heading the line is read from the text loaded before.
fn load_colours(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"COLORS");
    next_line(game);
    for place in (0..COLOUR_TABLE_BYTES).filter(|place| *place != UNLISTED_COLOUR) {
        game.data_tables.colour_table[place] = next_byte(game);
    }
}

fn load_pedia_words(game: &mut Game, resources: &mut impl Resources) {
    open_heading(game, resources, b"MISCELLANEOUS");
    next_line(game);
    let count = atol_1008_d87e(&game.text_reader.line) as i16;
    game.data_words.pedia_count = count;
    for index in 0..count.max(0) as usize {
        assert!(
            index < PEDIA_WORD_CAPACITY,
            "{ROUTINE} writes encyclopedia word {index} of {PEDIA_WORD_CAPACITY}"
        );
        game.data_words.pedia[index] = text_string(&mut game.text_reader, &mut game.text_pool);
    }
}
