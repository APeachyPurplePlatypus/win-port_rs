//! One colony record and the table of colonies.

use crate::record::{read_i16, read_i32, write_i16, write_i32, Record};

pub const COLONY_RECORD_BYTES: usize = 202;
pub const COLONY_TABLE_CAPACITY: usize = 48;

pub const X_OFFSET: usize = 0;
pub const Y_OFFSET: usize = 1;
/// The colony's name, ended by a zero byte.
pub const NAME_OFFSET: usize = 2;
pub const NATION_OFFSET: usize = 26;
/// Flags computer players keep about the colony.
pub const AI_FLAGS_OFFSET: usize = 27;
/// The flag of a colony with enemy warships other than frigates near.
pub const AI_BESIEGED_FLAG: u8 = 0x01;
/// The flag of a colony with enemy frigates near.
pub const AI_BLOCKADED_FLAG: u8 = 0x02;
/// The flag of a colony whose land the computer has yet to improve.
pub const AI_LAND_UNIMPROVED_FLAG: u8 = 0x80;
pub const STATUS_OFFSET: usize = 28;
/// The status flag of a colony that ships can reach.
const PORT_FLAG: u8 = 0x40;
const TORIES_RISEN_FLAG: u8 = 0x01;
const CONSTRUCTION_DONE_FLAG: u8 = 0x80;
/// Flags the computer's plan for the colony keeps from one turn to the next.
pub const AI_PLAN_FLAGS_OFFSET: usize = 29;
const DEFENDERS_WANTED_AGAINST_THREATS_OFFSET: usize = 30;
pub const POPULATION_OFFSET: usize = 31;
/// One byte per colonist working inside the colony: the job.
pub const JOBS_OFFSET: usize = 32;
/// One byte per colonist working inside the colony: the speciality.
pub const SPECIALTIES_OFFSET: usize = 64;
/// Half a byte per colonist: how far the colonist has got in being taught.
pub const TEACHING_PROGRESS_OFFSET: usize = 96;
/// One signed byte per place of work: the colonist working there, negative for nobody.
pub const WORKPLACES_OFFSET: usize = 112;
pub const WORKPLACE_COUNT: usize = 20;
/// One bit per building the colony has, numbered from the low bit of the first byte.
pub const BUILDING_BITS_OFFSET: usize = 132;
/// Two bytes of bits, one bit for each kind of goods the custom house sells.
pub const CUSTOM_HOUSE_GOODS_OFFSET: usize = 138;
pub const AI_IDLE_TURNS_OFFSET: usize = 140;
const DEFENDERS_WANTED_OFFSET: usize = 142;
const TURNS_SINCE_SHIP_OFFSET: usize = 143;
/// One bit for each kind of goods whose stock changed.
const CHANGED_GOODS_OFFSET: usize = 144;
/// The hammers put into what the colony is building.
pub const HAMMERS_OFFSET: usize = 146;
pub const CONSTRUCTION_ITEM_OFFSET: usize = 148;
const WANTED_GOODS_OFFSET: usize = 141;
pub const WAREHOUSE_LEVEL_OFFSET: usize = 149;
pub const CAPITOL_LEVEL_OFFSET: usize = 150;
/// Hammers the colony got without building them.
pub const BONUS_HAMMERS_OFFSET: usize = 152;
/// One byte per European power, non-zero for a power that has seen the colony.
/// One 16-bit amount per kind of goods.
pub const STOCK_OFFSET: usize = 154;
const GOODS_AMOUNT_BYTES: usize = 2;
pub const POPULATION_SEEN_OFFSET: usize = 186;
/// One byte for each European power: how far it last saw the colony's first line of
/// buildings built up.
pub const BUILDINGS_SEEN_OFFSET: usize = 190;
pub const BELLS_OFFSET: usize = 194;
const BELLS_FOR_FULL_SUPPORT_OFFSET: usize = 198;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colony(pub [u8; COLONY_RECORD_BYTES]);

impl Record for Colony {
    const BYTE_COUNT: usize = COLONY_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Colony {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Colony {
    pub const BLANK: Colony = Colony([0; COLONY_RECORD_BYTES]);

    pub fn x(&self) -> u8 {
        self.0[X_OFFSET]
    }

    pub fn set_x(&mut self, x: u8) {
        self.0[X_OFFSET] = x;
    }

    pub fn y(&self) -> u8 {
        self.0[Y_OFFSET]
    }

    pub fn set_y(&mut self, y: u8) {
        self.0[Y_OFFSET] = y;
    }

    pub fn nation(&self) -> u8 {
        self.0[NATION_OFFSET]
    }

    pub fn set_nation(&mut self, nation: u8) {
        self.0[NATION_OFFSET] = nation;
    }

    /// The colony's flags.
    pub fn ai_flags(&self) -> u8 {
        self.0[AI_FLAGS_OFFSET]
    }

    pub fn set_ai_flags(&mut self, flags: u8) {
        self.0[AI_FLAGS_OFFSET] = flags;
    }

    pub fn status(&self) -> u8 {
        self.0[STATUS_OFFSET]
    }

    pub fn set_status(&mut self, status: u8) {
        self.0[STATUS_OFFSET] = status;
    }

    pub fn ai_plan_flags(&self) -> u8 {
        self.0[AI_PLAN_FLAGS_OFFSET]
    }

    pub fn set_ai_plan_flags(&mut self, flags: u8) {
        self.0[AI_PLAN_FLAGS_OFFSET] = flags;
    }

    /// Whether ships can reach the colony.
    pub fn is_port(&self) -> bool {
        self.0[STATUS_OFFSET] & PORT_FLAG != 0
    }

    /// Notes that ships can reach the colony.
    pub fn mark_as_port(&mut self) {
        self.0[STATUS_OFFSET] |= PORT_FLAG;
    }

    /// Whether the colony's Tories have risen as the crown's soldiers.
    pub fn have_tories_risen(&self) -> bool {
        self.0[STATUS_OFFSET] & TORIES_RISEN_FLAG != 0
    }

    pub fn set_tories_risen(&mut self, have_risen: bool) {
        if have_risen {
            self.0[STATUS_OFFSET] |= TORIES_RISEN_FLAG;
        } else {
            self.0[STATUS_OFFSET] &= !TORIES_RISEN_FLAG;
        }
    }

    /// Notes that the colony finished what it was building this turn.
    pub fn mark_construction_done(&mut self) {
        self.0[STATUS_OFFSET] |= CONSTRUCTION_DONE_FLAG;
    }

    /// How many colonists work inside the colony.
    pub fn population(&self) -> i8 {
        self.0[POPULATION_OFFSET] as i8
    }

    pub fn set_population(&mut self, population: i8) {
        self.0[POPULATION_OFFSET] = population as u8;
    }

    /// What the colony is building, as the byte the record keeps.
    pub fn construction_item(&self) -> u8 {
        self.0[CONSTRUCTION_ITEM_OFFSET]
    }

    pub fn set_construction_item(&mut self, item: u8) {
        self.0[CONSTRUCTION_ITEM_OFFSET] = item;
    }

    /// The hammers put into what the colony is building.
    pub fn set_hammers(&mut self, hammers: i16) {
        write_i16(&mut self.0, HAMMERS_OFFSET, hammers);
    }

    /// Hammers the colony got without building them.
    pub fn bonus_hammers(&self) -> i16 {
        read_i16(&self.0, BONUS_HAMMERS_OFFSET)
    }

    pub fn set_bonus_hammers(&mut self, hammers: i16) {
        write_i16(&mut self.0, BONUS_HAMMERS_OFFSET, hammers);
    }

    pub fn warehouse_level(&self) -> u8 {
        self.0[WAREHOUSE_LEVEL_OFFSET]
    }

    pub fn set_warehouse_level(&mut self, level: u8) {
        self.0[WAREHOUSE_LEVEL_OFFSET] = level;
    }

    pub fn capitol_level(&self) -> u8 {
        self.0[CAPITOL_LEVEL_OFFSET]
    }

    pub fn set_capitol_level(&mut self, level: u8) {
        self.0[CAPITOL_LEVEL_OFFSET] = level;
    }

    /// A count the computer's plan for the colony raises each turn, up to 0x7f.
    pub fn ai_idle_turns(&self) -> i8 {
        self.0[AI_IDLE_TURNS_OFFSET] as i8
    }

    pub fn set_ai_idle_turns(&mut self, turns: i8) {
        self.0[AI_IDLE_TURNS_OFFSET] = turns as u8;
    }

    /// The kind of goods the colony asks ships to bring, negative for none.
    pub fn wanted_goods(&self) -> i8 {
        self.0[WANTED_GOODS_OFFSET] as i8
    }

    pub fn set_wanted_goods(&mut self, goods: i8) {
        self.0[WANTED_GOODS_OFFSET] = goods as u8;
    }

    /// How many more defenders the computer wants in the colony.
    pub fn defenders_wanted(&self) -> i8 {
        self.0[DEFENDERS_WANTED_OFFSET] as i8
    }

    pub fn set_defenders_wanted(&mut self, defenders: i8) {
        self.0[DEFENDERS_WANTED_OFFSET] = defenders as u8;
    }

    /// How many of the wanted defenders are wanted against a threat nearby.
    pub fn defenders_wanted_against_threats(&self) -> u8 {
        self.0[DEFENDERS_WANTED_AGAINST_THREATS_OFFSET]
    }

    pub fn set_defenders_wanted_against_threats(&mut self, defenders: u8) {
        self.0[DEFENDERS_WANTED_AGAINST_THREATS_OFFSET] = defenders;
    }

    pub fn turns_since_ship(&self) -> i8 {
        self.0[TURNS_SINCE_SHIP_OFFSET] as i8
    }

    pub fn set_turns_since_ship(&mut self, turns: i8) {
        self.0[TURNS_SINCE_SHIP_OFFSET] = turns as u8;
    }

    /// One bit for each kind of goods whose stock changed, numbered from the low bit.
    pub fn changed_goods(&self) -> i16 {
        read_i16(&self.0, CHANGED_GOODS_OFFSET)
    }

    /// How much of a kind of goods the colony holds.
    pub fn stock(&self, goods: usize) -> i16 {
        read_i16(&self.0, STOCK_OFFSET + goods * GOODS_AMOUNT_BYTES)
    }

    pub fn set_stock(&mut self, goods: usize, amount: i16) {
        write_i16(
            &mut self.0,
            STOCK_OFFSET + goods * GOODS_AMOUNT_BYTES,
            amount,
        );
    }

    /// The liberty bells the colony has gathered.
    pub fn bells(&self) -> i32 {
        read_i32(&self.0, BELLS_OFFSET)
    }

    pub fn set_bells(&mut self, bells: i32) {
        write_i32(&mut self.0, BELLS_OFFSET, bells);
    }

    /// The bells at which every colonist backs independence.
    pub fn bells_for_full_support(&self) -> i32 {
        read_i32(&self.0, BELLS_FOR_FULL_SUPPORT_OFFSET)
    }

    pub fn set_bells_for_full_support(&mut self, bells: i32) {
        write_i32(&mut self.0, BELLS_FOR_FULL_SUPPORT_OFFSET, bells);
    }
}

pub type ColonyTable = [Colony; COLONY_TABLE_CAPACITY];
