//! One colony record and the table of colonies.

use crate::record::Record;

pub const COLONY_RECORD_BYTES: usize = 202;
pub const COLONY_TABLE_CAPACITY: usize = 48;

const NATION_OFFSET: usize = 26;
const POPULATION_OFFSET: usize = 31;
/// One bit per building the colony has, numbered from the low bit of the first byte.
pub const BUILDING_BITS_OFFSET: usize = 132;
const WAREHOUSE_LEVEL_OFFSET: usize = 149;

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

    pub fn nation(&self) -> u8 {
        self.0[NATION_OFFSET]
    }

    pub fn population(&self) -> i8 {
        self.0[POPULATION_OFFSET] as i8
    }

    pub fn warehouse_level(&self) -> u8 {
        self.0[WAREHOUSE_LEVEL_OFFSET]
    }
}

pub type ColonyTable = [Colony; COLONY_TABLE_CAPACITY];
