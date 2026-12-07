//! What the game's files say about each kind of building.

use crate::colony_facts::BUILDING_COUNT;
use crate::record::Record;

pub const BUILDING_RECORD_BYTES: usize = 12;

/// The number of the stored text that names the building.
pub const NAME_OFFSET: usize = 0;
/// A signed byte: another building that must stand first.
pub const PREREQUISITE_OFFSET: usize = 2;
/// A signed byte: the building this one is built up from, negative for a first building.
pub const LESSER_BUILDING_OFFSET: usize = 3;
/// The building this one is built up into, as a signed byte; negative for the last of a line.
pub const GREATER_BUILDING_OFFSET: usize = 4;
pub const KIND_OFFSET: usize = 5;
/// A signed byte: the line of buildings a building belongs to.
pub const FAMILY_OFFSET: usize = 6;
/// A signed byte: the tools the building costs, in tens.
pub const TOOLS_OFFSET: usize = 7;
/// A signed byte: the fewest people a colony must have to build it.
pub const LEAST_POPULATION_OFFSET: usize = 8;
/// A signed byte: what the building costs to keep.
pub const UPKEEP_OFFSET: usize = 9;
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
