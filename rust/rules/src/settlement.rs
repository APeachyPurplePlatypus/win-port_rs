//! One native settlement record and the table of settlements.

pub const SETTLEMENT_RECORD_BYTES: usize = 18;
pub const SETTLEMENT_TABLE_CAPACITY: usize = 84;

const OWNER_OFFSET: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settlement(pub [u8; SETTLEMENT_RECORD_BYTES]);

impl Settlement {
    pub const BLANK: Settlement = Settlement([0; SETTLEMENT_RECORD_BYTES]);

    /// The nation number of the tribe that owns the settlement.
    pub fn owner(&self) -> u8 {
        self.0[OWNER_OFFSET]
    }
}

pub type SettlementTable = [Settlement; SETTLEMENT_TABLE_CAPACITY];
