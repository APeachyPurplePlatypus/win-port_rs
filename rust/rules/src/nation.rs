//! The four European powers: their records, who plays them, and which founding fathers they have.

use crate::record::{field_position, table_byte, table_byte_mut, table_text, Record};

/// Nations numbered below this are the four European powers; the rest are native tribes.
pub const EUROPEAN_NATION_COUNT: u8 = 4;

pub const NATION_RECORD_BYTES: usize = 316;
pub const NATION_TEXT_RECORD_BYTES: usize = 52;

pub const FLAGS_OFFSET: usize = 0;
/// The flag of a nation that has won its independence.
pub const INDEPENDENT_FLAG: u8 = 0x04;
/// The flag of a nation whose buildings that cost upkeep make half.
pub const HALVES_UPKEPT_BUILDINGS_FLAG: u8 = 0x10;
/// A signed byte: the tax rate in percent.
pub const TAX_OFFSET: usize = 1;
/// Three bytes: the speciality of each colonist waiting on the power's docks.
pub const DOCKS_OFFSET: usize = 2;
/// How many times the crown has granted the power funds, a byte.
pub const GRANTS_TAKEN_OFFSET: usize = 5;
/// How many colonists the power has recruited in Europe, a byte.
pub const RECRUIT_COUNT_OFFSET: usize = 6;
/// Four bytes, a bit for each founding father the nation has.
pub const FATHER_BITS_OFFSET: usize = 7;
/// The liberty bells the nation has toward its next founding father.
pub const BELLS_OFFSET: usize = 12;
/// A 16-bit count the crown's purchases for its expeditionary force add to.
pub const BELLS_TOTAL_OFFSET: usize = 14;
/// The change the crown last made to the nation's tax, 16-bit.
pub const LAST_TAX_CHANGE_OFFSET: usize = 16;
/// The founding father the nation's bells go toward, negative for none.
pub const NEXT_FATHER_OFFSET: usize = 18;
/// How many founding fathers the nation has.
pub const FATHER_COUNT_OFFSET: usize = 20;
/// A 16-bit number no routine reads; it is cleared at the start and at the revolution.
pub const UNUSED_WORD_OFFSET: usize = 22;
/// How many native villages the nation has burned, a byte.
pub const VILLAGES_BURNED_OFFSET: usize = 24;
/// The revolution's support in percent, and the support the player was last told of, a
/// byte each.
pub const SUPPORT_OFFSET: usize = 25;
pub const SHOWN_OFFSET: usize = 26;
/// Two bytes no routine reads; they are cleared at the start.
pub const UNUSED_PAIR_OFFSET: usize = 27;
/// How many artillery the power has bought in Europe, each making the next dearer, 16-bit.
pub const ARTILLERY_OFFSET: usize = 30;
pub const BOYCOTTED_GOODS_OFFSET: usize = 32;
/// The crown's war chest for the power, a 32-bit sum spent on the expeditionary force.
pub const ROYAL_GOLD_OFFSET: usize = 34;
/// A 32-bit sum the colonies' sales and the ships' cargo sold in Europe add to.
pub const NET_TAKE_OFFSET: usize = 38;
pub const GOLD_OFFSET: usize = 42;
/// The crosses a power has toward its next immigrant.
pub const CROSSES_OFFSET: usize = 46;
/// The crosses a power needs for its next immigrant.
pub const CROSSES_NEEDED_OFFSET: usize = 48;
pub const TREATIES_OFFSET: usize = 52;
/// A byte for each European power, counted down a turn at a time.
pub const TIMERS_OFFSET: usize = 64;
pub const FOUNDED_OFFSET: usize = 70;
/// The state of the generator that draws the power's next recruit.
pub const RECRUIT_GENERATOR_OFFSET: usize = 68;
/// A number added to each of the power's draws.
pub const RECRUIT_SHIFT_OFFSET: usize = 69;
/// What a computer power draws on: artillery its colonies have made towards, a byte, and
/// muskets and horses, a byte and 16 bits.
pub const ARTILLERY_CREDIT_OFFSET: usize = 72;
pub const MUSKETS_OFFSET: usize = 73;
pub const HORSES_OFFSET: usize = 74;
/// One signed byte per kind of goods: its price in Europe.
pub const PRICES_OFFSET: usize = 76;
/// One 16-bit number per kind of goods: the trade that has built up towards a change of
/// the goods' price.
pub const PRICE_PRESSURE_OFFSET: usize = 92;
/// One 32-bit number per kind of goods: the gold the nation has made from them.
pub const TRADE_GOLD_OFFSET: usize = 124;
/// One 32-bit number per kind of goods: how much of them the nation has sold, less what it
/// has bought.
pub const TRADE_AMOUNT_OFFSET: usize = 188;
/// A second count kept in step with the first.
pub const SOLD_AMOUNT_OFFSET: usize = 252;
pub const CONTROL_OFFSET: usize = 49;
/// Marks the game sets once each, a bit each, such as the tutorial's.
pub const ONCE_FLAGS_OFFSET: usize = 48;
const COLONY_NAMES_USED_OFFSET: usize = 50;
pub const COUNTRY_OFFSET: usize = 24;
pub const LEADER_NAME_OFFSET: usize = 0;
/// The column and the row of the square the power starts the game at, a byte each.
pub const START_COLUMN_OFFSET: usize = 50;
pub const START_ROW_OFFSET: usize = 51;
const COUNTRY_BYTES: usize = 24;

const BITS_PER_BYTE: i16 = 8;
const BITS_PER_BYTE_SHIFT: u32 = 3;
const BIT_IN_BYTE_MASK: i16 = 7;

/// The numbers a European power keeps: taxes, treasury, founding fathers, treaties.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nation(pub [u8; NATION_RECORD_BYTES]);

impl Record for Nation {
    const BYTE_COUNT: usize = NATION_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Nation {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Nation {
    pub const BLANK: Nation = Nation([0; NATION_RECORD_BYTES]);

    /// The count of turns the record keeps under the original's name `founded`.
    pub fn founded(&self) -> i16 {
        i16::from_le_bytes([self.0[FOUNDED_OFFSET], self.0[FOUNDED_OFFSET + 1]])
    }
}

pub type NationTable = [Nation; EUROPEAN_NATION_COUNT as usize];

/// A European power's names and who plays it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NationText(pub [u8; NATION_TEXT_RECORD_BYTES]);

impl Record for NationText {
    const BYTE_COUNT: usize = NATION_TEXT_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for NationText {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl NationText {
    pub const BLANK: NationText = NationText([0; NATION_TEXT_RECORD_BYTES]);

    /// The name the power gives its land in the New World, in the bytes the record keeps
    /// for it.
    pub fn country(&self) -> &[u8] {
        &self.0[COUNTRY_OFFSET..COUNTRY_OFFSET + COUNTRY_BYTES]
    }

    pub fn control(&self) -> NationControl {
        NationControl(self.0[CONTROL_OFFSET] as i8)
    }

    pub fn set_control(&mut self, control: NationControl) {
        self.0[CONTROL_OFFSET] = control.0 as u8;
    }

    /// How many of the names the game suggests for the power's colonies have been used.
    pub fn colony_names_used(&self) -> i16 {
        i16::from_le_bytes([
            self.0[COLONY_NAMES_USED_OFFSET],
            self.0[COLONY_NAMES_USED_OFFSET + 1],
        ])
    }

    pub fn set_colony_names_used(&mut self, names_used: i16) {
        self.0[COLONY_NAMES_USED_OFFSET..COLONY_NAMES_USED_OFFSET + 2]
            .copy_from_slice(&names_used.to_le_bytes());
    }
}

pub type NationTextTable = [NationText; EUROPEAN_NATION_COUNT as usize];

/// The name of a nation's leader, read as the original copies it: up to the zero byte that
/// ends it, which may lie in the records after the nation's.
///
/// Panics, naming `reader`, where the name runs out of the table.
pub fn leader_name(nation_texts: &NationTextTable, nation: i16, reader: &str) -> Vec<u8> {
    let start = field_position::<NationText>(nation, LEADER_NAME_OFFSET);
    table_text(nation_texts, start, reader)
}

/// The byte the game keeps per European power to say who is playing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NationControl(pub i8);

impl NationControl {
    pub const HUMAN: NationControl = NationControl(0);
    pub const COMPUTER: NationControl = NationControl(1);
    pub const DEFEATED: NationControl = NationControl(2);
}

pub type EuropeanControls = [NationControl; EUROPEAN_NATION_COUNT as usize];

pub fn european_controls(nation_texts: &NationTextTable) -> EuropeanControls {
    nation_texts.map(|nation_text| nation_text.control())
}

pub fn is_played_by_human(nation: u8, controls: &EuropeanControls) -> bool {
    nation < EUROPEAN_NATION_COUNT && controls[nation as usize] == NationControl::HUMAN
}

/// The original's `has_father`: whether a nation has the founding father numbered `father`.
/// A negative number means "no father needed" and is always true; a native nation has none.
pub fn has_father(nations: &NationTable, nation: i16, father: i16) -> bool {
    if father < 0 {
        return true;
    }
    if nation >= i16::from(EUROPEAN_NATION_COUNT) {
        return false;
    }
    let byte_with_the_father = FATHER_BITS_OFFSET as i32 + i32::from(father / BITS_PER_BYTE);
    let position = field_position::<Nation>(nation, 0) + byte_with_the_father;
    let father_bit = 1u8 << (father % BITS_PER_BYTE);
    table_byte(nations, position, "has_father") & father_bit != 0
}

/// Whether a nation is a European power that a person plays.
///
/// Panics, naming `reader`, for a negative nation: the original would read whatever lies
/// before the powers' records, and no routine has been shown to ask for one.
pub fn is_played_by_a_person(nation_texts: &NationTextTable, nation: i16, reader: &str) -> bool {
    if nation >= i16::from(EUROPEAN_NATION_COUNT) {
        return false;
    }
    assert!(
        nation >= 0,
        "{reader} reads the record of nation {nation}, before the first"
    );
    nation_texts[nation as usize].control() == NationControl::HUMAN
}

/// The original's `set_father`: gives a nation a founding father or takes one away. Neither
/// the nation nor the father is checked: a father past the last changes a bit of whatever
/// follows the nation's fathers.
pub fn set_father(nations: &mut NationTable, nation: i16, father: i16, is_given: bool) {
    let byte_with_the_father = i32::from(father >> BITS_PER_BYTE_SHIFT);
    let position = field_position::<Nation>(nation, FATHER_BITS_OFFSET) + byte_with_the_father;
    let father_bit = 1u8 << (father & BIT_IN_BYTE_MASK);
    let father_bits = table_byte_mut(nations, position, "set_father");
    if is_given {
        *father_bits |= father_bit;
    } else {
        *father_bits &= !father_bit;
    }
}

/// The original's `nation_flag_is_clear`: whether a nation lacks the founding father
/// numbered `father`.
pub fn nation_flag_is_clear(nations: &NationTable, nation: i16, father: i16) -> bool {
    !has_father(nations, nation, father)
}

/// A European power's place in the tables that hold one entry for each of the four. A
/// routine that the original lets read past such a table stops here instead.
pub(crate) fn european_power(nation: i16, routine: &str) -> usize {
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "{routine} reads what is kept for nation {nation}, and only the {EUROPEAN_NATION_COUNT} European powers have it"
    );
    nation as usize
}
