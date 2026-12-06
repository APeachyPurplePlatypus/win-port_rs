//! One colony record and the table of colonies.

use crate::record::Record;

pub const COLONY_RECORD_BYTES: usize = 202;
pub const COLONY_TABLE_CAPACITY: usize = 48;

const NATION_OFFSET: usize = 26;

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
}

pub type ColonyTable = [Colony; COLONY_TABLE_CAPACITY];
