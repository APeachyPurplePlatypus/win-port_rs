//! The building table: what every building of one kind is called, what it costs and which
//! building it improves.
//!
//! The game fills the table from its own files when it starts, so it holds no values here.

use crate::colony_facts::BUILDING_COUNT;
use crate::record::Record;

pub const BUILDING_RECORD_BYTES: usize = 12;

/// The number of the stored text that names the building.
pub const NAME_OFFSET: usize = 0;
/// The building this one improves, as a signed byte; negative for the first of its family.
pub const LEVEL_BELOW_OFFSET: usize = 3;
/// The tools the building costs, in tens, as a signed byte.
pub const TOOLS_OFFSET: usize = 7;
/// The hammers the building costs, as a signed 16-bit number.
pub const HAMMERS_OFFSET: usize = 10;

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
