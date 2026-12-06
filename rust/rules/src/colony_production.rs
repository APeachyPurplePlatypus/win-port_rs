//! What a colony has built and what building costs: which buildings stand, the family a
//! building belongs to, the building a job is worked in, and the price of a construction item.

use crate::building::{Building, BuildingTable, HAMMERS_OFFSET, LEVEL_BELOW_OFFSET, TOOLS_OFFSET};
use crate::colony::{Colony, ColonyTable, BUILDING_BITS_OFFSET};
use crate::colony_facts::{get_production_class, ProductionClass, BUILDING_COUNT};
use crate::game::Game;
use crate::record::{field_position, table_byte, table_i16};
use crate::unit::UnitKind;
use crate::unit_type::{self, unit_type_byte};

const BITS_PER_BYTE_SHIFT: u32 = 3;
const BIT_IN_BYTE_MASK: i16 = 7;

/// The original's `colony_has_building`: zero when a colony lacks a building or the number
/// is negative; otherwise the building's bit as it stands in its byte, 1 to 128. Neither
/// number is checked: a building past the last tests a bit of what follows the buildings in
/// the colony table.
pub fn colony_has_building(colonies: &ColonyTable, colony: i16, building: i16) -> i16 {
    if building < 0 {
        return 0;
    }
    let byte_with_the_building = i32::from(building >> BITS_PER_BYTE_SHIFT);
    let position = field_position::<Colony>(colony, BUILDING_BITS_OFFSET) + byte_with_the_building;
    let building_bit = 1u8 << (building & BIT_IN_BYTE_MASK);
    i16::from(table_byte(colonies, position, "colony_has_building") & building_bit)
}

/// The original's `base_building`: the first building of the family a building belongs to,
/// found by stepping down through the levels below it. A negative number comes straight back.
///
/// The original never returns when the levels below lead round in a circle; this stops,
/// naming the routine.
pub fn base_building(buildings: &BuildingTable, building: i16) -> i16 {
    const READER: &str = "base_building";
    if building < 0 {
        return building;
    }
    let mut family_member = building;
    for _ in 0..=BUILDING_COUNT {
        let position = field_position::<Building>(family_member, LEVEL_BELOW_OFFSET);
        let level_below = i16::from(table_byte(buildings, position, READER) as i8);
        if level_below < 0 {
            return family_member;
        }
        family_member = level_below;
    }
    panic!("{READER} never reaches the first of its family from building {building}");
}

/// How many jobs are worked in a building: the jobs numbered below this.
pub const JOB_WITH_BUILDING_COUNT: i16 = 19;

/// One signed byte per job: the building it is worked in. The values come from the game's
/// own files.
pub type BuildingOfJobTable = [u8; JOB_WITH_BUILDING_COUNT as usize];

const NO_BUILDING: i16 = -1;

/// The original's `building_of_job`: the building a job is worked in, or -1 for a job past
/// those that have one.
pub fn building_of_job(buildings_of_jobs: &BuildingOfJobTable, job: i16) -> i16 {
    if job >= JOB_WITH_BUILDING_COUNT {
        return NO_BUILDING;
    }
    assert!(
        job >= 0,
        "building_of_job reads entry {job} of a table that starts at entry 0"
    );
    i16::from(buildings_of_jobs[job as usize] as i8)
}

/// What a construction item costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProductionCost {
    pub hammers: i16,
    pub tools: i16,
}

const NOTHING_TO_PAY: ProductionCost = ProductionCost {
    hammers: 0,
    tools: 0,
};
const TOOLS_PER_TOOL_UNIT: i16 = 10;
const UNIT_HAMMERS_SHIFT: u32 = 5;
const LOWEST_UNIT_HAMMERS: i16 = 39;
const LOWEST_UNIT_HAMMERS_ABOVE_THAT: i16 = 52;

/// The original's `get_production_cost`: the hammers and tools a construction item costs,
/// nothing for an item that is neither a building nor a unit. The original hands the tools
/// back through a pointer the caller may leave out; here both come back together.
pub fn get_production_cost(game: &Game, item: i16) -> ProductionCost {
    let production = get_production_class(item);
    match production.class {
        ProductionClass::Building => building_cost(&game.buildings, production.index),
        ProductionClass::Unit => unit_cost(game, production.index),
        ProductionClass::Nothing => NOTHING_TO_PAY,
    }
}

fn building_cost(buildings: &BuildingTable, building: i16) -> ProductionCost {
    const READER: &str = "get_production_cost";
    let hammers_position = field_position::<Building>(building, HAMMERS_OFFSET);
    let tools_position = field_position::<Building>(building, TOOLS_OFFSET);
    let tool_units = table_byte(buildings, tools_position, READER) as i8;
    ProductionCost {
        hammers: table_i16(buildings, hammers_position, READER),
        tools: i16::from(tool_units) * TOOLS_PER_TOOL_UNIT,
    }
}

fn unit_cost(game: &Game, unit_kind: i16) -> ProductionCost {
    const READER: &str = "get_production_cost";
    let kind = UnitKind(unit_kind as u8);
    let hammer_units = unit_type_byte(&game.unit_types, kind, unit_type::HAMMERS_OFFSET, READER);
    let tool_units = unit_type_byte(&game.unit_types, kind, unit_type::TOOLS_OFFSET, READER);
    ProductionCost {
        hammers: raised_to_lowest_unit_hammers(i16::from(hammer_units) << UNIT_HAMMERS_SHIFT),
        tools: i16::from(tool_units) * TOOLS_PER_TOOL_UNIT,
    }
}

fn raised_to_lowest_unit_hammers(hammers: i16) -> i16 {
    if hammers < LOWEST_UNIT_HAMMERS {
        LOWEST_UNIT_HAMMERS
    } else if hammers < LOWEST_UNIT_HAMMERS_ABOVE_THAT {
        LOWEST_UNIT_HAMMERS_ABOVE_THAT
    } else {
        hammers
    }
}
