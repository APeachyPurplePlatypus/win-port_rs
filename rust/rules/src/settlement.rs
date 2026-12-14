//! One native settlement record and the table of settlements.

use crate::record::Record;

pub const SETTLEMENT_RECORD_BYTES: usize = 18;
pub const SETTLEMENT_TABLE_CAPACITY: usize = 84;

pub const X_OFFSET: usize = 0;
pub const Y_OFFSET: usize = 1;
pub const OWNER_OFFSET: usize = 2;
pub const FLAGS_OFFSET: usize = 3;
pub const SIZE_OFFSET: usize = 4;
pub const MISSION_OFFSET: usize = 5;
pub const GROWTH_OFFSET: usize = 6;
/// The goods the settlement last refused, sold and bought, a byte each.
pub const REFUSED_GOODS_OFFSET: usize = 7;
pub const SOLD_GOODS_OFFSET: usize = 8;
pub const BOUGHT_GOODS_OFFSET: usize = 9;
/// One signed 16-bit number for each European power: how angry the settlement is with it.
pub const ANGER_OFFSET: usize = 10;
pub const ANGER_ENTRY_BYTES: i32 = 2;
/// The flag of a settlement that has lost one of its units.
const LOST_A_UNIT_FLAG: u8 = 0x01;
/// The flag of a settlement that has taught a colonist its skill.
const TAUGHT_FLAG: u8 = 0x02;
/// The flag of the settlement a tribe's chief lives in.
pub const CAPITAL_FLAG: u8 = 0x04;
/// The flag of a settlement whose chief has spoken with a scout.
const CHIEF_SPOKE_FLAG: u8 = 0x08;
const PAID_TRIBUTE_FLAG: u8 = 0x10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settlement(pub [u8; SETTLEMENT_RECORD_BYTES]);

impl Record for Settlement {
    const BYTE_COUNT: usize = SETTLEMENT_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Settlement {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Settlement {
    pub const BLANK: Settlement = Settlement([0; SETTLEMENT_RECORD_BYTES]);

    pub fn x(&self) -> u8 {
        self.0[X_OFFSET]
    }

    pub fn y(&self) -> u8 {
        self.0[Y_OFFSET]
    }

    pub fn note_lost_unit(&mut self) {
        self.0[FLAGS_OFFSET] |= LOST_A_UNIT_FLAG;
    }

    pub fn size(&self) -> u8 {
        self.0[SIZE_OFFSET]
    }

    pub fn is_capital(&self) -> bool {
        self.0[FLAGS_OFFSET] & CAPITAL_FLAG != 0
    }

    pub fn mark_as_capital(&mut self) {
        self.0[FLAGS_OFFSET] |= CAPITAL_FLAG;
    }

    pub fn has_taught(&self) -> bool {
        self.0[FLAGS_OFFSET] & TAUGHT_FLAG != 0
    }

    pub fn note_taught(&mut self) {
        self.0[FLAGS_OFFSET] |= TAUGHT_FLAG;
    }

    pub fn has_chief_spoken(&self) -> bool {
        self.0[FLAGS_OFFSET] & CHIEF_SPOKE_FLAG != 0
    }

    pub fn note_chief_spoke(&mut self) {
        self.0[FLAGS_OFFSET] |= CHIEF_SPOKE_FLAG;
    }

    pub fn has_paid_tribute(&self) -> bool {
        self.0[FLAGS_OFFSET] & PAID_TRIBUTE_FLAG != 0
    }

    pub fn note_tribute_paid(&mut self) {
        self.0[FLAGS_OFFSET] |= PAID_TRIBUTE_FLAG;
    }

    /// Low four bits: the European power whose missionary lives there, if one does.
    pub fn mission(&self) -> i8 {
        self.0[MISSION_OFFSET] as i8
    }

    pub fn set_mission(&mut self, mission: i8) {
        self.0[MISSION_OFFSET] = mission as u8;
    }

    /// The nation number of the tribe that owns the settlement.
    pub fn owner(&self) -> u8 {
        self.0[OWNER_OFFSET]
    }

    /// The goods the settlement last refused to buy at the price asked, -1 for none, or
    /// -2 when it last refused to haggle over what it sells.
    pub fn refused_goods(&self) -> i8 {
        self.0[REFUSED_GOODS_OFFSET] as i8
    }

    pub fn set_refused_goods(&mut self, goods: i8) {
        self.0[REFUSED_GOODS_OFFSET] = goods as u8;
    }

    /// The goods last sold to the settlement, -1 for none.
    pub fn sold_goods(&self) -> i8 {
        self.0[SOLD_GOODS_OFFSET] as i8
    }

    pub fn set_sold_goods(&mut self, goods: i8) {
        self.0[SOLD_GOODS_OFFSET] = goods as u8;
    }

    /// The goods last bought from the settlement, -1 for none.
    pub fn bought_goods(&self) -> i8 {
        self.0[BOUGHT_GOODS_OFFSET] as i8
    }

    pub fn set_bought_goods(&mut self, goods: i8) {
        self.0[BOUGHT_GOODS_OFFSET] = goods as u8;
    }
}

pub type SettlementTable = [Settlement; SETTLEMENT_TABLE_CAPACITY];
