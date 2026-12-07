//! Facts about a colony and its buildings: storage room, which buildings stand, what a
//! construction item is, and the job each building gives.

use crate::arithmetic::min_int_1018_b329;
use crate::building::{self, Building};
use crate::colony::{self, Colony, BUILDING_BITS_OFFSET};
use crate::current::set_colony;
use crate::game::{Game, SITE_COUNT, SITE_KIND_COUNT};
use crate::nation::has_father;
use crate::record::{field_position, table_byte, table_byte_mut, table_i16};
use crate::text::strings;
use crate::unit_type::{self, UnitType};

/// How many kinds of building a colony can have.
pub const BUILDING_COUNT: i16 = 42;

/// One signed byte per building: the job worked in it. The values come from the game's own
/// files.
pub type JobOfBuildingTable = [u8; BUILDING_COUNT as usize];

/// How many jobs are worked in a building.
pub const BUILDING_JOB_COUNT: i16 = 19;

/// One signed byte per job worked in a building: the first building it is worked in. The
/// values come from the game's own files.
pub type BuildingOfJobTable = [u8; BUILDING_JOB_COUNT as usize];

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

const SIMON_BOLIVAR: i16 = 18;
const BOLIVAR_SUPPORT_BONUS: i16 = 20;
const FULL_SUPPORT_PERCENT: i16 = 100;
const PERCENT_SCALE: i32 = 100;

/// The original's `colony_rebel`: the share of the current colony, in percent, that backs
/// independence. It is the colony's bells against the bells needed for full support, raised
/// when the colony's nation has Simon Bolivar, and never more than 100.
pub fn colony_rebel(game: &Game) -> i16 {
    let colony = &game.colonies[game.current.colony_record];
    let owner_has_bolivar = has_father(&game.nations, i16::from(colony.nation()), SIMON_BOLIVAR);

    let mut support_percent = support_percent_from_bells(colony);
    if owner_has_bolivar {
        support_percent = support_percent.wrapping_add(BOLIVAR_SUPPORT_BONUS);
    }
    min_int_1018_b329(FULL_SUPPORT_PERCENT, support_percent)
}

/// The original works the percentage out in 32 bits and keeps the low 16.
fn support_percent_from_bells(colony: &Colony) -> i16 {
    let bells_for_full_support = colony.bells_for_full_support();
    if bells_for_full_support <= 0 {
        return 0;
    }
    let scaled_bells = colony.bells().wrapping_mul(PERCENT_SCALE);
    (scaled_bells / bells_for_full_support) as i16
}

/// Where the miscellaneous words keep the word for no construction item at all.
const MISC_NOTHING: usize = 32;

/// The original's `get_production_name`: the stored text that names a construction item: the
/// building's name, the unit kind's name, or "Nothing" for an item that is neither.
pub fn get_production_name(game: &Game, item: i16) -> &[u8] {
    const ROUTINE: &str = "get_production_name";

    let production = get_production_class(item);
    let name = match production.class {
        ProductionClass::Building => {
            let position = field_position::<Building>(production.index, building::NAME_OFFSET);
            table_i16(&game.buildings, position, ROUTINE)
        }
        ProductionClass::Unit => {
            let position = field_position::<UnitType>(production.index, unit_type::NAME_OFFSET);
            table_i16(&game.unit_types, position, ROUTINE)
        }
        ProductionClass::Nothing => game.misc_words[MISC_NOTHING],
    };
    strings(&game.text_pool, name)
}

/// The original's `colony_has_building`: the building's bit in a colony's record, so zero
/// when the colony lacks the building and the bit's own value when it has it. A negative
/// building is no building. Neither number is checked further.
pub fn colony_has_building(game: &Game, colony: i16, building: i16) -> i16 {
    if building < 0 {
        return 0;
    }
    let byte_with_the_building = i32::from(building >> BITS_PER_BYTE_SHIFT);
    let position = field_position::<Colony>(colony, BUILDING_BITS_OFFSET) + byte_with_the_building;
    let building_bit = 1u8 << (building & BIT_IN_BYTE_MASK);
    let building_bits = table_byte(&game.colonies, position, "colony_has_building");
    i16::from(building_bits & building_bit)
}

/// What a construction item costs to build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProductionCost {
    pub hammers: i16,
    pub tools: i16,
}

const TOOLS_PER_COST_UNIT: i16 = 10;
const UNIT_HAMMERS_SHIFT: u32 = 5;
const LEAST_UNIT_HAMMERS: i16 = 39;
const NEXT_LEAST_UNIT_HAMMERS: i16 = 52;

/// The original's `get_production_cost`: the hammers and tools a construction item costs;
/// nothing for an item that is neither a building nor a unit. The original hands the tools
/// back through a pointer the caller may leave out; here both come back together.
pub fn get_production_cost(game: &Game, item: i16) -> ProductionCost {
    let production = get_production_class(item);
    match production.class {
        ProductionClass::Building => building_cost(game, production.index),
        ProductionClass::Unit => unit_cost(game, production.index),
        ProductionClass::Nothing => ProductionCost {
            hammers: 0,
            tools: 0,
        },
    }
}

fn building_cost(game: &Game, building_index: i16) -> ProductionCost {
    const ROUTINE: &str = "get_production_cost";

    let hammers_position = field_position::<Building>(building_index, building::HAMMERS_OFFSET);
    let tools_position = field_position::<Building>(building_index, building::TOOLS_OFFSET);
    let tools_in_tens = table_byte(&game.buildings, tools_position, ROUTINE) as i8;
    ProductionCost {
        hammers: table_i16(&game.buildings, hammers_position, ROUTINE),
        tools: i16::from(tools_in_tens) * TOOLS_PER_COST_UNIT,
    }
}

fn unit_cost(game: &Game, unit_kind: i16) -> ProductionCost {
    const ROUTINE: &str = "get_production_cost";

    let hammers_position = field_position::<UnitType>(unit_kind, unit_type::HAMMERS_OFFSET);
    let tools_position = field_position::<UnitType>(unit_kind, unit_type::TOOLS_OFFSET);
    let hammers_in_thirty_twos = table_byte(&game.unit_types, hammers_position, ROUTINE);
    let tools_in_tens = table_byte(&game.unit_types, tools_position, ROUTINE);
    ProductionCost {
        hammers: raised_to_least_unit_hammers(
            i16::from(hammers_in_thirty_twos) << UNIT_HAMMERS_SHIFT,
        ),
        tools: i16::from(tools_in_tens) * TOOLS_PER_COST_UNIT,
    }
}

/// The original raises a cost below 39 to 39 and one from 39 to 51 to 52.
fn raised_to_least_unit_hammers(hammers: i16) -> i16 {
    if hammers < LEAST_UNIT_HAMMERS {
        LEAST_UNIT_HAMMERS
    } else if hammers < NEXT_LEAST_UNIT_HAMMERS {
        NEXT_LEAST_UNIT_HAMMERS
    } else {
        hammers
    }
}

/// The original's `reset_colony`: does nothing. Its body in the 1995 program is empty.
pub fn reset_colony() {}

/// The original's `has_building`: [`colony_has_building`] for the colony number the game
/// was last asked to make current, which is used unchecked even when the game settled on
/// another colony's record.
pub fn has_building(game: &Game, building: i16) -> i16 {
    colony_has_building(game, game.current.colony_requested, building)
}

/// The original's `base_building`: the first building of the line a building belongs to,
/// found by stepping down through the buildings it is built up from. A negative building is
/// handed back unchanged.
pub fn base_building(game: &Game, building: i16) -> i16 {
    if building < 0 {
        return building;
    }
    let mut current_building = building;
    loop {
        let position =
            field_position::<Building>(current_building, building::LESSER_BUILDING_OFFSET);
        let lesser_building = table_byte(&game.buildings, position, "base_building") as i8;
        if lesser_building < 0 {
            return current_building;
        }
        current_building = i16::from(lesser_building);
    }
}

const NO_BUILDING: i16 = -1;

/// The original's `building_of_job`: the first building a job is worked in, -1 for a job
/// worked elsewhere.
///
/// Panics for a negative job: the original would read whatever lies before its table, and
/// no routine has been shown to ask for one.
pub fn building_of_job(buildings_of_jobs: &BuildingOfJobTable, job: i16) -> i16 {
    if job >= BUILDING_JOB_COUNT {
        return NO_BUILDING;
    }
    assert!(
        job >= 0,
        "building_of_job reads entry {job} of a table that holds {BUILDING_JOB_COUNT}"
    );
    i16::from(buildings_of_jobs[job as usize] as i8)
}

/// The building a building is built up into, negative for the last of its line.
fn greater_building(game: &Game, building: i16, reader: &str) -> i16 {
    let position = field_position::<Building>(building, building::GREATER_BUILDING_OFFSET);
    i16::from(table_byte(&game.buildings, position, reader) as i8)
}

/// The original's `job_is_useful`: how many buildings a job has to be done in, counting the
/// first and the one it is built up into: 0, 1 or 2.
pub fn job_is_useful(game: &Game, job: i16) -> i16 {
    if job < 0 {
        return 0;
    }
    let first_building = building_of_job(&game.building_of_job, job);
    if first_building < 0 {
        return 0;
    }
    if greater_building(game, first_building, "job_is_useful") < 0 {
        return 1;
    }
    2
}

/// The original's `building_level`: how many buildings of a line stand in the colony, counted
/// from the given building up through the buildings it is built up into.
pub fn building_level(game: &Game, building: i16) -> i16 {
    let mut standing_count: i16 = 0;
    let mut current_building = building;
    loop {
        if has_building(game, current_building) != 0 {
            standing_count = standing_count.wrapping_add(1);
        }
        current_building = greater_building(game, current_building, "building_level");
        if current_building < 0 {
            return standing_count;
        }
    }
}

/// The original's `best_building`: the last building of a line that stands in the colony,
/// going up from the given building for as long as each one stands; -1 when the given
/// building does not stand.
pub fn best_building(game: &Game, building: i16) -> i16 {
    let mut best_building = NO_BUILDING;
    let mut current_building = building;
    while current_building >= 0 && has_building(game, current_building) != 0 {
        best_building = current_building;
        current_building = greater_building(game, current_building, "best_building");
    }
    best_building
}

/// The original's `colony_building_level`: [`building_level`] for any colony: how many
/// buildings of a line stand in it, counted from the given building up.
pub fn colony_building_level(game: &Game, colony: i16, building: i16) -> i16 {
    let mut standing_count: i16 = 0;
    let mut current_building = building;
    loop {
        if colony_has_building(game, colony, current_building) != 0 {
            standing_count = standing_count.wrapping_add(1);
        }
        current_building = greater_building(game, current_building, "colony_building_level");
        if current_building < 0 {
            return standing_count;
        }
    }
}

const SECOND_TOWN_HALL: i16 = 10;
const MOST_TOWN_HALL_LEVELS_SHOWN: i16 = 2;
const MAP_STATUS_WITHOUT_TOWN_HALL: i16 = 2;

/// The original's `colony_map_status`: a number from 2 to 4 that grows with the town halls
/// the current colony has built past its first.
pub fn colony_map_status(game: &Game) -> i16 {
    let town_hall_levels = building_level(game, SECOND_TOWN_HALL);
    min_int_1018_b329(MOST_TOWN_HALL_LEVELS_SHOWN, town_hall_levels) + MAP_STATUS_WITHOUT_TOWN_HALL
}

/// The original's `can_see`: whether a nation knows of a colony: its own, any colony when
/// the whole map is shown, and one it has seen. Only the low byte of the nation's number
/// is compared with the colony's owner.
pub fn can_see(game: &Game, colony: i16, nation: i16) -> bool {
    const ROUTINE: &str = "can_see";

    let owner_position = field_position::<Colony>(colony, colony::NATION_OFFSET);
    let owner = table_byte(&game.colonies, owner_position, ROUTINE);
    if owner == nation as u8 || game.header.is_whole_map_shown() {
        return true;
    }
    let seen_position =
        field_position::<Colony>(colony, colony::POPULATION_SEEN_OFFSET) + i32::from(nation);
    table_byte(&game.colonies, seen_position, ROUTINE) != 0
}

const FORT: i16 = 1;
const FORTRESS: i16 = 2;
const STOCKADE: i16 = 0;

/// The original's `get_colony_defense`: how many of the stockade, the fort and the fortress
/// the current colony has.
pub fn get_colony_defense(game: &Game) -> i16 {
    let fortifications = [STOCKADE, FORT, FORTRESS];
    let standing = fortifications
        .into_iter()
        .filter(|building| has_building(game, *building) != 0);
    standing.count() as i16
}

const LARGEST_COLONY: i16 = 32;

/// The original's `colony_max_size`: how many colonists the current colony may hold, by the
/// number [`colony_map_status`] gives.
pub fn colony_max_size(game: &Game) -> i16 {
    match colony_map_status(game) {
        1 => 4,
        2 => 8,
        3 => 12,
        _ => LARGEST_COLONY,
    }
}

/// The original's `rebel_level`: the share of a nation's colonists, in percent, that backs
/// independence, over all its colonies. It leaves the last colony current.
pub fn rebel_level(game: &mut Game, nation: i16) -> i16 {
    let mut people: i32 = 0;
    let mut rebel_percent_times_people: i32 = 0;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        if record.nation() != nation as u8 {
            continue;
        }
        let population = i32::from(record.population());
        people = people.wrapping_add(population);
        let rebel_percent = i32::from(colony_rebel(game));
        rebel_percent_times_people =
            rebel_percent_times_people.wrapping_add(rebel_percent.wrapping_mul(population));
    }
    if people == 0 {
        return rebel_percent_times_people as i16;
    }
    rebel_percent_times_people.wrapping_div(people) as i16
}

/// The original's `top_building`: the last building a building can be built up into; the
/// building itself when it cannot be built up.
pub fn top_building(game: &Game, building: i16) -> i16 {
    let mut current_building = building;
    loop {
        let position =
            field_position::<Building>(current_building, building::GREATER_BUILDING_OFFSET);
        let greater_building = table_byte(&game.buildings, position, "top_building") as i8;
        if greater_building < 0 {
            return current_building;
        }
        current_building = i16::from(greater_building);
    }
}

/// The measures of the box a colony's stored food is shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoodBox {
    /// The food that fills the box: ten cells of it.
    pub food_to_fill: i16,
    pub cell: i16,
    /// Thirteen cells less one, held to what the box has room for.
    pub span: i16,
}

/// The original's `food_box_size`: the measures of the box a colony's stored food is shown
/// in, which are the same for every colony.
pub fn food_box_size() -> FoodBox {
    const CELL: i16 = 20;
    const CELLS_OF_FOOD_TO_FILL: i16 = 10;
    const CELLS_SPANNED: i16 = 13;
    const WIDEST_SPAN: i16 = 118;

    FoodBox {
        food_to_fill: CELL * CELLS_OF_FOOD_TO_FILL,
        cell: CELL,
        span: min_int_1018_b329(CELL * CELLS_SPANNED - 1, WIDEST_SPAN),
    }
}

const FIRST_BUILDING: i16 = 0;

/// The original's `set_see`: notes what a nation now knows of a colony: how many people
/// it has, and how far its first line of buildings has been built up.
pub fn set_see(game: &mut Game, colony: i16, nation: i16) {
    const ROUTINE: &str = "set_see";

    let population_position = field_position::<Colony>(colony, colony::POPULATION_OFFSET);
    let population = table_byte(&game.colonies, population_position, ROUTINE);
    let buildings = colony_building_level(game, colony, FIRST_BUILDING) as u8;
    let seen = [
        (colony::POPULATION_SEEN_OFFSET, population),
        (colony::BUILDINGS_SEEN_OFFSET, buildings),
    ];
    for (field_offset, byte) in seen {
        let position = field_position::<Colony>(colony, field_offset) + i32::from(nation);
        *table_byte_mut(&mut game.colonies, position, ROUTINE) = byte;
    }
}

const STATUS_FLAG_CLEARED_BY_BUILD_ME_A: u8 = 0x80;
const BUILD_ME_A_RESULT_BASE: i16 = 0x1f;

/// The original's `build_me_a`: clears the top flag of the current colony's status. Its
/// result is the number it was given plus 31, cut to a signed byte: whatever the 1995
/// program left in the register, which the callers do not use.
pub fn build_me_a(game: &mut Game, number: i16) -> i8 {
    let colony = &mut game.colonies[game.current.colony_record];
    colony.0[colony::STATUS_OFFSET] &= !STATUS_FLAG_CLEARED_BY_BUILD_ME_A;
    number.wrapping_add(BUILD_ME_A_RESULT_BASE) as i8
}

/// The original's `setup_building`: says where a building stands in its line: the building
/// it is built up from, another that must stand first, the building it is built up into
/// and the line itself, whose kind becomes the building's. Only the low byte of each is
/// kept.
pub fn setup_building(
    game: &mut Game,
    building: i16,
    lesser_building: i16,
    prerequisite: i16,
    greater_building: i16,
    family: i16,
) {
    const ROUTINE: &str = "setup_building";

    assert!(
        (0..SITE_KIND_COUNT as i16).contains(&family),
        "{ROUTINE} is given line {family}, and there are {SITE_KIND_COUNT}"
    );
    let places_in_line = [
        (building::LESSER_BUILDING_OFFSET, lesser_building),
        (building::PREREQUISITE_OFFSET, prerequisite),
        (building::GREATER_BUILDING_OFFSET, greater_building),
        (building::FAMILY_OFFSET, family),
    ];
    for (field_offset, value) in places_in_line {
        let position = field_position::<Building>(building, field_offset);
        *table_byte_mut(&mut game.buildings, position, ROUTINE) = value as u8;
    }
    let kind_position = field_position::<Building>(building, building::KIND_OFFSET);
    game.site_kinds[family as usize] = table_byte(&game.buildings, kind_position, ROUTINE);
}

const NO_SITE: i16 = -1;

/// The place on the colony screen where the line a building belongs to is drawn.
fn site_of_line(game: &Game, building: i16, routine: &str) -> i16 {
    let family_position = field_position::<Building>(building, building::FAMILY_OFFSET);
    let family = table_byte(&game.buildings, family_position, routine) as i8;
    assert!(
        (0..SITE_COUNT as i8).contains(&family),
        "{routine} finds building {building} in line {family}, and {SITE_COUNT} have a place"
    );
    i16::from(game.site_slots[family as usize])
}

/// The original's `building_class_if_own`: the place on the colony screen of a building
/// the current colony has, when it is the building drawn there; -1 otherwise.
pub fn building_class_if_own(game: &Game, building: i16) -> i16 {
    const ROUTINE: &str = "building_class_if_own";

    if has_building(game, building) == 0 {
        return NO_SITE;
    }
    let site = site_of_line(game, building, ROUTINE);
    assert!(
        (0..SITE_COUNT as i16).contains(&site),
        "{ROUTINE} looks at place {site}, and there are {SITE_COUNT}"
    );
    if game.site_buildings[site as usize] == building as i8 {
        site
    } else {
        NO_SITE
    }
}

/// The original's `building_class_value`: the place on the colony screen of a building's
/// line, when the current colony has the first building of the line; -1 otherwise.
pub fn building_class_value(game: &Game, building: i16) -> i16 {
    let first_of_line = base_building(game, building);
    if has_building(game, first_of_line) == 0 {
        return NO_SITE;
    }
    site_of_line(game, first_of_line, "building_class_value")
}
