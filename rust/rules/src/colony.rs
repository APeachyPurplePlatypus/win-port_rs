//! One colony record and the table of colonies.

use crate::record::{read_i32, Record};

pub const COLONY_RECORD_BYTES: usize = 202;
pub const COLONY_TABLE_CAPACITY: usize = 48;

const NATION_OFFSET: usize = 26;
const POPULATION_OFFSET: usize = 31;
/// Four bits per colonist, two colonists to a byte, the even-numbered one in the low bits.
pub const TEACHING_PROGRESS_OFFSET: usize = 96;
/// One bit per building the colony has, numbered from the low bit of the first byte.
pub const BUILDING_BITS_OFFSET: usize = 132;
const WAREHOUSE_LEVEL_OFFSET: usize = 149;
const BELLS_OFFSET: usize = 194;
const BELLS_NEEDED_OFFSET: usize = 198;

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

    /// The liberty bells the colony has gathered.
    pub fn bells(&self) -> i32 {
        read_i32(&self.0, BELLS_OFFSET)
    }

    /// The figure the gathered bells are measured against.
    pub fn bells_needed(&self) -> i32 {
        read_i32(&self.0, BELLS_NEEDED_OFFSET)
    }
}

pub type ColonyTable = [Colony; COLONY_TABLE_CAPACITY];
