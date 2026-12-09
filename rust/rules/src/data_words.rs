//! The words and small tables the game's data file lists that no other part of the game
//! keeps: the names of seasons, orders, attitudes and the like, and the tables of a few
//! bytes each beside them.
//!
//! A word is the number of a stored text, as `text::strings` takes it.

use crate::nation::EUROPEAN_NATION_COUNT;
use crate::record::Record;
use crate::tribe::TRIBE_COUNT;

const EUROPEANS: usize = EUROPEAN_NATION_COUNT as usize;

pub const SEASON_COUNT: usize = 2;
pub const RESOURCE_COUNT: usize = 14;
pub const ORDER_WORD_COUNT: usize = 13;
pub const ACTION_COUNT: usize = 10;
pub const VALUE_WORD_COUNT: usize = 4;
pub const ATTITUDE_COUNT: usize = 5;
pub const INFO_LABEL_COUNT: usize = 4;
pub const ROUTE_LABEL_COUNT: usize = 9;
pub const COLONY_MISC_WORD_COUNT: usize = 3;
pub const COLONY_TITLE_COUNT: usize = 10;
pub const EUROPE_LABEL_COUNT: usize = 3;
/// How many encyclopedia words there is room for.
pub const PEDIA_WORD_CAPACITY: usize = 30;
pub const TRANSPORT_CLASS_COUNT: usize = 8;
pub const SETTLEMENT_LEVEL_COUNT: usize = 5;
pub const COLOUR_TABLE_BYTES: usize = 10;

/// The words the data file lists under headings of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataWords {
    pub seasons: [i16; SEASON_COUNT],
    /// The name of each kind of special resource on the map.
    pub resource_names: [i16; RESOURCE_COUNT],
    pub nation_abbreviations: [i16; EUROPEANS],
    /// The name of each power's home port.
    pub home_ports: [i16; EUROPEANS],
    /// The name each power gives its missions.
    pub missions: [i16; EUROPEANS],
    pub orders: [i16; ORDER_WORD_COUNT],
    pub actions: [i16; ACTION_COUNT],
    pub values: [i16; VALUE_WORD_COUNT],
    /// A tribe's attitude as a noun.
    pub attitudes: [i16; ATTITUDE_COUNT],
    /// A tribe's attitude as an adjective.
    pub attitudinal: [i16; ATTITUDE_COUNT],
    pub info_labels: [i16; INFO_LABEL_COUNT],
    pub route_labels: [i16; ROUTE_LABEL_COUNT],
    pub colony_misc: [i16; COLONY_MISC_WORD_COUNT],
    pub colony_titles: [i16; COLONY_TITLE_COUNT],
    pub europe_labels: [i16; EUROPE_LABEL_COUNT],
    /// How many encyclopedia words the data file lists.
    pub pedia_count: i16,
    pub pedia: [i16; PEDIA_WORD_CAPACITY],
}

impl DataWords {
    pub const BLANK: DataWords = DataWords {
        seasons: [0; SEASON_COUNT],
        resource_names: [0; RESOURCE_COUNT],
        nation_abbreviations: [0; EUROPEANS],
        home_ports: [0; EUROPEANS],
        missions: [0; EUROPEANS],
        orders: [0; ORDER_WORD_COUNT],
        actions: [0; ACTION_COUNT],
        values: [0; VALUE_WORD_COUNT],
        attitudes: [0; ATTITUDE_COUNT],
        attitudinal: [0; ATTITUDE_COUNT],
        info_labels: [0; INFO_LABEL_COUNT],
        route_labels: [0; ROUTE_LABEL_COUNT],
        colony_misc: [0; COLONY_MISC_WORD_COUNT],
        colony_titles: [0; COLONY_TITLE_COUNT],
        europe_labels: [0; EUROPE_LABEL_COUNT],
        pedia_count: 0,
        pedia: [0; PEDIA_WORD_CAPACITY],
    };
}

pub const TRANSPORT_CLASS_RECORD_BYTES: usize = 4;
pub const TRANSPORT_CLASS_NAME_OFFSET: usize = 0;
pub const TRANSPORT_COST_OFFSET: usize = 2;

/// A class of goods: its name and what carrying it costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransportClass(pub [u8; TRANSPORT_CLASS_RECORD_BYTES]);

impl Record for TransportClass {
    const BYTE_COUNT: usize = TRANSPORT_CLASS_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

pub const SETTLEMENT_LEVEL_RECORD_BYTES: usize = 6;
/// Where the level's name, the word for one of its settlements and the word for several
/// are, in that order.
pub const SETTLEMENT_LEVEL_WORD_OFFSETS: [usize; 3] = [0, 2, 4];

/// The words for a tribe's level of civilisation: its name, and the words for one of its
/// settlements and for several.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettlementLevel(pub [u8; SETTLEMENT_LEVEL_RECORD_BYTES]);

impl Record for SettlementLevel {
    const BYTE_COUNT: usize = SETTLEMENT_LEVEL_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// The small tables of numbers the data file lists beside the words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTables {
    /// What each kind of special resource is worth.
    pub resource_values: [u8; RESOURCE_COUNT],
    /// The key that gives each order.
    pub order_letters: [u8; ORDER_WORD_COUNT],
    pub tribe_colours: [u8; TRIBE_COUNT],
    /// The colours the reports draw their texts in.
    pub colour_table: [u8; COLOUR_TABLE_BYTES],
    pub transport_classes: [TransportClass; TRANSPORT_CLASS_COUNT],
    pub settlement_levels: [SettlementLevel; SETTLEMENT_LEVEL_COUNT],
}

impl DataTables {
    pub const BLANK: DataTables = DataTables {
        resource_values: [0; RESOURCE_COUNT],
        order_letters: [0; ORDER_WORD_COUNT],
        tribe_colours: [0; TRIBE_COUNT],
        colour_table: [0; COLOUR_TABLE_BYTES],
        transport_classes: [TransportClass([0; TRANSPORT_CLASS_RECORD_BYTES]);
            TRANSPORT_CLASS_COUNT],
        settlement_levels: [SettlementLevel([0; SETTLEMENT_LEVEL_RECORD_BYTES]);
            SETTLEMENT_LEVEL_COUNT],
    };
}
