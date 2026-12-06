//! What a nation is called, and what a colony's construction item is called.
//!
//! A name is the number of a stored text. The tables of those numbers are filled from the
//! game's own files when it starts, so they hold no values here.

use crate::building::{self, Building};
use crate::colony_facts::{get_production_class, ProductionClass};
use crate::game::Game;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::record::{field_position, table_i16, Record};
use crate::text::strings;
use crate::tribe::TRIBE_COUNT;
use crate::unit_type::{self, UnitType};

pub const TEXT_NUMBER_BYTES: usize = 2;

/// The number of a stored text, as an entry of a table of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextNumber(pub [u8; TEXT_NUMBER_BYTES]);

impl Record for TextNumber {
    const BYTE_COUNT: usize = TEXT_NUMBER_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for TextNumber {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl TextNumber {
    pub const BLANK: TextNumber = TextNumber([0; TEXT_NUMBER_BYTES]);
}

/// The text number at `entry` of a table of them. Panics, naming `reader`, for an entry
/// outside the table.
fn text_number(table: &[TextNumber], entry: i16, reader: &str) -> i16 {
    table_i16(table, field_position::<TextNumber>(entry, 0), reader)
}

/// What each European power's people and things are called.
pub type NationAdjectiveTable = [TextNumber; EUROPEAN_NATION_COUNT as usize];

pub const MISC_WORD_COUNT: usize = 221;

/// Words the game uses here and there, by a number fixed in the program.
pub type MiscWordTable = [TextNumber; MISC_WORD_COUNT];

const NOTHING_WORD: i16 = 32;
const REBEL_WORD: i16 = 69;
const TORY_WORD: i16 = 70;
const REBELS_WORD: i16 = 86;
const TORIES_WORD: i16 = 87;

pub const TRIBE_NAME_RECORD_BYTES: usize = 6;

/// The tribe's people as a group.
pub const TRIBE_PLURAL_OFFSET: usize = 0;
/// One of the tribe's people, or something of theirs.
pub const TRIBE_ADJECTIVE_OFFSET: usize = 2;

/// The text numbers of one tribe's names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TribeName(pub [u8; TRIBE_NAME_RECORD_BYTES]);

impl Record for TribeName {
    const BYTE_COUNT: usize = TRIBE_NAME_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for TribeName {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl TribeName {
    pub const BLANK: TribeName = TribeName([0; TRIBE_NAME_RECORD_BYTES]);
}

pub type TribeNameTable = [TribeName; TRIBE_COUNT];

const INDEPENDENCE_DECLARED_FLAG: i16 = 0x0001;

/// The words for the two sides of the war of independence.
struct WarSideWords {
    rebel: i16,
    tory: i16,
}

/// The text number for `nation`: a tribe's from `tribe_field_offset` of its names, a European
/// power's from the adjective table, except that once independence is declared the player's
/// nation and the mother country go by the war's words instead.
///
/// Panics, naming `reader`, when the nation is neither a tribe nor a European power and no
/// war word applies: the original reads beside its tables there.
fn nation_text_number(
    game: &Game,
    nation: i16,
    tribe_field_offset: usize,
    war_side_words: WarSideWords,
    reader: &str,
) -> i16 {
    let first_tribe_nation = i16::from(EUROPEAN_NATION_COUNT);
    if nation >= first_tribe_nation {
        let tribe = nation - first_tribe_nation;
        let position = field_position::<TribeName>(tribe, tribe_field_offset);
        return table_i16(&game.tribe_names, position, reader);
    }
    if game.header.game_flags() & INDEPENDENCE_DECLARED_FLAG != 0 {
        if game.header.player_nation() == nation {
            return text_number(&game.misc_words, war_side_words.rebel, reader);
        }
        if game.header.mother_country() == nation {
            return text_number(&game.misc_words, war_side_words.tory, reader);
        }
    }
    text_number(&game.nation_adjectives, nation, reader)
}

/// The original's `get_name`: the text number of what a nation's people are called as a
/// group. For a European power that is its adjective.
pub fn get_name(game: &Game, nation: i16) -> i16 {
    let war_side_words = WarSideWords {
        rebel: REBELS_WORD,
        tory: TORIES_WORD,
    };
    nation_text_number(
        game,
        nation,
        TRIBE_PLURAL_OFFSET,
        war_side_words,
        "get_name",
    )
}

/// The original's `get_adjective`: the text number of the word for one of a nation's people
/// or something of theirs.
pub fn get_adjective(game: &Game, nation: i16) -> i16 {
    let war_side_words = WarSideWords {
        rebel: REBEL_WORD,
        tory: TORY_WORD,
    };
    nation_text_number(
        game,
        nation,
        TRIBE_ADJECTIVE_OFFSET,
        war_side_words,
        "get_adjective",
    )
}

/// The original's `get_production_name`: the stored text naming a colony's construction
/// item, a building or a unit, or the word for nothing when the item is neither.
pub fn get_production_name(game: &Game, item: i16) -> &[u8] {
    const READER: &str = "get_production_name";

    let production = get_production_class(item);
    let name = match production.class {
        ProductionClass::Building => {
            let position = field_position::<Building>(production.index, building::NAME_OFFSET);
            table_i16(&game.buildings, position, READER)
        }
        ProductionClass::Unit => {
            let position = field_position::<UnitType>(production.index, unit_type::NAME_OFFSET);
            table_i16(&game.unit_types, position, READER)
        }
        ProductionClass::Nothing => text_number(&game.misc_words, NOTHING_WORD, READER),
    };
    strings(&game.text_pool, name)
}
