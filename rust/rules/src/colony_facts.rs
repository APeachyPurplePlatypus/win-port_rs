//! Facts about a colony and its buildings: storage room, which buildings stand, what a
//! construction item is, and the job each building gives.

use crate::colony::{Colony, BUILDING_BITS_OFFSET};
use crate::game::Game;
use crate::record::{field_position, Record};

/// How many kinds of building a colony can have.
pub const BUILDING_COUNT: i16 = 42;

/// One signed byte per building: the job worked in it. The values come from the game's own
/// files.
pub type JobOfBuildingTable = [u8; BUILDING_COUNT as usize];

const STORAGE_WITHOUT_WAREHOUSE: i16 = 100;
const STORAGE_PER_WAREHOUSE_LEVEL: i16 = 100;

/// The original's `get_warehouse`: how much of each goods the current colony can store.
pub fn get_warehouse(game: &Game) -> i16 {
    let warehouse_level = game.colonies[game.current.colony_record].warehouse_level();
    STORAGE_WITHOUT_WAREHOUSE + i16::from(warehouse_level) * STORAGE_PER_WAREHOUSE_LEVEL
}

const BITS_PER_BYTE_SHIFT: u32 = 3;
const BIT_IN_BYTE_MASK: i16 = 7;

/// The original's `set_building`: records that the current colony has a building, or that it
/// has not. The number is not checked: one past the buildings changes a bit of whatever
/// follows them in the colony table, and a negative one a bit of what comes before.
pub fn set_building(game: &mut Game, building: i16, is_built: bool) {
    let byte_with_the_building = i32::from(building >> BITS_PER_BYTE_SHIFT);
    let current_colony = game.current.colony_record as i16;
    let position =
        field_position::<Colony>(current_colony, BUILDING_BITS_OFFSET) + byte_with_the_building;
    let building_bit = 1u8 << (building & BIT_IN_BYTE_MASK);

    let building_bits = table_byte_mut(&mut game.colonies, position, "set_building");
    if is_built {
        *building_bits |= building_bit;
    } else {
        *building_bits &= !building_bit;
    }
}

/// The byte at `byte_position` counted from the start of the table's first record, to write.
///
/// Panics, naming `writer`, when the position is outside the table, as `record::table_byte`
/// does for a read.
fn table_byte_mut<'table, R: Record + AsMut<[u8]>>(
    table: &'table mut [R],
    byte_position: i32,
    writer: &str,
) -> &'table mut u8 {
    let table_byte_count = (table.len() * R::BYTE_COUNT) as i32;
    assert!(
        (0..table_byte_count).contains(&byte_position),
        "{writer} writes byte {byte_position} of a table that holds {table_byte_count}"
    );
    let record_index = byte_position as usize / R::BYTE_COUNT;
    let offset_in_record = byte_position as usize % R::BYTE_COUNT;
    &mut table[record_index].as_mut()[offset_in_record]
}

/// What kind of thing a colony's construction item is, numbered as the original numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductionClass {
    Nothing = 0,
    Building = 1,
    Unit = 2,
}

/// A construction item told apart: its kind, and its number among things of that kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Production {
    pub class: ProductionClass,
    /// A building number, a unit kind, or for an item past the last unit the distance past
    /// the last building.
    pub index: i16,
}

const BUILDABLE_UNIT_KIND_COUNT: i16 = 7;
const FIRST_BUILDABLE_UNIT_KIND: i16 = 11;

/// The original's `get_production_class`: whether a construction item is a building, a unit
/// or neither, and which one. The original hands the index back through a pointer the caller
/// may leave out; here both come back together.
pub fn get_production_class(item: i16) -> Production {
    if item < 0 {
        return Production {
            class: ProductionClass::Nothing,
            index: 0,
        };
    }
    if item < BUILDING_COUNT {
        return Production {
            class: ProductionClass::Building,
            index: item,
        };
    }
    let items_past_the_buildings = item - BUILDING_COUNT;
    if items_past_the_buildings < BUILDABLE_UNIT_KIND_COUNT {
        return Production {
            class: ProductionClass::Unit,
            index: items_past_the_buildings + FIRST_BUILDABLE_UNIT_KIND,
        };
    }
    Production {
        class: ProductionClass::Nothing,
        index: items_past_the_buildings,
    }
}

/// The original's `job_of_building`: the job worked in a building, negative for a building
/// nobody works in.
pub fn job_of_building(jobs_of_buildings: &JobOfBuildingTable, building: i16) -> i16 {
    assert!(
        (0..BUILDING_COUNT).contains(&building),
        "job_of_building reads entry {building} of a table that holds {BUILDING_COUNT}"
    );
    i16::from(jobs_of_buildings[building as usize] as i8)
}
