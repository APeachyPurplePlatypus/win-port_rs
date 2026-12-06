//! The building table: what every building of one kind has in common.
//!
//! The game fills the table from its own files when it starts, so it holds no values here.

use crate::colony_facts::BUILDING_COUNT;
use crate::record::Record;

pub const BUILDING_RECORD_BYTES: usize = 12;

/// The number of the stored text that names the building.
pub const NAME_OFFSET: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Building(pub [u8; BUILDING_RECORD_BYTES]);

impl Record for Building {
    const BYTE_COUNT: usize = BUILDING_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Building {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Building {
    pub const BLANK: Building = Building([0; BUILDING_RECORD_BYTES]);
}

pub type BuildingTable = [Building; BUILDING_COUNT as usize];
