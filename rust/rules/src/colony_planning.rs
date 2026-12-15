//! The computer player's turn of planning for one of its colonies: the garrison it wants,
//! the orders of the colonists on its square, the goods it asks for, the land it improves,
//! who works where, what it builds, and whom it trains or buys.

use crate::allied_landing::{LandingHost, LandingWindows};
use crate::arithmetic::{max_int_1018_b34f, min_int_1018_b329, minimax, xy_dist};
use crate::cash_flow::{
    ask_for_cargo, cargo_free, needs_a_building, stock_of_current_colony, BUILD_NEED_COUNT,
    TALLIED_GOODS_COUNT,
};
use crate::colonist::{
    any_spec, BLACKSMITH, CARPENTER, COLONIST, COLONIST_FROM_DOCKS, CONVERT, CRIMINAL, DISTILLER,
    DRAGOON, FARMER, FUR_TRADER, GUNSMITH, INDENTURED_SERVANT, PREACHER, PRICE_OFFSET,
    SCHOOL_OFFSET, SCOUT, SOLDIER, SPECIALTY_COUNT, SPECIALTY_RECORD_BYTES, STATESMAN,
};
use crate::colony::{self, Colony, CUSTOM_HOUSE_GOODS_OFFSET, WORKPLACES_OFFSET};
use crate::colony_base::compute_colony_parameters;
use crate::colony_connections::try_connect;
use crate::colony_facts::{
    build_me_a, building_level, colony_map_status, colony_max_size, colony_rebel, get_warehouse,
    has_building, top_building,
};
use crate::colony_fields::reached_field_count;
use crate::colony_people::{get_job, get_specialty, job_count, set_specialty, specialty_count};
use crate::colony_production::compute_colony_yield;
use crate::colony_yield::compute_colonist_yield;
use crate::combat_strength::get_combat;
use crate::construction::try_to_build;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::diplomacy::treaty_on;
use crate::europe_trade::traffic_from_europe;
use crate::expansion::build_another_colony;
use crate::field_assignment::preassign_colonist_to_field;
use crate::field_status::colony_field_table;
use crate::game::{Game, COLONY_MAP_SIDE};
use crate::host::TickClock;
use crate::job_choice::{job_available, JobAvailability};
use crate::job_setting::set_job;
use crate::land_claims::colony_indian_table;
use crate::land_taking::pick_up_colonist;
use crate::map::on_map;
use crate::map_planes::{
    feature_get, is_anything, is_city, land_region_at, terrain_at, terrain_is_ocean,
};
use crate::map_searches::top_unit_in_square;
use crate::nation::{self, has_father, is_played_by_a_person, Nation, EUROPEAN_NATION_COUNT};
use crate::nearest::find_close_village;
use crate::pioneer_work::{perform_orders_clear, perform_orders_road};
use crate::random::rand_range;
use crate::record::{field_position, table_byte, table_byte_mut, table_i16, write_table_i32};
use crate::regions::REGION_COUNT;
use crate::resources::resource_at;
use crate::settlement::{Settlement, ANGER_ENTRY_BYTES, ANGER_OFFSET};
use crate::stack_counts::reset_colony_units;
use crate::stack_placing::{make_fake_unit, Square};
use crate::tax_raising::raise_taxes;
use crate::teaching::set_progress;
use crate::terrain::{TerrainFacts, VALUE_OFFSET, WORK_TURNS_OFFSET, YIELDS_OFFSET};
use crate::treasury::check_gold;
use crate::tribe::{pissed, TRIBE_COUNT};
use crate::unit::{Unit, UnitKind};
use crate::unit_chain::next_unit;
use crate::unit_removal::blow_fake_unit;
use crate::unit_table::unit_before_the_table;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET, HOLDS_OFFSET, ICON_OFFSET};

const ROUTINE: &str = "colony_plan";

const LUMBERJACK: i16 = 5;
const FISHERMAN: i16 = 8;
const TEACHER: i16 = 18;
const PIONEER: i16 = 20;
/// The job every colonist is given while the plan decides where each works: a teacher's,
/// which works no field.
const UNPLACED: i16 = TEACHER;
/// The first job done on a field that wants a road; those before it want a plow.
const FIRST_JOB_ON_A_ROAD: i16 = 4;
const JOB_SLOTS: usize = 25;
const JOBS_CHECKED: usize = 19;
const MOST_PEOPLE_PLANNED: usize = 32;
const NOBODY_WORKING: u8 = 0xff;

const FOOD: i16 = 0;
const LUMBER: i16 = 5;
const ORE: i16 = 6;
const HORSES: i16 = 8;
const TRADE_GOODS: i16 = 13;
const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;
const HAMMERS: i16 = 16;
const BELLS: i16 = 18;
/// Hammers, crosses and bells, made in buildings but not carried as cargo.
const FIRST_GOODS_NOT_CARRIED: i16 = 16;
/// A made good's place in the goods' values lies this many places after its input's.
const PLACES_FROM_INPUT_TO_MADE_GOODS: i16 = 8;

const STOCKADE: i16 = 0;
const FORT: i16 = 1;
const FORTRESS: i16 = 2;
const ARMORY: i16 = 3;
const ARSENAL: i16 = 5;
const DOCKS: i16 = 6;
const SHIPYARD: i16 = 8;
const SCHOOLHOUSE: i16 = 12;
const COLLEGE: i16 = 13;
const UNIVERSITY: i16 = 14;
const WAREHOUSE_EXPANSION: i16 = 16;
const STABLES: i16 = 17;
const CUSTOM_HOUSE: i16 = 18;
const PRINTING_PRESS: i16 = 19;
const NEWSPAPER: i16 = 20;
const LUMBER_MILL: i16 = 36;
const CHURCH: i16 = 37;
const CATHEDRAL: i16 = 38;
const BLACKSMITHS_SHOP: i16 = 40;

/// What `build_me_a` is given for each thing the colony orders built.
const ARTILLERY_ORDER: i16 = UnitKind::ARTILLERY.0 as i16;
const GALLEON_ORDER: i16 = UnitKind::GALLEON.0 as i16;
const PRIVATEER_ORDER: i16 = UnitKind::PRIVATEER.0 as i16;
const FRIGATE_ORDER: i16 = UnitKind::FRIGATE.0 as i16;
const WAGON_TRAIN_ORDER: i16 = UnitKind::WAGON_TRAIN.0 as i16;

const OCEAN: i16 = 25;
const SEA_LANE: i16 = 26;
const PLAINS: i16 = 2;
const SWAMP: i16 = 7;
const FIRST_FOREST: i16 = 8;
const ARCTIC: i16 = 24;
/// The open terrain a forest stands on, in the low bits of its number.
const OPEN_TERRAIN_OF_A_FOREST: i16 = 7;

const SETTLEMENT_OR_ROAD: u8 = 0x02 | 0x08;
const PLOWED: u8 = 0x40;

const SPAIN: i16 = 2;
const THOMAS_JEFFERSON: i16 = 15;
const INDEPENDENCE_DECLARED: i16 = 0x0001;

const BESIEGED_OR_BLOCKADED: u8 = colony::AI_BESIEGED_FLAG | colony::AI_BLOCKADED_FLAG;
const OVER_UNIT_LIMIT: u8 = 0x04;
const UNDER_UNIT_LIMIT: u8 = 0x08;
const HAS_ROOM: u8 = 0x10;
const FOREST_WORTH_CLEARING: u8 = 0x20;
const WANTS_SOLDIERS: u8 = 0x40;
const LAND_UNIMPROVED: u8 = colony::AI_LAND_UNIMPROVED_FLAG;
/// The flags kept from one turn's plan to the next.
const FLAGS_KEPT: u8 = BESIEGED_OR_BLOCKADED | OVER_UNIT_LIMIT;
const SMALL_COLONY_STATUS: u8 = 0x10;
const TRADES_WITH_NATIVES_STATUS: u8 = 0x20;
const PORT_STATUS: u8 = 0x40;
/// The plan's own mark of a colony that has nothing it wants to build.
const NOTHING_TO_BUILD: u8 = 0x80;
const NOTHING_BUILT: u8 = 0xff;

const NATIVE_SETTLEMENT_IN_REGION: u8 = 0x01;
const RIVALS_IN_REGION: u8 = 0x02 | 0x04;
const REGION_UNEXPLORED: u8 = 0;
const REGION_SETTLED: u8 = 3;
const REGION_CROWDED: u8 = 4;

const MOST_IDLE_TURNS: i8 = 0x7f;
const TOOLS_FOR_A_JOB: i16 = 20;
const MOST_PEOPLE_IN_A_COLONY: i16 = 0x20;

const THREAT_RADIUS: i16 = 5;
const DISTANCE_WITHOUT_THREAT: i16 = 8;
const DISTANCE_SHIFT: u32 = 3;
const WEAKEST_EUROPEAN_COUNTED_ABOVE: i16 = 1;
const ANGER_OF_A_RESTLESS_TRIBE: i16 = 0x19;
const ANGER_OF_A_HOSTILE_SETTLEMENT: i16 = 0x80;
const THREAT_KEPT_AT_LEAST: i16 = 0x10;
const THREAT_OF_A_SOLDIER_SHIFT: u32 = 3;
const ARMED_FROM_ATTACK: u8 = 2;

const UNITS_WEIGHT_BASE: i16 = 5;
const TURNS_FOR_ONE_UNIT_LESS_SHIFT: u32 = 7;
const UNITS_MORE_IN_UNEXPLORED_LAND: i16 = 2;
const STRONG_IN_REGION: u8 = 2;
const TREATY_OF_PEACE: i16 = 2;
const RICH_FOOD_YIELD: u8 = 3;
const POOR_FOOD_YIELD: u8 = 2;

const HORSES_FOR_A_MOUNT: i16 = 0x34;
const HORSES_FOR_A_SCOUT: i16 = 0x66;
const MUSKETS_FOR_A_SOLDIER: i16 = 0x32;
const PEOPLE_FOR_A_SCOUT: i8 = 10;
const PEOPLE_FOR_A_PIONEER_ABROAD: i8 = 10;
const PIONEER_ABROAD_ROLL: i16 = 3;
const SCORE_OF_THE_SPECIALTY_WANTED: i16 = 4;
const SCORE_OF_AN_EXPERT_KEPT_HOME: i16 = -99;
const SCORE_OF_A_CRIMINAL: i16 = 2;

const MUSKETS_WANTED_PER_AGGRESSION: i16 = 0x32;
const MUSKETS_WANTED_AT_LEAST: i16 = 0x64;
const TRADE_GOODS_WANTED_BELOW: i16 = 0x64;
const CHEAP_TRADE_GOODS: u8 = 3;
const HORSES_WANTED_BELOW: i16 = 0x32;
const MUSKETS_BANKED_FROM: i16 = 0xc8;
const MOST_MUSKETS_BANKED: u8 = 0x14;
const MUSKETS_IN_A_BANKING: i16 = 0x32;

const TURNS_BETWEEN_TOOL_PURCHASES: i16 = 10;
const TURNS_BETWEEN_ROADS_TO_NEIGHBOURS: i16 = 7;
const MIDDLE_OF_COLONY_MAP: i16 = 2;
const ANGER_THAT_COSTS_NOTHING: i16 = 4;
const GOLD_OF_A_POOR_POWER: i32 = 2000;
const NEIGHBOURS: usize = 8;
const WORK_TURNS_MARGIN: i16 = 2;
const PIONEER_STRENGTH: i16 = 0;
const PIONEER_WORK_TURNS: u8 = 0x63;

const FOOD_STOCK_ENOUGH: i16 = 0x4b;
const FOOD_JOB_AT_LEAST: i16 = 3;
const FOOD_JOB_AT_LEAST_WHILE_STOCKED: i16 = 5;
const FOOD_DEFICIT_SHIFT: u32 = 4;
const FIELD_JOB_AT_LEAST: i16 = 2;
const FIGURES_ONLY: i16 = -2;
const ANY_FIELD_JOB: i16 = -1;
const FIELD_SCORE_SHIFT: u32 = 2;
const SCORE_OF_THE_WANTED_FIELD_SPECIALTY: i16 = 2;
const LUMBER_STOCK_LOW: i16 = 10;
const LUMBER_STOCK_EMPTY: i16 = 2;
const LUMBER_DELIVERY_TURN_MASK: i16 = 7;
const LUMBER_DELIVERED: i16 = 0x64;
const LUMBER_DELIVERY_PRICE: i32 = 200;
const LUMBER_FOR_A_CARPENTER: i16 = 2;
const PEOPLE_FOR_A_TRAINED_CARPENTER: i8 = 6;
const CARPENTER_TRAINING_ROLL: i16 = 0x10;
const MOST_IN_A_BUILDING: i16 = 3;

const SCORE_SHIFT: u32 = 3;
const SCORE_BASE: i16 = 5;
const WEIGHT_OF_HAMMERS_CROSSES_AND_BELLS: i16 = 3;
const STATESMAN_WEIGHT: i16 = 4;
const TORIES_FOR_A_DOUBLED_WEIGHT: i16 = 0xa;
const YEAR_STATESMEN_START: i16 = 0x604;
const YEAR_STATESMEN_DOUBLE: i16 = 0x640;
const YEAR_STATESMEN_DOUBLE_AGAIN: i16 = 0x6a4;
const PEOPLE_FOR_STATESMEN: i8 = 3;
const PEOPLE_FOR_MORE_STATESMEN: i8 = 6;
const LEAST_WEIGHT: i16 = 1;
const MOST_WEIGHT: i16 = 0x64;
const CARPENTER_WEIGHT: i16 = 5;
const HAMMERS_FOR_LESS_WEIGHT: u16 = 3;
const PREACHER_WEIGHT: i16 = 6;
const TURNS_FOR_LESS_PREACHING: i16 = 0x64;
const TOOLS_AND_MUSKETS_BONUS: i16 = 4;
const TURN_FOR_ARMS: i16 = 0x32;

const PEOPLE_FOR_A_WAREHOUSE: i8 = 6;
const PEOPLE_FOR_BUILDINGS: i8 = 4;
const PEOPLE_FOR_A_CUSTOM_HOUSE: i8 = 6;
const PEOPLE_FOR_A_BUSY_PORT: i8 = 0xc;
const ARMED_SHIPS_AHEAD: i16 = 2;
const YEAR_NATIVES_STOP_MATTERING: i16 = 0x640;
const ANGER_OF_AN_UNFRIENDLY_TRIBE: i16 = 0x32;
const PEOPLE_FOR_A_SCHOOL: i16 = 4;
const PEOPLE_FOR_AN_ARMORY: i8 = 6;
const MUSKET_VALUE_FOR_AN_ARMORY: i16 = 4;
const TURN_FOR_AN_ARMORY: i16 = 0x50;
const TOOLS_FOR_AN_ARMORY: i16 = 0x28;
const MUSKET_VALUE_FOR_A_BLACKSMITH: u8 = 4;
const ORE_FOR_A_BLACKSMITH: i16 = 0x28;
const BELLS_FOR_A_NEWSPAPER: u16 = 0x18;
const BELLS_FOR_A_NEWSPAPER_AGAIN: u16 = 4;
const PEOPLE_FOR_A_COLLEGE: i16 = 0xa;
const PEOPLE_FOR_A_LARGE_COLONY: i8 = 8;
const PEOPLE_FOR_A_UNIVERSITY: i16 = 0x10;
const PEOPLE_FOR_A_FORTRESS: i8 = 0xa;
const PEOPLE_OF_A_SMALL_COLONY_BELOW: i8 = 0xa;
const HORSES_FOR_STABLES: i16 = 2;
const TOP_LEVEL: i16 = 3;
const MOST_ARMED_SHIPS_WANTED: u8 = 4;
const MOST_GALLEONS_WANTED: i16 = 8;
const MOST_ARMED_SHIPS_BUILT: u8 = 8;
const ARTILLERY_WANTED: i16 = 3;
const SCHOOLHOUSE_RANK: i16 = 1;
const COLLEGE_RANK: i16 = 2;
const UNIVERSITY_RANK: i16 = 3;
const SCHOOL_RANKS: i16 = 4;

const SCHOOL_TURNS_SHIFT: u32 = 2;
const PEOPLE_FOR_NO_FOOD_TEACHING: i8 = 0xa;
const ARMORY_LEVEL_FOR_TEACHING: i16 = 1;
const LEVEL_FOR_TEACHING: i16 = 2;
const MOST_PUPILS: usize = 0x19;
const MOST_TAX_FOR_A_PURCHASE: i8 = 0x19;
const PRICE_CHECKED: i16 = 0;
const HAS_A_FARMER: u8 = 1;
const HAS_A_FISHERMAN: u8 = 2;
const KING_TAX_TEXT: &[u8] = b"KINGTAX";
const TAX_RAISE: i16 = 1;
const HORSES_KEPT: i16 = 2;
const TURN_FOR_HORSES: i16 = 0x28;
const HORSES_PRICE: i32 = 10;

/// The host and the windows the routine's callees work with.
struct Hands<'call, 'pictures, H> {
    host: &'call mut H,
    clock: &'call mut dyn TickClock,
    controls: &'call mut Controls,
    windows: &'call mut LandingWindows<'pictures>,
}

impl<H: LandingHost> Hands<'_, '_, H> {
    fn top_unit(&mut self, game: &mut Game, (x, y): (i16, i16)) -> i16 {
        let (report, fonts) = (&mut *self.windows.report, self.windows.fonts);
        top_unit_in_square(game, self.host, self.controls, report, x, y, fonts)
    }

    fn set_job(&mut self, game: &mut Game, person: i16, job: i16) {
        let (report, fonts) = (&mut *self.windows.report, self.windows.fonts);
        set_job(
            game,
            self.host,
            self.clock,
            self.controls,
            report,
            person,
            job,
            fonts,
        );
    }

    /// Whether the colonist was put to work on a field, or only weighed there.
    fn preassign(&mut self, game: &mut Game, colonist: i16, want: i16) -> bool {
        let (report, fonts) = (&mut *self.windows.report, self.windows.fonts);
        let failure = preassign_colonist_to_field(
            game,
            self.host,
            self.clock,
            self.controls,
            report,
            colonist,
            want,
            fonts,
        );
        failure == 0
    }

    fn pick_up(&mut self, game: &mut Game, colonist: i16) {
        let (report, fonts) = (&mut *self.windows.report, self.windows.fonts);
        pick_up_colonist(game, self.host, self.controls, report, colonist, fonts);
    }

    fn recount_units(&mut self, game: &mut Game) {
        let (report, fonts) = (&mut *self.windows.report, self.windows.fonts);
        reset_colony_units(game, self.host, self.controls, report, fonts);
    }
}

/// What the stages of the plan pass on to each other.
struct Plan {
    /// The power of the colony surveyed, and from the placing of the colonists on that of
    /// the colony current then (B140).
    nation: i16,
    region: i16,
    region_state: u8,
    ring: i16,
    tiles: i16,
    warehouse_capacity: i16,
    has_tools: bool,
    soldiers: i16,
    adjacent_threats: i16,
    tories: i16,
    may_build_another: bool,
    survey: Survey,
    /// The square the routine's own column and row were last left at.
    last_square: (i16, i16),
    /// How many of the colony's people have each speciality, those without one counted as
    /// plain colonists.
    specialty_counts: [i16; JOB_SLOTS],
}

/// What the colony's fields are.
#[derive(Default)]
struct Survey {
    unworkable: i16,
    water: i16,
    poor: i16,
    forest: i16,
    prime_forest: i16,
    food_rich: i16,
    unimproved: i16,
    unplowed: i16,
}

/// The original's `colony_plan`: the computer player's whole turn of planning for one
/// colony. It works out the garrison the threats around call for and its quota of units,
/// brings colonists on its square in from orders that no longer serve and may give one new
/// orders, asks for goods and banks muskets, buys tools and improves the land, places every
/// colonist, picks what to build, and may train a colonist, buy a farmer or fisherman and
/// buy horses.
pub fn colony_plan(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    colony: i16,
) {
    let mut hands = Hands {
        host,
        clock,
        controls,
        windows,
    };
    let mut plan = survey_the_colony(game, &mut hands, colony);
    recall_colonists_from_the_square(game, &mut hands, &mut plan);
    give_standing_orders(game, &mut hands, &plan);
    hands.recount_units(game);
    ask_for_goods(game, &plan);
    bank_spare_muskets(game, &plan);
    improve_the_land(game, &mut hands, &mut plan);
    let placing = place_the_colonists(game, &mut hands, &mut plan);
    let wants_a_food_expert = choose_what_to_build(game, &mut hands, &plan, &placing);
    train_a_colonist(game, &plan, &placing);
    if wants_a_food_expert {
        buy_a_food_expert(game, &mut hands);
    }
    buy_horses(game, &mut hands);
    game.is_colony_managed_by_computer = false;
}

/// The original's `foreign_colony`: a computer player's turn for one of its colonies, which
/// is the colony's plan.
pub fn foreign_colony(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    colony: i16,
) {
    colony_plan(game, host, clock, controls, windows, colony);
}

fn current_colony(game: &Game) -> &Colony {
    &game.colonies[game.current.colony_record]
}

fn current_colony_mut(game: &mut Game) -> &mut Colony {
    &mut game.colonies[game.current.colony_record]
}

fn population(game: &Game) -> i8 {
    current_colony(game).population()
}

fn people(game: &Game) -> i16 {
    i16::from(population(game))
}

fn people_with_the_square(game: &Game) -> i16 {
    people(game).wrapping_add(game.colony_square_colonists)
}

fn colony_square(game: &Game) -> (i16, i16) {
    let colony = current_colony(game);
    (i16::from(colony.x()), i16::from(colony.y()))
}

fn colony_owner(game: &Game) -> i16 {
    i16::from(current_colony(game).nation())
}

fn stock(game: &Game, goods: i16) -> i16 {
    stock_of_current_colony(game, goods, ROUTINE)
}

fn change_stock(game: &mut Game, goods: i16, change: i16) {
    let colony = current_colony_mut(game);
    let goods = goods as usize;
    colony.set_stock(goods, colony.stock(goods).wrapping_add(change));
}

fn tally_entry(goods: i16) -> usize {
    usize::try_from(goods)
        .ok()
        .filter(|&entry| entry < TALLIED_GOODS_COUNT)
        .unwrap_or_else(|| panic!("{ROUTINE} reads the tallies of goods {goods}"))
}

fn production(game: &Game, goods: i16) -> i16 {
    game.cash_flow.production[tally_entry(goods)]
}

fn consumption(game: &Game, goods: i16) -> i16 {
    game.cash_flow.consumption[tally_entry(goods)]
}

fn shortfall(game: &Game, goods: i16) -> i16 {
    game.cash_flow.shortfall[tally_entry(goods)]
}

fn has_ai_flag(game: &Game, flag: u8) -> bool {
    current_colony(game).ai_flags() & flag != 0
}

fn raise_ai_flags(game: &mut Game, flags: u8) {
    let colony = current_colony_mut(game);
    colony.set_ai_flags(colony.ai_flags() | flags);
}

fn has_nothing_to_build(game: &Game) -> bool {
    current_colony(game).ai_plan_flags() & NOTHING_TO_BUILD != 0
}

fn mark_nothing_to_build(game: &mut Game) {
    let colony = current_colony_mut(game);
    colony.set_ai_plan_flags(colony.ai_plan_flags() | NOTHING_TO_BUILD);
}

fn has_status(game: &Game, status: u8) -> bool {
    current_colony(game).status() & status != 0
}

fn is_ship(kind: UnitKind) -> bool {
    (UnitKind::FIRST_SHIP.0..=UnitKind::LAST_SHIP.0).contains(&kind.0)
}

fn is_forest(terrain: i16) -> bool {
    (FIRST_FOREST..ARCTIC).contains(&terrain)
}

fn is_independence_declared(game: &Game) -> bool {
    game.header.game_flags() & INDEPENDENCE_DECLARED != 0
}

fn is_armed(game: &Game, kind: UnitKind) -> bool {
    unit_type_byte(&game.unit_types, kind, ATTACK_OFFSET, ROUTINE) >= ARMED_FROM_ATTACK
}

fn power_entry(nation: i16) -> usize {
    usize::try_from(nation)
        .ok()
        .filter(|&power| power < usize::from(EUROPEAN_NATION_COUNT))
        .unwrap_or_else(|| panic!("{ROUTINE} reads the figures of power {nation}"))
}

fn region_entry(region: i16) -> usize {
    usize::try_from(region)
        .ok()
        .filter(|&entry| entry < REGION_COUNT)
        .unwrap_or_else(|| panic!("{ROUTINE} reads the figures of body of land {region}"))
}

fn tribe_entry(tribe: i16) -> usize {
    usize::try_from(tribe)
        .ok()
        .filter(|&entry| entry < TRIBE_COUNT)
        .unwrap_or_else(|| panic!("{ROUTINE} reads the strengths of tribe {tribe}"))
}

fn goods_value(game: &Game, nation: i16, goods: i16) -> u8 {
    let values = &game.goods_values[power_entry(nation)];
    usize::try_from(goods)
        .ok()
        .and_then(|entry| values.get(entry).copied())
        .unwrap_or_else(|| panic!("{ROUTINE} reads the value of goods {goods}"))
}

/// What a made good's input sells for, read where the original reads it: counted from
/// eight bytes before the goods' values.
fn input_value(game: &Game, nation: i16, made_goods: i16) -> u8 {
    let goods_per_power = game.goods_values[0].len() as i16;
    // BUG(1995) B16: the place is counted from eight bytes before the goods' values.
    let position = nation
        .wrapping_mul(goods_per_power)
        .wrapping_add(made_goods)
        .wrapping_sub(PLACES_FROM_INPUT_TO_MADE_GOODS);
    usize::try_from(position)
        .ok()
        .and_then(|place| game.goods_values.as_flattened().get(place).copied())
        .unwrap_or_else(|| panic!("{ROUTINE} reads byte {position} of the goods' values"))
}

fn terrain_byte(game: &Game, terrain: i16, offset: usize) -> u8 {
    let position = field_position::<TerrainFacts>(terrain, offset);
    table_byte(&game.terrain_facts, position, ROUTINE)
}

fn food_yield(game: &Game, terrain: i16) -> u8 {
    terrain_byte(game, terrain, YIELDS_OFFSET + FOOD as usize)
}

fn field_step(game: &Game, field: i16) -> (i16, i16) {
    let steps = &game.steps;
    let entry = field as usize;
    (
        i16::from(steps.field_column_steps[entry]),
        i16::from(steps.field_row_steps[entry]),
    )
}

fn field_square(game: &Game, field: i16) -> (i16, i16) {
    let (column_step, row_step) = field_step(game, field);
    let (x, y) = colony_square(game);
    (x.wrapping_add(column_step), y.wrapping_add(row_step))
}

/// The colonist working a field of the current colony, negative for nobody. A field past
/// the twenty the record holds is read from the bytes after them, as the original does.
fn worker_of_field(game: &Game, field: i16) -> i8 {
    current_colony(game).0[WORKPLACES_OFFSET + field as usize] as i8
}

fn job_of_worker(game: &Game, field: i16) -> Option<i16> {
    let worker = worker_of_field(game, field);
    (worker >= 0).then(|| get_job(game, i16::from(worker)))
}

fn is_plowed(game: &Game, (x, y): (i16, i16)) -> bool {
    feature_get(game, x, y) & PLOWED != 0
}

fn has_road(game: &Game, (x, y): (i16, i16)) -> bool {
    feature_get(game, x, y) & SETTLEMENT_OR_ROAD != 0
}

fn treasury(game: &Game) -> i32 {
    check_gold(&game.nations, game.current.nation)
}

fn pay(game: &mut Game, price: i32) {
    let gold = treasury(game).wrapping_sub(price);
    let position = field_position::<Nation>(game.current.nation, nation::GOLD_OFFSET);
    write_table_i32(&mut game.nations, position, gold, ROUTINE);
}

fn current_nation_byte(game: &Game, offset: usize) -> u8 {
    let position = field_position::<Nation>(game.current.nation, offset);
    table_byte(&game.nations, position, ROUTINE)
}

/// Stages one to three: the colony's counters, the threat around it, its garrison and
/// quota of units, and the state of its fields.
fn survey_the_colony<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>, colony: i16) -> Plan {
    const CUSTOM_HOUSE_GOODS_BYTES: usize = 2;

    set_colony(game, colony);
    current_colony_mut(game).0[CUSTOM_HOUSE_GOODS_OFFSET..][..CUSTOM_HOUSE_GOODS_BYTES].fill(0);
    let (report, fonts) = (&mut *hands.windows.report, hands.windows.fonts);
    colony_indian_table(game, hands.host, hands.controls, report, fonts);
    compute_colony_parameters(game, hands.host, hands.clock, hands.controls, report, fonts);
    let warehouse_capacity = get_warehouse(game);
    let ring = colony_map_status(game);
    let tiles = reached_field_count(game, ROUTINE) as i16;
    count_the_idle_turns(game);
    let has_tools = stock(game, TOOLS) >= TOOLS_FOR_A_JOB;
    let square = colony_square(game);
    let nation = colony_owner(game);
    let region = land_region_at(game, square.0, square.1);
    let region_state = game.region_states[power_entry(nation)][region_entry(region)];
    let tories = tories_of(game);
    find_close_village(game, square.0, square.1, -1, region);
    let threat = threat_around(game, hands, square, nation);
    let soldiers = garrison_wanted(game, &threat);
    let soldiers = garrison_on_the_square(game, hands, square, soldiers);
    let defenders_unmet = i16::from(current_colony(game).defenders_wanted()).wrapping_sub(soldiers);
    let armed_units = armed_units_of_the_colony(game, nation).wrapping_sub(defenders_unmet);
    let (survey, last_square) = survey_the_fields(game, tiles);
    let mut plan = Plan {
        nation,
        region,
        region_state,
        ring,
        tiles,
        warehouse_capacity,
        has_tools,
        soldiers,
        adjacent_threats: threat.adjacent,
        tories,
        may_build_another: false,
        survey,
        last_square,
        specialty_counts: [0; JOB_SLOTS],
    };
    note_what_the_colony_wants(game, &mut plan, armed_units);
    plan.may_build_another = build_another_colony(game, colony_owner(game)) != 0;
    note_room_to_grow(game, &plan);
    plan.specialty_counts = specialty_counts(game);
    hands.recount_units(game);
    plan
}

fn count_the_idle_turns(game: &mut Game) {
    let colony = current_colony_mut(game);
    if colony.ai_idle_turns() < MOST_IDLE_TURNS {
        colony.set_ai_idle_turns(colony.ai_idle_turns() + 1);
    }
    if colony.turns_since_ship() < MOST_IDLE_TURNS {
        colony.set_turns_since_ship(colony.turns_since_ship() + 1);
    }
}

/// How many of the colony's people do not back independence, rounded; none once it is
/// declared.
fn tories_of(game: &Game) -> i16 {
    const FULL_SUPPORT: i16 = 100;
    const HALF: i16 = 50;
    let support = colony_rebel(game);
    let tories = people(game)
        .wrapping_mul(FULL_SUPPORT.wrapping_sub(support))
        .wrapping_add(HALF)
        / FULL_SUPPORT;
    if is_independence_declared(game) {
        0
    } else {
        tories
    }
}

struct Threat {
    total: i16,
    adjacent: i16,
}

/// The strength of other powers' and hostile tribes' units within five squares, less for
/// those further off and halved in a colony or settlement, and how many of the powers'
/// stand beside the colony.
fn threat_around<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    centre: (i16, i16),
    nation: i16,
) -> Threat {
    let mut threat = Threat {
        total: 0,
        adjacent: 0,
    };
    for row_offset in -THREAT_RADIUS..=THREAT_RADIUS {
        for column_offset in -THREAT_RADIUS..=THREAT_RADIUS {
            let offset = (column_offset, row_offset);
            let square = (
                centre.0.wrapping_add(column_offset),
                centre.1.wrapping_add(row_offset),
            );
            if !on_map(game.map_size, square.0, square.1) {
                continue;
            }
            let top = hands.top_unit(game, square);
            if top < 0 || owner_of(game, top) == nation as u8 {
                continue;
            }
            let mut unit = top;
            while unit >= 0 {
                if let Some(strength) = threat_of_unit(game, unit, nation, offset, &mut threat) {
                    let threat_here = threat_at_distance(game, square, offset, strength);
                    threat.total = threat.total.wrapping_add(threat_here);
                }
                unit = next_unit(&game.units, unit);
            }
        }
    }
    threat
}

fn owner_of(game: &Game, unit: i16) -> u8 {
    game.units.records[unit as usize].owner_nation()
}

/// A unit's strength halved in a colony or settlement and weighed by how near it stands.
fn threat_at_distance(
    game: &Game,
    (x, y): (i16, i16),
    (column_offset, row_offset): (i16, i16),
    strength: i16,
) -> i16 {
    let strength = if is_city(game, x, y) >= 0 {
        strength >> 1
    } else {
        strength
    };
    let nearness = DISTANCE_WITHOUT_THREAT.wrapping_sub(xy_dist(column_offset, row_offset));
    nearness.wrapping_mul(strength) >> DISTANCE_SHIFT
}

/// The attack strength a unit counts with before its distance, or none for a ship. A
/// power's unit counts only if stronger than one, half again for a person's, and is
/// counted among those beside the colony; a tribe's counts only if the tribe is restless
/// and its settlement hostile.
fn threat_of_unit(
    game: &mut Game,
    unit: i16,
    nation: i16,
    (column_offset, row_offset): (i16, i16),
    threat: &mut Threat,
) -> Option<i16> {
    let mut strength = get_combat(game, unit, true);
    let record = game.units.records[unit as usize];
    if is_ship(record.kind()) {
        return None;
    }
    let owner = record.owner_nation();
    if owner < EUROPEAN_NATION_COUNT {
        if strength <= WEAKEST_EUROPEAN_COUNTED_ABOVE {
            strength = 0;
        }
        if is_played_by_a_person(&game.nation_texts, i16::from(owner), ROUTINE) {
            strength = strength.wrapping_add(strength >> 1);
        }
        let is_beside = column_offset.abs() <= 1 && row_offset.abs() <= 1;
        if strength != 0 && is_beside {
            threat.adjacent = threat.adjacent.wrapping_add(1);
        }
    } else {
        let tribe = i16::from(owner) - i16::from(EUROPEAN_NATION_COUNT);
        if pissed(&game.tribes, tribe, nation) < ANGER_OF_A_RESTLESS_TRIBE {
            strength = 0;
        }
        let home_anger = settlement_anger(game, i16::from(record.home()), nation);
        if home_anger < ANGER_OF_A_HOSTILE_SETTLEMENT {
            strength = 0;
        }
    }
    Some(strength)
}

fn settlement_anger(game: &Game, settlement: i16, nation: i16) -> i16 {
    let position = field_position::<Settlement>(settlement, ANGER_OFFSET)
        + i32::from(nation) * ANGER_ENTRY_BYTES;
    table_i16(&game.settlements, position, ROUTINE)
}

/// The garrison the threat calls for: the threat shared among the colony's fortifications,
/// never below sixteen or the threat itself, an eighth of it, then kept between half the
/// colony's people less one and half of them, one more after independence and at least one
/// with an enemy beside it.
fn garrison_wanted(game: &mut Game, threat: &Threat) -> i16 {
    let least_threat = min_int_1018_b329(THREAT_KEPT_AT_LEAST, threat.total);
    let fortifications = building_level(game, STOCKADE).wrapping_add(1);
    let shared_threat = max_int_1018_b34f(threat.total / fortifications, least_threat);
    let mut soldiers = shared_threat >> THREAT_OF_A_SOLDIER_SHIFT;
    current_colony_mut(game).set_defenders_wanted_against_threats(soldiers as u8);
    let counted = people_with_the_square(game);
    soldiers = max_int_1018_b34f(counted.wrapping_sub(1) / 2, soldiers);
    soldiers = min_int_1018_b329(counted >> 1, soldiers);
    if is_independence_declared(game) {
        soldiers = soldiers.wrapping_add(1);
    }
    if threat.adjacent != 0 && counted > 1 {
        soldiers = max_int_1018_b34f(1, soldiers);
    }
    current_colony_mut(game).set_defenders_wanted(soldiers as i8);
    soldiers
}

/// Gives the colony as their home the land units on its square that have none, and takes
/// the armed ones from the garrison wanted.
fn garrison_on_the_square<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    square: (i16, i16),
    mut soldiers: i16,
) -> i16 {
    let mut unit = hands.top_unit(game, square);
    while unit >= 0 {
        let colony = game.current.colony_requested;
        let record = &mut game.units.records[unit as usize];
        let kind = record.kind();
        if !is_ship(kind) {
            if record.home() < 0 {
                record.set_home(colony as i8);
            }
            if is_armed(game, kind) && soldiers != 0 {
                soldiers -= 1;
            }
        }
        unit = next_unit(&game.units, unit);
    }
    soldiers
}

/// How many armed land units of the colony's power have it as their home.
fn armed_units_of_the_colony(game: &Game, nation: i16) -> i16 {
    let colony = game.current.colony_requested as u8;
    let unit_count = game.header.unit_count().max(0) as usize;
    let armed = game.units.records[..unit_count].iter().filter(|unit| {
        unit.owner_nation() == nation as u8
            && unit.home() as u8 == colony
            && !is_ship(unit.kind())
            && is_armed(game, unit.kind())
    });
    armed.count() as i16
}

/// The colony's fields counted: those off the map or on water, which cannot be worked,
/// the forests, those rich and poor in food, and those worked that wait for a road or a
/// plow. Gives also the square the routine's column and row were left at.
fn survey_the_fields(game: &Game, tiles: i16) -> (Survey, (i16, i16)) {
    let mut survey = Survey::default();
    let mut square = colony_square(game);
    for field in 0..tiles {
        square = field_square(game, field);
        if !on_map(game.map_size, square.0, square.1) {
            survey.unworkable += 1;
            survey.poor += 1;
            continue;
        }
        let terrain = terrain_at(game, square.0, square.1);
        if terrain == OCEAN || terrain == SEA_LANE {
            survey.poor += 1;
            survey.water += 1;
            survey.unworkable += 1;
            survey.food_rich += 1;
        }
        if is_forest(terrain) {
            survey.forest += 1;
            survey.poor += 1;
            if food_yield(game, terrain & OPEN_TERRAIN_OF_A_FOREST) >= RICH_FOOD_YIELD {
                survey.prime_forest += 1;
            }
        } else if food_yield(game, terrain) >= RICH_FOOD_YIELD {
            survey.food_rich += 1;
        } else if food_yield(game, terrain) < POOR_FOOD_YIELD {
            survey.poor += 1;
        }
        if worker_of_field(game, field) >= 0 {
            if !has_road(game, square) {
                survey.unimproved += 1;
            }
            if terrain <= SWAMP && !is_plowed(game, square) {
                survey.unplowed += 1;
            }
        }
    }
    (survey, square)
}

/// The colony's flags for the turn: room to grow, soldiers wanted, its quota of units, and
/// the work its land wants. A tribe the colony's power is strong against may be offered
/// peace.
fn note_what_the_colony_wants(game: &mut Game, plan: &mut Plan, armed_units: i16) {
    if has_building(game, DOCKS) != 0 {
        plan.survey.unworkable = 0;
    }
    let colony = current_colony_mut(game);
    colony.set_ai_flags(colony.ai_flags() & FLAGS_KEPT);
    if colony.status() & SMALL_COLONY_STATUS != 0
        && i16::from(colony.population()) < MOST_PEOPLE_IN_A_COLONY
    {
        colony.set_ai_flags(colony.ai_flags() | HAS_ROOM);
        colony.set_status(colony.status() & !SMALL_COLONY_STATUS);
    }
    if plan.soldiers > 0 {
        raise_ai_flags(game, WANTS_SOLDIERS);
    }
    let limit = unit_limit(game, plan);
    let leeway = i16::from(limit > 1);
    if armed_units < limit {
        raise_ai_flags(game, UNDER_UNIT_LIMIT);
    }
    if leeway.wrapping_add(limit) < armed_units {
        raise_ai_flags(game, OVER_UNIT_LIMIT);
    }
    let survey = &plan.survey;
    if plan.tiles - 1 <= survey.poor && survey.forest > 1 {
        raise_ai_flags(game, FOREST_WORTH_CLEARING | LAND_UNIMPROVED);
    }
    let food_fields_wanted = (people(game) + 3) >> 2;
    if food_fields_wanted > survey.food_rich && survey.prime_forest != 0 && survey.forest > 1 {
        raise_ai_flags(game, FOREST_WORTH_CLEARING | LAND_UNIMPROVED);
    }
    if survey.unimproved != 0 || survey.unplowed != 0 {
        raise_ai_flags(game, LAND_UNIMPROVED);
    }
}

/// How many armed units the colony should keep: half again its people, less the leader's
/// restraint and a unit for every 128 turns, shared by a weight; none on a body of land
/// with nothing on it once explored, and at most one where natives live beside rivals.
fn unit_limit(game: &mut Game, plan: &Plan) -> i16 {
    let restraint = i16::from(game.leader_traits[power_entry(plan.nation)].restraint());
    let units_for_the_people = people_with_the_square(game).wrapping_mul(3) >> 1;
    let turns = game.header.turn_counter() >> TURNS_FOR_ONE_UNIT_LESS_SHIFT;
    let mut quota = units_for_the_people.wrapping_sub(restraint.wrapping_add(turns));
    let mut weight = restraint.wrapping_add(UNITS_WEIGHT_BASE);
    if plan.soldiers != 0 {
        weight = weight.wrapping_add(1);
    }
    match plan.region_state {
        REGION_CROWDED => weight = weight.wrapping_sub(1),
        REGION_UNEXPLORED => quota = quota.wrapping_add(UNITS_MORE_IN_UNEXPLORED_LAND),
        REGION_SETTLED => quota = quota.wrapping_add(1),
        _ => {}
    }
    assert!(
        weight != 0,
        "{ROUTINE} shares a colony's quota of units by a weight of nought"
    );
    let mut limit = quota / weight;
    let region_flags = game.regions.flags[region_entry(plan.region)];
    if region_flags == 0 && plan.region_state != REGION_UNEXPLORED {
        limit = 0;
    }
    if region_flags & NATIVE_SETTLEMENT_IN_REGION != 0 {
        if region_flags & RIVALS_IN_REGION == 0 || plan.nation == SPAIN {
            offer_peace_where_strong(game, plan);
        } else {
            limit = min_int_1018_b329(1, limit);
        }
    }
    limit
}

/// Offers the current tribe peace when the power's units in the field there are strong and
/// the tribe is weaker than the power and restless; Spain counts double and offers it
/// however calm the tribe.
fn offer_peace_where_strong(game: &mut Game, plan: &Plan) {
    let power = power_entry(plan.nation);
    let region = region_entry(plan.region);
    let strength_in_region = game.regions.field_attacks[power][region];
    if strength_in_region < STRONG_IN_REGION {
        return;
    }
    let is_spain = plan.nation == SPAIN;
    let mut power_strength = (game.standings.military_powers[power] as i16).wrapping_mul(2);
    if is_spain {
        power_strength = power_strength.wrapping_mul(2);
    }
    let mut strength_in_land = i16::from(strength_in_region) << 2;
    if is_spain {
        strength_in_land = strength_in_land.wrapping_mul(2);
    }
    let tribe = game.current.tribe_requested;
    let is_tribe_weaker = i16::from(game.tribe_strengths[tribe_entry(tribe)]) <= power_strength
        && i16::from(game.tribe_region_strengths[tribe_entry(tribe)][region]) < strength_in_land;
    if is_tribe_weaker
        && (pissed(&game.tribes, tribe, plan.nation) > ANGER_OF_A_RESTLESS_TRIBE || is_spain)
    {
        let tribe_nation = game.current.tribe_nation;
        treaty_on(
            &mut game.nations,
            &mut game.tribes,
            plan.nation,
            tribe_nation,
            TREATY_OF_PEACE,
        );
    }
}

/// Notes that the colony has room to grow while it has fewer people than its size and its
/// workable fields allow.
fn note_room_to_grow(game: &mut Game, plan: &Plan) {
    let ring_allowance = plan.ring.wrapping_mul(2);
    let room_by_size = colony_max_size(game).wrapping_add(ring_allowance) as i8;
    let workable = plan.tiles.wrapping_sub(plan.survey.unworkable);
    if people(game) < MOST_PEOPLE_IN_A_COLONY
        && room_by_size > population(game)
        && people(game).wrapping_sub(ring_allowance) < workable
    {
        raise_ai_flags(game, HAS_ROOM);
    }
}

fn specialty_counts(game: &Game) -> [i16; JOB_SLOTS] {
    let mut counts = [0; JOB_SLOTS];
    for person in 0..people(game) {
        let specialty = get_specialty(game, person);
        let counted = if any_spec(specialty) {
            specialty
        } else {
            COLONIST
        };
        *slot_of(&mut counts, counted) += 1;
    }
    counts
}

fn slot_of(slots: &mut [i16; JOB_SLOTS], job: i16) -> &mut i16 {
    usize::try_from(job)
        .ok()
        .and_then(|entry| slots.get_mut(entry))
        .unwrap_or_else(|| panic!("{ROUTINE} counts job {job}, past its {JOB_SLOTS} counts"))
}

fn count_of(slots: &[i16; JOB_SLOTS], job: i16) -> i16 {
    usize::try_from(job)
        .ok()
        .and_then(|entry| slots.get(entry).copied())
        .unwrap_or_else(|| panic!("{ROUTINE} counts job {job}, past its {JOB_SLOTS} counts"))
}

/// Stage four: brings the colonists on the colony's square in from orders that no longer
/// serve, one at a time until a look over the square brings in nobody.
fn recall_colonists_from_the_square<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &mut Plan,
) {
    if game.colony_square_colonists == 0 || !has_ai_flag(game, HAS_ROOM) {
        return;
    }
    loop {
        let mut is_one_recalled = false;
        let mut person = people(game);
        while !is_one_recalled
            && people_with_the_square(game) > person
            && people(game) < MOST_PEOPLE_IN_A_COLONY
        {
            is_one_recalled = recall_colonist(game, hands, plan, person);
            person += 1;
        }
        if !is_one_recalled {
            return;
        }
    }
}

/// Brings one colonist in if his orders no longer serve: a soldier not wanted, a pioneer
/// with no land to improve or no tools, a scout with nothing to explore or no horses, or a
/// plain colonist. Whether he came in.
fn recall_colonist<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &mut Plan,
    person: i16,
) -> bool {
    let job = get_job(game, person);
    let specialty = get_specialty(game, person);
    let is_recalled = match job {
        SOLDIER | DRAGOON => is_soldier_unwanted(game, plan, specialty),
        PIONEER => {
            (has_ai_flag(game, LAND_UNIMPROVED) && !plan.has_tools)
                || plan.region_state == REGION_UNEXPLORED
        }
        SCOUT => plan.region_state == REGION_UNEXPLORED || stock(game, HORSES) < HORSES_FOR_A_MOUNT,
        COLONIST => true,
        _ => false,
    };
    if !is_recalled {
        return false;
    }
    hands.set_job(game, person, UNPLACED);
    match job {
        SOLDIER | DRAGOON => {
            plan.soldiers = plan.soldiers.wrapping_add(1);
            let colony = current_colony_mut(game);
            colony.set_ai_flags(colony.ai_flags() & !OVER_UNIT_LIMIT);
            let counts = &mut plan.specialty_counts;
            if count_of(counts, SOLDIER) != 0 {
                *slot_of(counts, SOLDIER) -= 1;
            } else if count_of(counts, COLONIST) != 0 {
                *slot_of(counts, COLONIST) -= 1;
            }
        }
        PIONEER => plan.has_tools = true,
        _ => {}
    }
    true
}

/// Whether a soldier comes in: none is wanted and the colony is not short of units, or he
/// is an expert at something else and the colony has plain colonists or soldiers to stand
/// in, or the colony has more units than its quota.
fn is_soldier_unwanted(game: &Game, plan: &Plan, specialty: i16) -> bool {
    let counts = &plan.specialty_counts;
    let is_unwanted = plan.soldiers < 0 && !has_ai_flag(game, UNDER_UNIT_LIMIT);
    let is_expert_elsewhere = any_spec(specialty)
        && specialty != SOLDIER
        && (count_of(counts, COLONIST) != 0 || count_of(counts, SOLDIER) != 0);
    is_unwanted || is_expert_elsewhere || has_ai_flag(game, OVER_UNIT_LIMIT)
}

/// Stage four continued: in a colony of more than one, one colonist may be sent out as a
/// scout, a pioneer to found a colony elsewhere, or a soldier or dragoon.
fn give_standing_orders<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>, plan: &Plan) {
    if population(game) <= 1 {
        return;
    }
    let Some(order) = standing_order_wanted(game, plan) else {
        return;
    };
    let specialty_wanted = if order == DRAGOON { SOLDIER } else { order };
    let is_any_soldier_wanted = has_ai_flag(game, WANTS_SOLDIERS);
    let mut best_score: i16 = -1;
    let mut best_person: i16 = -1;
    let mut last_specialty = 0;
    for person in 0..people(game) {
        let specialty = get_specialty(game, person);
        last_specialty = specialty;
        let mut score = 0;
        if specialty == specialty_wanted {
            score += SCORE_OF_THE_SPECIALTY_WANTED;
        } else if !any_spec(specialty) {
            score += 1;
        } else if specialty_wanted == SOLDIER && !is_any_soldier_wanted {
            score = SCORE_OF_AN_EXPERT_KEPT_HOME;
        }
        if specialty == INDENTURED_SERVANT {
            score += 1;
        }
        if specialty == CRIMINAL {
            score += SCORE_OF_A_CRIMINAL;
        }
        if specialty == CONVERT {
            continue;
        }
        if score >= best_score {
            best_score = score;
            best_person = person;
        }
    }
    if best_person < 0 {
        return;
    }
    // BUG(1995) B16: the speciality tested is the last colonist's, not the one sent out.
    if any_spec(last_specialty) && last_specialty != specialty_wanted {
        set_specialty(game, best_person, COLONIST_FROM_DOCKS);
    }
    hands.set_job(game, best_person, order);
}

/// The orders the colony wants one of its colonists given, if any: a scout from a large or
/// full colony rich in horses, now and then a pioneer to found a colony on unexplored land,
/// and a soldier, mounted where there are horses, where soldiers are wanted and muskets are
/// in store.
fn standing_order_wanted(game: &mut Game, plan: &Plan) -> Option<i16> {
    let mut order = None;
    if stock(game, HORSES) >= HORSES_FOR_A_SCOUT
        && is_large_or_full(game)
        && !has_ai_flag(game, HAS_ROOM)
    {
        order = Some(SCOUT);
    }
    let wants_a_colony_founded = plan.region_state == REGION_UNEXPLORED
        && population(game) > PEOPLE_FOR_A_PIONEER_ABROAD
        && rand_range(&mut game.random, 0, PIONEER_ABROAD_ROLL) == 0
        && !has_ai_flag(game, HAS_ROOM);
    if wants_a_colony_founded
        && pioneers_out(game, plan.nation) == 0
        && plan.may_build_another
        && stock(game, TOOLS) >= TOOLS_FOR_A_JOB
    {
        order = Some(PIONEER);
    }
    let wants_soldiers = has_ai_flag(game, UNDER_UNIT_LIMIT | WANTS_SOLDIERS);
    if (wants_soldiers || wants_a_colony_founded) && stock(game, MUSKETS) >= MUSKETS_FOR_A_SOLDIER {
        order = Some(if stock(game, HORSES) >= HORSES_FOR_A_MOUNT {
            DRAGOON
        } else {
            SOLDIER
        });
    }
    order
}

fn is_large_or_full(game: &Game) -> bool {
    population(game) >= PEOPLE_FOR_A_SCOUT || colony_max_size(game) as i8 <= population(game)
}

fn pioneers_out(game: &Game, nation: i16) -> u8 {
    game.standings.unit_tallies[power_entry(nation)][usize::from(UnitKind::PIONEERS.0)]
}

/// Stage five: the goods the colony asks ships to bring: muskets, trade goods, horses or
/// tools.
fn ask_for_goods(game: &mut Game, plan: &Plan) {
    let aggression = i16::from(game.leader_traits[power_entry(plan.nation)].aggression());
    let muskets_wanted = aggression
        .wrapping_mul(MUSKETS_WANTED_PER_AGGRESSION)
        .wrapping_add(MUSKETS_WANTED_AT_LEAST);
    ask_for_cargo(
        game,
        MUSKETS,
        i16::from(muskets_wanted > stock(game, MUSKETS)),
    );
    let was_asking_for_muskets = i16::from(current_colony(game).wanted_goods()) == MUSKETS;
    let wants_trade_goods = stock(game, TRADE_GOODS) < TRADE_GOODS_WANTED_BELOW
        && goods_value(game, plan.nation, TRADE_GOODS) <= CHEAP_TRADE_GOODS
        && has_status(game, TRADES_WITH_NATIVES_STATUS);
    ask_for_cargo(game, TRADE_GOODS, i16::from(wants_trade_goods));
    let wants_horses = stock(game, HORSES) < HORSES_WANTED_BELOW;
    ask_for_cargo(game, HORSES, i16::from(wants_horses));
    let wants_tools = !plan.has_tools && has_ai_flag(game, LAND_UNIMPROVED);
    ask_for_cargo(game, TOOLS, i16::from(wants_tools));
    let wants_muskets = are_muskets_still_wanted(game, plan, was_asking_for_muskets);
    ask_for_cargo(game, MUSKETS, i16::from(wants_muskets));
}

fn are_muskets_still_wanted(game: &Game, plan: &Plan, was_asking_for_muskets: bool) -> bool {
    let wanted_goods = i16::from(current_colony(game).wanted_goods());
    let is_short = stock(game, MUSKETS) < MUSKETS_FOR_A_SOLDIER;
    let is_short_and_not_asking_for_tools = is_short && wanted_goods != TOOLS;
    (plan.soldiers > 0 && is_short)
        || (current_colony(game).defenders_wanted() == 1 && is_short_and_not_asking_for_tools)
        || (has_ai_flag(game, UNDER_UNIT_LIMIT) && is_short_and_not_asking_for_tools)
        || (was_asking_for_muskets && wanted_goods == MUSKETS)
}

/// With no soldiers wanted and muskets piled up, banks some with the current power.
fn bank_spare_muskets(game: &mut Game, plan: &Plan) {
    let banked = current_nation_byte(game, nation::MUSKETS_OFFSET);
    if plan.soldiers != 0
        || stock(game, MUSKETS) < MUSKETS_BANKED_FROM
        || banked >= MOST_MUSKETS_BANKED
    {
        return;
    }
    let position = field_position::<Nation>(game.current.nation, nation::MUSKETS_OFFSET);
    *table_byte_mut(&mut game.nations, position, ROUTINE) = banked.wrapping_add(1);
    change_stock(game, MUSKETS, -MUSKETS_IN_A_BANKING);
}

/// Stage six: tools bought where the land wants work, then a road to the neighbours every
/// seventh turn, or one field cleared, plowed or given a road on the other turns.
fn improve_the_land<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>, plan: &mut Plan) {
    game.current.are_grid_marks_done = false;
    let (report, fonts) = (&mut *hands.windows.report, hands.windows.fonts);
    colony_field_table(game, hands.host, hands.controls, report, fonts);
    let turn = game.header.turn_counter();
    let is_tool_purchase_turn = turn % TURNS_BETWEEN_TOOL_PURCHASES == 0;
    if (has_ai_flag(game, LAND_UNIMPROVED) || is_tool_purchase_turn) && !plan.has_tools {
        buy_tools(game, plan);
    }
    let is_road_turn = turn % TURNS_BETWEEN_ROADS_TO_NEIGHBOURS == 0;
    // BUG(1995) B140: building a road or clearing forest makes the colony nearest the
    // square current, and the rest of the plan works on that colony.
    if plan.has_tools && is_road_turn {
        let mini_map = hands.windows.mini_map;
        if try_connect(game, hands.host, hands.controls, report, mini_map, fonts) != 0 {
            spend_tools(game);
        }
    }
    if has_ai_flag(game, LAND_UNIMPROVED) && plan.has_tools && !is_road_turn {
        work_the_best_field(game, hands, plan);
    }
}

fn buy_tools(game: &mut Game, plan: &mut Plan) {
    let price_of_one = i16::from(goods_value(game, colony_owner(game), TOOLS));
    let price = i32::from(price_of_one.wrapping_mul(TOOLS_FOR_A_JOB));
    if price > treasury(game) {
        return;
    }
    pay(game, price);
    traffic_from_europe(game, TOOLS, TOOLS_FOR_A_JOB);
    change_stock(game, TOOLS, TOOLS_FOR_A_JOB);
    plan.has_tools = true;
}

fn spend_tools(game: &mut Game) {
    let spent = min_int_1018_b329(TOOLS_FOR_A_JOB, stock(game, TOOLS));
    change_stock(game, TOOLS, spent.wrapping_neg());
    current_colony_mut(game).set_ai_idle_turns(0);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FieldWork {
    Clear,
    Road,
}

/// Picks the field most worth improving and, unless a person's unit or colony stands beside
/// it, has a throwaway pioneer clear, plow or build a road on it once the colony has been
/// idle as long as the work takes.
fn work_the_best_field<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>, plan: &mut Plan) {
    let Some(field) = field_most_worth_working(game, plan) else {
        return;
    };
    let square = field_square(game, field);
    plan.last_square = square;
    if !may_work_beside_its_neighbours(game, square) {
        return;
    }
    let terrain = terrain_at(game, square.0, square.1);
    let mut work_turns =
        i16::from(terrain_byte(game, terrain, WORK_TURNS_OFFSET)).wrapping_add(WORK_TURNS_MARGIN);
    let is_clearing_forest = is_forest(terrain) && has_ai_flag(game, FOREST_WORTH_CLEARING);
    if is_clearing_forest {
        work_turns = work_turns.wrapping_add(WORK_TURNS_MARGIN);
    }
    if current_colony(game).ai_idle_turns() < work_turns as i8 {
        return;
    }
    let pioneer = make_the_pioneer(game, hands, square);
    let work = if is_clearing_forest {
        Some(FieldWork::Clear)
    } else {
        field_work_wanted(game, field, square, terrain)
    };
    let (report, fonts) = (&mut *hands.windows.report, hands.windows.fonts);
    let mini_map = hands.windows.mini_map;
    match work {
        Some(FieldWork::Clear) => perform_orders_clear(
            game,
            hands.host,
            hands.controls,
            report,
            mini_map,
            pioneer,
            fonts,
        ),
        Some(FieldWork::Road) => perform_orders_road(
            game,
            hands.host,
            hands.controls,
            report,
            mini_map,
            pioneer,
            fonts,
        ),
        None => {}
    }
    blow_fake_unit(game);
    if work.is_some() {
        spend_tools(game);
    }
}

fn make_the_pioneer<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    (x, y): (i16, i16),
) -> i16 {
    let icon = unit_type_byte(&game.unit_types, UnitKind::PIONEERS, ICON_OFFSET, ROUTINE);
    let owner = colony_owner(game);
    let (report, fonts) = (&mut *hands.windows.report, hands.windows.fonts);
    let pioneer = make_fake_unit(
        game,
        hands.host,
        hands.controls,
        report,
        i16::from(icon),
        Square { x, y },
        owner,
        PIONEER_STRENGTH,
        fonts,
    );
    let record = usize::try_from(pioneer)
        .ok()
        .and_then(|entry| game.units.records.get_mut(entry))
        .unwrap_or_else(|| panic!("{ROUTINE} sets the work turns of unit {pioneer}"));
    record.set_counter(PIONEER_WORK_TURNS);
    pioneer
}

/// The work a field wants: a plow for a farmer's or planter's, a road for anyone else's,
/// and for nobody's a plow on open land or else a road.
fn field_work_wanted(
    game: &Game,
    field: i16,
    square: (i16, i16),
    terrain: i16,
) -> Option<FieldWork> {
    let job = job_of_worker(game, field).unwrap_or(-1);
    if (0..FIRST_JOB_ON_A_ROAD).contains(&job) && !is_plowed(game, square) {
        Some(FieldWork::Clear)
    } else if job >= FIRST_JOB_ON_A_ROAD && !has_road(game, square) {
        Some(FieldWork::Road)
    } else if (PLAINS..=SWAMP).contains(&terrain) {
        (!is_plowed(game, square)).then_some(FieldWork::Clear)
    } else {
        (!has_road(game, square)).then_some(FieldWork::Road)
    }
}

/// Whether no person's unit or colony stands beside a square, or the square holds the
/// colony's power's.
fn may_work_beside_its_neighbours(game: &Game, (x, y): (i16, i16)) -> bool {
    let is_person_beside = (0..NEIGHBOURS).any(|direction| {
        let (column, row) = game.steps.neighbour(x, y, direction);
        let holder = is_anything(game, column, row);
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&holder)
            && is_played_by_a_person(&game.nation_texts, holder, ROUTINE)
    });
    !is_person_beside || is_anything(game, x, y) == colony_owner(game)
}

/// The field of the colony most worth improving, if any. Gives also the square the
/// routine's column and row were left at.
fn field_most_worth_working(game: &Game, plan: &mut Plan) -> Option<i16> {
    let mut best_value: i16 = -1;
    let mut best_field = None;
    for field in 0..plan.tiles {
        let square = field_square(game, field);
        plan.last_square = square;
        if !on_map(game.map_size, square.0, square.1) || terrain_is_ocean(game, square.0, square.1)
        {
            continue;
        }
        let place = place_on_the_colony_map(game, field);
        if game.grid_marks[place.0][place.1] != 0 {
            continue;
        }
        let Some(value) = value_of_working(game, plan, field, square, place) else {
            continue;
        };
        if value > best_value {
            best_value = value;
            best_field = Some(field);
        }
    }
    best_field
}

fn place_on_the_colony_map(game: &Game, field: i16) -> (usize, usize) {
    let to_place = |step: i16| {
        let place = step.wrapping_add(MIDDLE_OF_COLONY_MAP);
        usize::try_from(place)
            .ok()
            .filter(|&entry| entry < COLONY_MAP_SIDE)
            .unwrap_or_else(|| panic!("{ROUTINE} reads place {place} of the colony's map"))
    };
    let (column_step, row_step) = field_step(game, field);
    (to_place(column_step), to_place(row_step))
}

/// What improving a field is worth: its terrain's or resource's value, doubled for a forest
/// worth clearing or for the work its worker wants, less what a tribe claiming it would
/// hold against the colony. None for a field plowed with a road already, or for a claimed
/// one among natives the colony does not trade with, unless forest is worth clearing.
fn value_of_working(
    game: &Game,
    plan: &Plan,
    field: i16,
    square: (i16, i16),
    (column, row): (usize, usize),
) -> Option<i16> {
    let terrain = terrain_at(game, square.0, square.1);
    let resource = resource_at(game, square.0, square.1);
    let has_resource = resource != -1;
    let mut value = if has_resource {
        resource_value(game, resource)
    } else {
        i16::from(terrain_byte(game, terrain, VALUE_OFFSET))
    };
    if has_ai_flag(game, FOREST_WORTH_CLEARING) && is_forest(terrain) {
        value = value.wrapping_mul(2);
    } else {
        if let Some(job) = job_of_worker(game, field) {
            let wants_work = if job < FIRST_JOB_ON_A_ROAD {
                !is_plowed(game, square)
            } else {
                !has_road(game, square)
            };
            if wants_work {
                value = value.wrapping_mul(2);
            }
        }
        if has_road(game, square) && is_plowed(game, square) {
            return None;
        }
    }
    let claim = game.land_claims[column][row];
    if claim < 0 {
        return Some(value);
    }
    let mut cost = claim_cost(game, i16::from(claim), plan.nation);
    if has_resource {
        cost = cost.wrapping_mul(2);
    }
    let is_among_natives =
        game.regions.flags[region_entry(plan.region)] & NATIVE_SETTLEMENT_IN_REGION != 0;
    if is_among_natives && !has_status(game, TRADES_WITH_NATIVES_STATUS) {
        if !has_ai_flag(game, FOREST_WORTH_CLEARING) {
            return None;
        }
        cost = cost.wrapping_mul(2);
    }
    let charged = if treasury(game) < GOLD_OF_A_POOR_POWER {
        cost.wrapping_mul(2)
    } else {
        cost >> 1
    };
    Some(value.wrapping_sub(charged))
}

fn resource_value(game: &Game, resource: i16) -> i16 {
    let values = &game.data_tables.resource_values;
    usize::try_from(resource)
        .ok()
        .and_then(|entry| values.get(entry))
        .map(|&value| i16::from(value))
        .unwrap_or_else(|| panic!("{ROUTINE} reads the value of resource {resource}"))
}

/// What working a claimed field costs in the claiming tribe's goodwill.
fn claim_cost(game: &Game, claim: i16, nation: i16) -> i16 {
    // BUG(1995) B135: the claim is a nation number and is read as a tribe's.
    let tribe = claim;
    assert!(
        (tribe as usize) < TRIBE_COUNT,
        "{ROUTINE} reads tribe {tribe}'s anger, past the tribe table"
    );
    ANGER_THAT_COSTS_NOTHING.wrapping_sub(pissed(&game.tribes, tribe, nation))
}

/// The jobs the plan decided, person by person, and what it counted on the way.
struct Placing {
    specialties: [i16; MOST_PEOPLE_PLANNED],
    is_placed: [bool; MOST_PEOPLE_PLANNED],
    availability: [JobAvailability; JOBS_CHECKED],
    /// How many people the plan has put to each job in a building.
    job_counts: [i16; JOB_SLOTS],
    has_a_lumberjack: bool,
    /// Whether one lumberjack expert has gone to the forest, or the colony's builders were
    /// seen to first.
    is_lumber_seen_to: bool,
    farmers: i16,
    farm_experts: i16,
}

impl Placing {
    fn specialty(&self, person: i16) -> i16 {
        self.specialties[planned_person(person)]
    }

    fn is_placed(&self, person: i16) -> bool {
        self.is_placed[planned_person(person)]
    }

    fn mark_placed(&mut self, person: i16) {
        self.is_placed[planned_person(person)] = true;
    }

    fn is_job_closed(&self, job: i16) -> bool {
        let entry = usize::try_from(job)
            .ok()
            .filter(|&entry| entry < JOBS_CHECKED)
            .unwrap_or_else(|| panic!("{ROUTINE} reads whether job {job} is open"));
        self.availability[entry] == JobAvailability::Closed
    }
}

fn planned_person(person: i16) -> usize {
    usize::try_from(person)
        .ok()
        .filter(|&entry| entry < MOST_PEOPLE_PLANNED)
        .unwrap_or_else(|| panic!("{ROUTINE} plans for person {person}"))
}

/// Stage seven: every colonist taken off work and placed again: on food first, then on the
/// best field, as a lumberjack and as carpenters, then the experts at their trades, and the
/// rest wherever they score best.
fn place_the_colonists<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &mut Plan,
) -> Placing {
    plan.nation = colony_owner(game);
    let mut placing = take_everyone_off_work(game, hands);
    place_for_food(game, hands, plan, &mut placing);
    game.is_colony_managed_by_computer = true;
    if has_room_for_field_workers(game, plan) {
        place_the_best_field_worker(game, hands, &mut placing);
    }
    if !has_nothing_to_build(game) {
        placing.is_lumber_seen_to = true;
        place_for_lumber(game, hands, &mut placing);
        buy_lumber_when_out(game, &placing);
        place_carpenters(game, hands, plan, &mut placing);
    }
    place_experts_on_fields(game, hands, plan, &mut placing);
    place_experts_in_buildings(game, hands, plan, &mut placing);
    place_the_rest(game, hands, plan, &mut placing);
    placing.farmers = job_count(game, FARMER).wrapping_add(job_count(game, FISHERMAN));
    placing.farm_experts =
        specialty_count(game, FARMER).wrapping_add(specialty_count(game, FISHERMAN));
    placing
}

fn take_everyone_off_work<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>) -> Placing {
    let mut specialties = [0; MOST_PEOPLE_PLANNED];
    let mut person = 0;
    while person < people(game) {
        specialties[planned_person(person)] = get_specialty(game, person);
        set_progress(game, person, 0);
        hands.set_job(game, person, UNPLACED);
        person += 1;
    }
    current_colony_mut(game).0[WORKPLACES_OFFSET..][..colony::WORKPLACE_COUNT].fill(NOBODY_WORKING);
    let availability = std::array::from_fn(|job| job_available(game, job as i16));
    compute_colony_yield(game);
    Placing {
        specialties,
        is_placed: [false; MOST_PEOPLE_PLANNED],
        availability,
        job_counts: [0; JOB_SLOTS],
        has_a_lumberjack: false,
        is_lumber_seen_to: false,
        farmers: 0,
        farm_experts: 0,
    }
}

/// Puts farmers and fishermen, and then anyone, on food while the colony is small for its
/// land, breeds horses or runs short of food. Someone who would bring in too little food is
/// sent out of the colony, and the placing on food ends there.
fn place_for_food<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    placing: &mut Placing,
) {
    let is_small = people(game) < plan.tiles.wrapping_mul(2);
    let horses = stock(game, HORSES);
    let breeds_horses = horses > 1 && horses < plan.warehouse_capacity;
    let wants_food = is_small || breeds_horses;
    if !wants_food && stock(game, FOOD) >= FOOD_STOCK_ENOUGH {
        return;
    }
    let mut person = 0;
    while person < people(game)
        && (is_small || production(game, FOOD) <= consumption(game, FOOD) || breeds_horses)
    {
        if place_food_expert(game, hands, placing, person) {
            return;
        }
        person += 1;
    }
    for pass in 0..2 {
        let mut person = 0;
        while person < people(game) && (is_short_of_food(game) || wants_food) {
            if place_on_food(game, hands, placing, person, pass) {
                return;
            }
            person += 1;
        }
    }
}

/// A farmer, or a fisherman where docks stand, put on his own field. Whether the placing on
/// food ends with him sent out.
fn place_food_expert<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    placing: &mut Placing,
    person: i16,
) -> bool {
    let specialty = placing.specialty(person);
    let is_food_expert_at_home =
        specialty == FARMER || (specialty == FISHERMAN && has_building(game, DOCKS) != 0);
    if placing.is_placed(person)
        || !is_food_expert_at_home
        || !hands.preassign(game, person, specialty)
    {
        return false;
    }
    if game.best_job_amount < FOOD_JOB_AT_LEAST {
        send_out(game, hands, person);
        return true;
    }
    placing.mark_placed(person);
    compute_colony_yield(game);
    false
}

fn food_deficit_scaled(game: &Game) -> i16 {
    game.cash_flow.deficit[tally_entry(FOOD)] << FOOD_DEFICIT_SHIFT
}

fn is_short_of_food(game: &Game) -> bool {
    game.cash_flow.deficit[tally_entry(FOOD)] != 0 && food_deficit_scaled(game) >= stock(game, FOOD)
}

/// One colonist put on whatever field brings in most, in the pass that takes him: plain
/// colonists in the first, experts as well in the second, and while the stock covers the
/// deficit converts in the first and plain colonists in the second. Whether the placing on
/// food ends with him sent out.
fn place_on_food<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    placing: &mut Placing,
    person: i16,
    pass: i16,
) -> bool {
    if placing.is_placed(person) {
        return false;
    }
    let is_stocked = food_deficit_scaled(game) < stock(game, FOOD);
    let specialty = placing.specialty(person);
    if any_spec(specialty) && (is_stocked || pass == 0) {
        return false;
    }
    if is_stocked && pass == 0 && specialty != CONVERT {
        return false;
    }
    if !hands.preassign(game, person, ANY_FIELD_JOB) {
        return false;
    }
    let amount = game.best_job_amount;
    if amount < FOOD_JOB_AT_LEAST || (is_stocked && amount < FOOD_JOB_AT_LEAST_WHILE_STOCKED) {
        send_out(game, hands, person);
        return true;
    }
    placing.mark_placed(person);
    compute_colony_yield(game);
    false
}

fn send_out<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>, person: i16) {
    hands.pick_up(game, person);
    hands.set_job(game, person, UNPLACED);
}

fn has_room_for_field_workers(game: &Game, plan: &Plan) -> bool {
    let unworkable = plan.survey.unworkable;
    let are_fields_full = unworkable != 0 && people(game) >= plan.tiles.wrapping_sub(unworkable);
    !are_fields_full && (colony_max_size(game) as i8) > population(game)
}

/// The colonist who would do best on a field, plain colonists and the wanted speciality
/// first among equals, put there if he brings in at least two.
fn place_the_best_field_worker<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    placing: &mut Placing,
) {
    let mut best_score: i16 = -1;
    let mut best_person: i16 = -1;
    for person in 0..people(game) {
        if placing.is_placed(person) || !hands.preassign(game, person, FIGURES_ONLY) {
            continue;
        }
        let specialty = placing.specialty(person);
        let mut score = game.best_job_score << FIELD_SCORE_SHIFT;
        if !any_spec(specialty) {
            score = score.wrapping_add(1);
        }
        if specialty == game.wanted_specialty {
            score = score.wrapping_add(SCORE_OF_THE_WANTED_FIELD_SPECIALTY);
        }
        game.best_job_score = score;
        // BUG(1995) B141: asked only for figures, the field's amount is always 0.
        if score > best_score && game.best_job_amount >= FIELD_JOB_AT_LEAST {
            best_score = score;
            best_person = person;
        }
    }
    if best_person >= 0 && hands.preassign(game, best_person, ANY_FIELD_JOB) {
        placing.mark_placed(best_person);
        compute_colony_yield(game);
        if get_job(game, best_person) == LUMBERJACK {
            placing.has_a_lumberjack = true;
        }
    }
}

/// With little lumber and none coming in, a lumberjack: an expert first, then a plain
/// colonist, then anyone.
fn place_for_lumber<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>, placing: &mut Placing) {
    if placing.has_a_lumberjack || stock(game, LUMBER) >= LUMBER_STOCK_LOW {
        return;
    }
    for pass in 0..3 {
        let mut person = 0;
        while person < people(game) && production(game, LUMBER) == 0 {
            let specialty = placing.specialty(person);
            let is_in_pass = match pass {
                0 => specialty == LUMBERJACK,
                1 => !any_spec(specialty),
                _ => true,
            };
            if !placing.is_placed(person) && is_in_pass && hands.preassign(game, person, LUMBERJACK)
            {
                placing.mark_placed(person);
                placing.has_a_lumberjack = true;
                compute_colony_yield(game);
            }
            person += 1;
        }
    }
}

/// With no lumberjack and next to no lumber, lumber is delivered every eighth turn, paid
/// for when the power can.
fn buy_lumber_when_out(game: &mut Game, placing: &Placing) {
    let is_delivery_turn = game.header.turn_counter() & LUMBER_DELIVERY_TURN_MASK == 0;
    if placing.has_a_lumberjack || stock(game, LUMBER) >= LUMBER_STOCK_EMPTY || !is_delivery_turn {
        return;
    }
    change_stock(game, LUMBER, LUMBER_DELIVERED);
    if treasury(game) >= LUMBER_DELIVERY_PRICE {
        pay(game, LUMBER_DELIVERY_PRICE);
    }
}

/// With lumber to work, carpenters until hammers are made: experts first, then colonists
/// from the docks, then servants, then anyone.
fn place_carpenters<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    placing: &mut Placing,
) {
    let lumber = stock(game, LUMBER).wrapping_add(production(game, LUMBER));
    if lumber < LUMBER_FOR_A_CARPENTER {
        return;
    }
    for pass in 0..4 {
        let mut person = 0;
        while person < people(game) && production(game, HAMMERS) == 0 {
            let specialty = placing.specialty(person);
            let is_in_pass = match pass {
                0 => specialty == CARPENTER,
                1 => specialty == COLONIST_FROM_DOCKS,
                2 => specialty == INDENTURED_SERVANT,
                _ => true,
            };
            if !placing.is_placed(person) && is_in_pass {
                make_a_carpenter(game, hands, plan, placing, person);
            }
            person += 1;
        }
    }
}

/// Puts a colonist to carpentry. Servants and criminals become plain colonists on the way,
/// and in a colony of six with no carpenter a plain colonist may be trained as one.
fn make_a_carpenter<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    placing: &mut Placing,
    person: i16,
) {
    let specialty = placing.specialty(person);
    if specialty == CRIMINAL || specialty == INDENTURED_SERVANT {
        set_specialty(game, person, COLONIST_FROM_DOCKS);
    }
    if !any_spec(specialty)
        && count_of(&plan.specialty_counts, CARPENTER) == 0
        && population(game) >= PEOPLE_FOR_A_TRAINED_CARPENTER
        && is_carpenter_trained(game)
    {
        set_specialty(game, person, CARPENTER);
    }
    hands.set_job(game, person, CARPENTER);
    *slot_of(&mut placing.job_counts, CARPENTER) += 1;
    placing.mark_placed(person);
    compute_colony_yield(game);
}

fn is_carpenter_trained(game: &mut Game) -> bool {
    let highest = CARPENTER_TRAINING_ROLL - i16::from(game.header.difficulty());
    rand_range(&mut game.random, 0, highest) == 0
}

/// The experts at work on fields put on their own fields, unless the colony holds more of
/// their goods than its warehouse. Beyond the first, lumberjacks go only where forest is
/// worth clearing or lumber runs short.
fn place_experts_on_fields<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    placing: &mut Placing,
) {
    for person in 0..people(game) {
        let specialty = placing.specialty(person);
        let is_field_expert = any_spec(specialty)
            && specialty < DISTILLER
            && specialty != FARMER
            && specialty != FISHERMAN;
        if placing.is_placed(person) || !is_field_expert {
            continue;
        }
        if specialty == LUMBERJACK {
            if !placing.is_lumber_seen_to {
                placing.is_lumber_seen_to = true;
            } else if !has_ai_flag(game, FOREST_WORTH_CLEARING) && shortfall(game, LUMBER) == 0 {
                continue;
            }
        }
        if stock(game, specialty) > plan.warehouse_capacity {
            continue;
        }
        if hands.preassign(game, person, specialty) {
            placing.mark_placed(person);
            compute_colony_yield(game);
        }
    }
}

/// The experts at work in buildings put to their trades where the building stands, three to
/// a building, while their input lasts. After independence preachers become plain
/// colonists, as does a carpenter among several when nothing is to be built.
fn place_experts_in_buildings<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &mut Plan,
    placing: &mut Placing,
) {
    for person in 0..people(game) {
        let specialty = placing.specialty(person);
        let is_building_expert =
            any_spec(specialty) && (DISTILLER..JOBS_CHECKED as i16).contains(&specialty);
        if placing.is_placed(person)
            || !is_building_expert
            || placing.is_job_closed(specialty)
            || count_of(&placing.job_counts, specialty) >= MOST_IN_A_BUILDING
        {
            continue;
        }
        let is_wanted = match specialty {
            PREACHER | CARPENTER if is_expert_retired(game, plan, specialty) => {
                retire_expert(game, plan, placing, person, specialty);
                continue;
            }
            PREACHER | STATESMAN => !is_independence_declared(game),
            CARPENTER => is_lumber_at_hand(game),
            DISTILLER..=FUR_TRADER | BLACKSMITH..=GUNSMITH => is_input_at_hand(game, specialty),
            _ => false,
        };
        if is_wanted {
            put_to_work(game, hands, placing, person, specialty);
            placing.mark_placed(person);
            compute_colony_yield(game);
        }
    }
}

/// Whether an expert gives up his trade: a preacher after independence, a carpenter when
/// the colony has nothing to build and another carpenter.
fn is_expert_retired(game: &Game, plan: &Plan, specialty: i16) -> bool {
    match specialty {
        PREACHER => is_independence_declared(game),
        _ => has_nothing_to_build(game) && count_of(&plan.specialty_counts, CARPENTER) > 1,
    }
}

fn retire_expert(
    game: &mut Game,
    plan: &mut Plan,
    placing: &mut Placing,
    person: i16,
    specialty: i16,
) {
    placing.specialties[planned_person(person)] = COLONIST_FROM_DOCKS;
    set_specialty(game, person, COLONIST_FROM_DOCKS);
    *slot_of(&mut plan.specialty_counts, specialty) -= 1;
}

fn is_lumber_at_hand(game: &Game) -> bool {
    let lumber = stock(game, LUMBER).wrapping_add(production(game, LUMBER));
    shortfall(game, LUMBER) == 0 && lumber != 0
}

fn is_input_at_hand(game: &Game, specialty: i16) -> bool {
    let input = i16::from(game.goods_input[tally_entry(specialty)]);
    shortfall(game, input) == 0 && (stock(game, input) > 0 || production(game, input) != 0)
}

/// Everyone left put to the job in a building that scores best for the colony, or on a
/// field when a field scores as well; one who brings in nothing there becomes a carpenter,
/// or a preacher where a church has room and lumber is to spare.
fn place_the_rest<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    placing: &mut Placing,
) {
    let mut input_in_hand = None;
    for person in 0..people(game) {
        if placing.is_placed(person) {
            continue;
        }
        hands.preassign(game, person, FIGURES_ONLY);
        let (best_score, best_job) =
            best_job_in_a_building(game, hands, plan, placing, person, &mut input_in_hand);
        hands.set_job(game, person, UNPLACED);
        if game.best_job_score >= best_score {
            hands.preassign(game, person, ANY_FIELD_JOB);
            if game.best_job_amount == 0 {
                let job = if has_building(game, CHURCH) == 0
                    || !cargo_free(game, LUMBER)
                    || count_of(&placing.job_counts, PREACHER) >= MOST_IN_A_BUILDING
                {
                    CARPENTER
                } else {
                    PREACHER
                };
                put_to_work(game, hands, placing, person, job);
            }
        } else {
            put_to_work(game, hands, placing, person, best_job);
        }
        compute_colony_yield(game);
    }
}

fn put_to_work<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    placing: &mut Placing,
    person: i16,
    job: i16,
) {
    hands.set_job(game, person, job);
    *slot_of(&mut placing.job_counts, job) += 1;
}

/// The job in a building a colonist scores best at, tried at each open job with room, and
/// its score: what he would make, no more than the colony has of the job's input, weighed
/// by what it is worth. `input_in_hand` is kept from one job tried to the next, and from
/// one colonist to the next.
fn best_job_in_a_building<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    placing: &Placing,
    person: i16,
    input_in_hand: &mut Option<i16>,
) -> (i16, i16) {
    let mut best_score = 0;
    let mut best_job = CARPENTER;
    for job in DISTILLER..TEACHER {
        if placing.is_job_closed(job) || count_of(&placing.job_counts, job) >= MOST_IN_A_BUILDING {
            continue;
        }
        hands.set_job(game, person, job);
        let input = input_of_job(game, job);
        if input >= 0 {
            let in_hand = production(game, input)
                .wrapping_add(stock(game, input))
                .wrapping_sub(consumption(game, input));
            if in_hand < 0 {
                *input_in_hand = Some(in_hand);
                continue;
            }
            *input_in_hand = Some(in_hand.max(1));
        }
        // BUG(1995) B138: a job with no input is held to the input counted for a job tried
        // before it.
        let held_to = input_in_hand.unwrap_or_else(|| {
            panic!("{ROUTINE} holds job {job} to an input no job before it counted")
        });
        let made = compute_colonist_yield(game, person);
        let amount = min_int_1018_b329(made.amount, held_to);
        let weight = weight_of_goods(game, plan, job, made.good);
        let score = (amount << SCORE_SHIFT)
            .wrapping_add(SCORE_BASE)
            .wrapping_mul(weight);
        if score > best_score {
            best_score = score;
            best_job = job;
        }
    }
    (best_score, best_job)
}

fn input_of_job(game: &Game, job: i16) -> i16 {
    match job {
        GUNSMITH => TOOLS,
        CARPENTER => LUMBER,
        _ => i16::from(game.paired_jobs[job as usize]),
    }
}

/// What a good is worth to the colony: hammers, crosses and bells by how much the colony
/// wants them; goods by what they sell for over their input; tools and muskets more, and
/// twice that once war is near for a power ranked no better than the player's.
fn weight_of_goods(game: &Game, plan: &Plan, job: i16, goods: i16) -> i16 {
    if goods >= FIRST_GOODS_NOT_CARRIED {
        let made = production(game, goods);
        return match job {
            STATESMAN => statesman_weight(game, plan, made),
            CARPENTER => carpenter_weight(game, made),
            PREACHER => preacher_weight(game, made),
            _ => WEIGHT_OF_HAMMERS_CROSSES_AND_BELLS,
        };
    }
    let owner = colony_owner(game);
    let mut weight = i16::from(goods_value(game, owner, goods));
    if goods == TOOLS || goods == MUSKETS {
        weight = weight.wrapping_add(TOOLS_AND_MUSKETS_BONUS);
        if game.header.turn_counter() >= TURN_FOR_ARMS && !is_ranked_above_the_player(game, plan) {
            weight = weight.wrapping_add(weight);
        }
    } else {
        weight = weight.wrapping_sub(i16::from(input_value(game, owner, goods)));
    }
    weight
}

fn rank(game: &Game, nation: i16) -> u16 {
    game.standings.ranks[power_entry(nation)]
}

/// Whether the colony's power stands behind the player's: its rank is the greater number.
fn is_ranked_below_the_player(game: &Game, plan: &Plan) -> bool {
    rank(game, plan.nation) > rank(game, game.header.player_nation())
}

fn is_ranked_above_the_player(game: &Game, plan: &Plan) -> bool {
    rank(game, plan.nation) < rank(game, game.header.player_nation())
}

/// Statesmen are wanted for the Tories to win over, the printing press, the capitol and
/// Jefferson; more as the years go on, none before 1540 or after independence, fewer in
/// small colonies, in a power behind the player and in one already independent.
fn statesman_weight(game: &Game, plan: &Plan, bells_made: i16) -> i16 {
    let colony = current_colony(game);
    let mut weight = WEIGHT_OF_HAMMERS_CROSSES_AND_BELLS;
    weight = weight.wrapping_add(plan.tories);
    weight = weight.wrapping_add(STATESMAN_WEIGHT);
    weight = weight.wrapping_add(building_level(game, PRINTING_PRESS) << 2);
    weight = weight.wrapping_add(i16::from(colony.capitol_level()) << 2);
    if plan.tories >= TORIES_FOR_A_DOUBLED_WEIGHT {
        weight = weight.wrapping_add(weight);
    }
    if has_father(&game.nations, colony_owner(game), THOMAS_JEFFERSON) {
        weight = weight.wrapping_mul(2);
    }
    let year = game.header.year();
    if year < YEAR_STATESMEN_START {
        weight = 0;
    }
    if year > YEAR_STATESMEN_DOUBLE {
        weight = weight.wrapping_mul(2);
    }
    if year > YEAR_STATESMEN_DOUBLE_AGAIN {
        weight = weight.wrapping_mul(2);
    }
    if is_independence_declared(game) {
        weight = 0;
    }
    if population(game) <= PEOPLE_FOR_STATESMEN {
        weight >>= 1;
    }
    if population(game) < PEOPLE_FOR_MORE_STATESMEN {
        weight >>= 1;
    }
    if is_ranked_below_the_player(game, plan) {
        weight >>= 1;
    }
    if is_ranked_above_the_player(game, plan) {
        weight = weight.wrapping_add(weight);
    }
    if current_nation_byte(game, nation::FLAGS_OFFSET) & nation::INDEPENDENT_FLAG != 0 {
        weight >>= 1;
    }
    weight = weight.wrapping_sub(bells_made);
    minimax(weight, LEAST_WEIGHT, MOST_WEIGHT)
}

/// Carpenters are wanted less the more hammers are made, and less again with nothing to
/// build.
fn carpenter_weight(game: &Game, hammers_made: i16) -> i16 {
    let fewer = (hammers_made as u16 / HAMMERS_FOR_LESS_WEIGHT) as i16;
    let mut weight = CARPENTER_WEIGHT.wrapping_sub(fewer);
    if has_nothing_to_build(game) {
        weight >>= 1;
    }
    max_int_1018_b34f(LEAST_WEIGHT, weight)
}

/// Preachers are wanted less as the game goes on and the more crosses are made.
fn preacher_weight(game: &Game, crosses_made: i16) -> i16 {
    let mut weight = WEIGHT_OF_HAMMERS_CROSSES_AND_BELLS.wrapping_add(PREACHER_WEIGHT);
    weight = weight.wrapping_sub(game.header.turn_counter() / TURNS_FOR_LESS_PREACHING);
    weight = weight.wrapping_sub((crosses_made as u16 >> 1) as i16);
    max_int_1018_b34f(LEAST_WEIGHT, weight)
}

/// Stage eight: what the colony builds, the first in the chain of its wants that the
/// colony cannot yet have. Gives whether a farmer or fisherman is wanted.
fn choose_what_to_build<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    placing: &Placing,
) -> bool {
    let colony = current_colony_mut(game);
    colony.set_ai_plan_flags(colony.ai_plan_flags() & !NOTHING_TO_BUILD);
    colony.set_construction_item(NOTHING_BUILT);
    let schooling = experts_and_their_rank(game, placing);
    let farmers = placing.farmers;
    let wants_food = ((people(game) >> 1) < farmers && farmers > 1) || shortfall(game, FOOD) != 0;
    let unworkable = plan.survey.unworkable;
    let wants_docks =
        people(game) >= plan.tiles.wrapping_sub(unworkable) || (unworkable != 0 && wants_food);
    if wants_docks && !try_to_build(game, DOCKS) {
        return false;
    }
    build_by_the_colony_wants(game, hands, plan, schooling);
    wants_food
}

#[derive(Clone, Copy)]
struct Schooling {
    experts: i16,
    highest_rank: i16,
}

/// The colony's experts, with those on its square, and the highest rank of school one of
/// them could teach in.
fn experts_and_their_rank(game: &Game, placing: &Placing) -> Schooling {
    let mut schooling = Schooling {
        experts: 0,
        highest_rank: 0,
    };
    for person in 0..people_with_the_square(game) {
        let specialty = if person < people(game) {
            placing.specialty(person)
        } else {
            get_specialty(game, person)
        };
        if !any_spec(specialty) {
            continue;
        }
        schooling.experts += 1;
        let rank = school_of(game, specialty) % SCHOOL_RANKS;
        schooling.highest_rank = max_int_1018_b34f(schooling.highest_rank, rank);
    }
    schooling
}

fn school_of(game: &Game, specialty: i16) -> i16 {
    let position = i32::from(specialty) * SPECIALTY_RECORD_BYTES as i32 + SCHOOL_OFFSET as i32;
    table_i16(&game.specialties, position, ROUTINE)
}

/// The chain of wants after the docks, each tried until one takes the colony's
/// construction.
fn build_by_the_colony_wants<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    schooling: Schooling,
) {
    if !try_to_build(game, STOCKADE) {
        return;
    }
    if stock(game, HORSES) >= HORSES_FOR_STABLES && !try_to_build(game, STABLES) {
        return;
    }
    if population(game) < PEOPLE_FOR_BUILDINGS {
        mark_nothing_to_build(game);
        return;
    }
    if !build_for_a_colony_under_way(game, plan, schooling) {
        return;
    }
    if !build_for_a_larger_colony(game, schooling) {
        return;
    }
    build_for_a_large_colony(game, hands, plan, schooling);
}

fn warehouses_wanted(game: &Game) -> u8 {
    (population(game) / PEOPLE_FOR_A_WAREHOUSE) as u8
}

/// The wants of a colony of four or more: a warehouse, the custom house, a wagon train for
/// the natives, a school, an armory, a church, the lumber mill, the fort, a blacksmith and
/// more warehouses. Whether the chain goes on.
fn build_for_a_colony_under_way(game: &mut Game, plan: &Plan, schooling: Schooling) -> bool {
    let warehouses = current_colony(game).warehouse_level();
    if warehouses < warehouses_wanted(game)
        && warehouses < 1
        && !try_to_build(game, WAREHOUSE_EXPANSION)
    {
        return false;
    }
    if wants_a_custom_house(game, plan) && !try_to_build(game, CUSTOM_HOUSE) {
        return false;
    }
    if wants_a_wagon_train_for_the_natives(game, plan) {
        order_built(game, WAGON_TRAIN_ORDER);
        return false;
    }
    if schooling.highest_rank >= SCHOOLHOUSE_RANK
        && people(game).wrapping_add(schooling.experts) >= PEOPLE_FOR_A_SCHOOL
        && !try_to_build(game, SCHOOLHOUSE)
    {
        return false;
    }
    if population(game) < PEOPLE_FOR_AN_ARMORY {
        mark_nothing_to_build(game);
    }
    if wants_an_armory(game, plan) && !try_to_build(game, ARMORY) {
        return false;
    }
    if count_of(&plan.specialty_counts, PREACHER) != 0 && !try_to_build(game, CHURCH) {
        return false;
    }
    if !try_to_build(game, LUMBER_MILL) || !try_to_build(game, FORT) {
        return false;
    }
    if wants_a_blacksmith(game, plan) && !try_to_build(game, BLACKSMITHS_SHOP) {
        return false;
    }
    let warehouses = current_colony(game).warehouse_level();
    !(warehouses < warehouses_wanted(game) && !try_to_build(game, WAREHOUSE_EXPANSION))
}

fn wants_a_custom_house(game: &Game, plan: &Plan) -> bool {
    if population(game) < PEOPLE_FOR_A_CUSTOM_HOUSE {
        return false;
    }
    let armed_ships = &game.standings.armed_ship_counts;
    let is_outgunned = || {
        let player_ships = i16::from(armed_ships[power_entry(game.header.player_nation())]);
        let own_ships = i16::from(armed_ships[power_entry(plan.nation)]);
        player_ships.wrapping_sub(ARMED_SHIPS_AHEAD) > own_ships
    };
    has_ai_flag(game, BESIEGED_OR_BLOCKADED)
        || is_outgunned()
        || population(game) >= PEOPLE_FOR_A_BUSY_PORT
}

/// Whether the colony builds a wagon train to trade with the natives: among a tribe it does
/// not yet trade with and that is not unfriendly, before 1600, with no enemy beside it.
fn wants_a_wagon_train_for_the_natives(game: &Game, plan: &Plan) -> bool {
    !has_status(game, TRADES_WITH_NATIVES_STATUS)
        && game.header.year() < YEAR_NATIVES_STOP_MATTERING
        && game.regions.flags[region_entry(plan.region)] & NATIVE_SETTLEMENT_IN_REGION != 0
        && pissed(&game.tribes, game.current.tribe_requested, plan.nation)
            < ANGER_OF_AN_UNFRIENDLY_TRIBE
        && plan.adjacent_threats == 0
}

fn wants_an_armory(game: &Game, plan: &Plan) -> bool {
    let musket_value = i16::from(goods_value(game, plan.nation, MUSKETS));
    let is_time_for_arms = musket_value.wrapping_add(i16::from(game.header.difficulty() >> 1))
        >= MUSKET_VALUE_FOR_AN_ARMORY
        || game.header.turn_counter() > TURN_FOR_AN_ARMORY;
    let has_tools_coming =
        || stock(game, TOOLS) >= TOOLS_FOR_AN_ARMORY || production(game, TOOLS) != 0;
    (is_time_for_arms && population(game) >= PEOPLE_FOR_AN_ARMORY && has_tools_coming())
        || count_of(&plan.specialty_counts, GUNSMITH) != 0
}

fn wants_a_blacksmith(game: &Game, plan: &Plan) -> bool {
    goods_value(game, plan.nation, MUSKETS) >= MUSKET_VALUE_FOR_A_BLACKSMITH
        && population(game) >= PEOPLE_FOR_BUILDINGS
        && (stock(game, ORE) >= ORE_FOR_A_BLACKSMITH || production(game, ORE) != 0)
}

/// The wants once the colony makes bells, then a college. Whether the chain goes on past a
/// colony too small for more.
fn build_for_a_larger_colony(game: &mut Game, schooling: Schooling) -> bool {
    let bells = production(game, BELLS) as u16;
    if bells >= BELLS_FOR_A_NEWSPAPER && !try_to_build(game, NEWSPAPER) {
        return false;
    }
    if bells >= BELLS_FOR_A_NEWSPAPER_AGAIN && !try_to_build(game, NEWSPAPER) {
        return false;
    }
    if schooling.highest_rank >= COLLEGE_RANK
        && people(game).wrapping_add(schooling.experts) >= PEOPLE_FOR_A_COLLEGE
        && !try_to_build(game, COLLEGE)
    {
        return false;
    }
    if population(game) < PEOPLE_FOR_A_LARGE_COLONY {
        mark_nothing_to_build(game);
        return false;
    }
    true
}

/// The wants of a colony of eight or more: a university, the church, the fortress, a
/// shipyard and ships, artillery, the next building of each line of trade, the cathedral,
/// more ships, and an armory, an arsenal or artillery; or nothing at all.
fn build_for_a_large_colony<H: LandingHost>(
    game: &mut Game,
    hands: &mut Hands<H>,
    plan: &Plan,
    schooling: Schooling,
) {
    if schooling.highest_rank >= UNIVERSITY_RANK
        && people(game).wrapping_add(schooling.experts) >= PEOPLE_FOR_A_UNIVERSITY
        && !try_to_build(game, UNIVERSITY)
    {
        return;
    }
    if !try_to_build(game, CHURCH) {
        return;
    }
    if population(game) >= PEOPLE_FOR_A_FORTRESS && !try_to_build(game, FORTRESS) {
        return;
    }
    let has_a_top_building = has_a_line_built_up(game);
    if has_a_top_building && has_status(game, PORT_STATUS) && !build_a_navy(game, plan) {
        return;
    }
    let artillery = artillery_counted(game, hands, plan);
    if has_a_top_building && (artillery == 0 || plan.soldiers == 0) {
        if stock(game, TOOLS) != 0 && !try_to_build(game, ARMORY) {
            return;
        }
        order_built(game, ARTILLERY_ORDER);
        return;
    }
    if !build_up_the_lines_of_trade(game) || !try_to_build(game, CATHEDRAL) {
        return;
    }
    if has_building(game, SHIPYARD) != 0 && !build_more_ships(game, plan) {
        return;
    }
    if population(game) < PEOPLE_OF_A_SMALL_COLONY_BELOW {
        let colony = current_colony_mut(game);
        colony.set_status(colony.status() | SMALL_COLONY_STATUS);
    }
    if artillery < ARTILLERY_WANTED {
        if !try_to_build(game, ARMORY) {
            return;
        }
        if production(game, MUSKETS) != 0 && !try_to_build(game, ARSENAL) {
            return;
        }
        order_built(game, ARTILLERY_ORDER);
        return;
    }
    current_colony_mut(game).set_construction_item(NOTHING_BUILT);
    mark_nothing_to_build(game);
}

fn order_built(game: &mut Game, order: i16) {
    let item = build_me_a(game, order);
    current_colony_mut(game).set_construction_item(item as u8);
}

/// Whether one of the lines of trade has its top building.
fn has_a_line_built_up(game: &Game) -> bool {
    game.build_needs
        .iter()
        .any(|need| building_level(game, i16::from(need.building())) == TOP_LEVEL)
}

/// The next building of each line of trade that the colony's goods call for, the last line
/// first. Whether the chain goes on.
fn build_up_the_lines_of_trade(game: &mut Game) -> bool {
    for need in (0..BUILD_NEED_COUNT).rev() {
        if needs_a_building(game, need as i16) {
            let line = i16::from(game.build_needs[need].building());
            let next = top_building(game, line);
            if !try_to_build(game, next) {
                return false;
            }
        }
    }
    true
}

/// A port's shipyard, then a galleon when the power's people outgrow its holds, a
/// privateer while it has few armed ships, or a frigate. Whether the chain goes on.
fn build_a_navy(game: &mut Game, plan: &Plan) -> bool {
    if !try_to_build(game, SHIPYARD) {
        return false;
    }
    if has_building(game, SHIPYARD) == 0 {
        return true;
    }
    let power = power_entry(plan.nation);
    let standings = &game.standings;
    let holds_wanted =
        i16::from(standings.populations[power] >> 1) + i16::from(standings.colony_counts[power]);
    let armed_ships = standings.armed_ship_counts[power];
    let frigates = standings.unit_tallies[power][usize::from(UnitKind::FRIGATE.0)];
    let order = if holds_wanted >= i16::from(standings.cargo_capacities[power]) {
        GALLEON_ORDER
    } else if (frigates > 0 || armed_ships == 0) && armed_ships < MOST_ARMED_SHIPS_WANTED {
        PRIVATEER_ORDER
    } else if frigates < 1 {
        FRIGATE_ORDER
    } else {
        return true;
    };
    order_built(game, order);
    false
}

/// Galleons up to one for each armed ship, up to eight, then frigates up to eight armed
/// ships. Whether the chain goes on.
fn build_more_ships(game: &mut Game, plan: &Plan) -> bool {
    let power = power_entry(plan.nation);
    let armed_ships = game.standings.armed_ship_counts[power];
    let galleons = game.standings.unit_tallies[power][usize::from(UnitKind::GALLEON.0)];
    let order =
        if min_int_1018_b329(MOST_GALLEONS_WANTED, i16::from(armed_ships)) > i16::from(galleons) {
            GALLEON_ORDER
        } else if armed_ships < MOST_ARMED_SHIPS_BUILT {
            FRIGATE_ORDER
        } else {
            return true;
        };
    order_built(game, order);
    false
}

/// The artillery on the square the routine's column and row were left at.
fn artillery_counted<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>, plan: &Plan) -> i16 {
    // BUG(1995) B136: the square is the last field looked at, not the colony's own.
    let mut artillery = 0;
    let mut unit = hands.top_unit(game, plan.last_square);
    while unit >= 0 {
        if game.units.records[unit as usize].kind() == UnitKind::ARTILLERY {
            artillery += 1;
        }
        unit = next_unit(&game.units, unit);
    }
    artillery
}

/// Stage nine: with a school standing and the colony idle long enough for its level, one
/// colonist without a trade, or working at another, is taught: a farmer or fisherman in a
/// small colony short of them, or the trade of a line of buildings that makes its goods
/// with no expert at it, or else the job he does.
fn train_a_colonist(game: &mut Game, plan: &Plan, placing: &Placing) {
    let school_level = building_level(game, SCHOOLHOUSE);
    let turns_needed = (i16::from(school_level == TOP_LEVEL) + school_level) << SCHOOL_TURNS_SHIFT;
    if school_level == 0 || current_colony(game).ai_idle_turns() < turns_needed as i8 {
        return;
    }
    let mut taught = None;
    if population(game) < PEOPLE_FOR_NO_FOOD_TEACHING && placing.farm_experts <= placing.farmers {
        taught = Some(if specialty_count(game, FISHERMAN) < plan.survey.water {
            FISHERMAN
        } else {
            FARMER
        });
    }
    for need in 0..BUILD_NEED_COUNT {
        if is_line_short_of_its_expert(game, plan, need) {
            // BUG(1995) B137: the speciality taught is the line's number, not its expert's.
            taught = Some(need as i16);
        }
    }
    let pupils = pupils(game);
    if pupils.is_empty() {
        return;
    }
    let pick = rand_range(&mut game.random, 0, pupils.len() as i16 - 1);
    let pupil = pupils[pick as usize];
    let specialty = taught.unwrap_or_else(|| get_job(game, pupil));
    set_specialty(game, pupil, specialty);
    current_colony_mut(game).set_ai_idle_turns(0);
}

/// Whether a line of trade stands built up, makes its goods and has none of its experts.
fn is_line_short_of_its_expert(game: &Game, plan: &Plan, need: usize) -> bool {
    let build_need = game.build_needs[need];
    let building = i16::from(build_need.building());
    let level_needed = if building == ARMORY {
        ARMORY_LEVEL_FOR_TEACHING
    } else {
        LEVEL_FOR_TEACHING
    };
    building_level(game, building) >= level_needed
        && production(game, i16::from(build_need.goods())) != 0
        && count_of(&plan.specialty_counts, i16::from(build_need.expert_job())) == 0
}

/// The people, with those on the colony's square, who may be taught: those without a
/// trade, and those working at another than their own, converts left out, up to 25.
fn pupils(game: &Game) -> Vec<i16> {
    let mut pupils = Vec::new();
    for person in 0..people_with_the_square(game) {
        let job = get_job(game, person);
        let specialty = get_specialty(game, person);
        let may_learn = !any_spec(specialty) || (specialty != job && job != COLONIST);
        if may_learn && specialty != CONVERT && pupils.len() < MOST_PUPILS {
            pupils.push(person);
        }
    }
    pupils
}

/// While the tax is low and the power can pay the price of the first speciality, a plain
/// colonist becomes a fisherman where docks stand and there is none, or else a farmer where
/// there is none, and the crown raises the tax.
fn buy_a_food_expert<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>) {
    let tax = current_nation_byte(game, nation::TAX_OFFSET) as i8;
    let price_checked = i32::from(specialty_price(game, PRICE_CHECKED));
    if tax > MOST_TAX_FOR_A_PURCHASE || price_checked > treasury(game) {
        return;
    }
    let mut experts = 0;
    let mut pick: i16 = -1;
    for person in 0..people(game) {
        let specialty = get_specialty(game, person);
        if specialty == FARMER {
            experts |= HAS_A_FARMER;
        }
        if specialty == FISHERMAN {
            experts |= HAS_A_FISHERMAN;
        }
        if !any_spec(specialty) && specialty != CONVERT {
            pick = person;
        }
    }
    if pick < 0 {
        return;
    }
    let bought = if experts & HAS_A_FISHERMAN == 0 && has_building(game, DOCKS) != 0 {
        FISHERMAN
    } else if experts & HAS_A_FARMER == 0 {
        FARMER
    } else {
        return;
    };
    set_specialty(game, pick, bought);
    // BUG(1995) B16: the price paid is the one at the colonist's number.
    let price = specialty_price(game, pick);
    pay(game, i32::from(price));
    let (report, fonts) = (&mut *hands.windows.report, hands.windows.fonts);
    raise_taxes(
        game,
        hands.host,
        hands.controls,
        report,
        KING_TAX_TEXT,
        TAX_RAISE,
        fonts,
    );
}

/// The price in the specialities' table at a number. For a number past the table it is
/// read from the founding fathers' table, which follows it, as the original does.
fn specialty_price(game: &Game, specialty: i16) -> i16 {
    let position = i32::from(specialty) * SPECIALTY_RECORD_BYTES as i32 + PRICE_OFFSET as i32;
    let specialties_bytes = (SPECIALTY_COUNT * SPECIALTY_RECORD_BYTES) as i32;
    if position < specialties_bytes {
        table_i16(&game.specialties, position, ROUTINE)
    } else {
        table_i16(&game.fathers, position - specialties_bytes, ROUTINE)
    }
}

/// With hardly any horses after the first forty turns, a pair bought for ten gold where
/// the kind of the top unit on the colony's square has holds.
fn buy_horses<H: LandingHost>(game: &mut Game, hands: &mut Hands<H>) {
    if stock(game, HORSES) >= HORSES_KEPT || game.header.turn_counter() < TURN_FOR_HORSES {
        return;
    }
    let top = hands.top_unit(game, colony_square(game));
    let kind = unit_record(game, top).kind();
    let holds = unit_type_byte(&game.unit_types, kind, HOLDS_OFFSET, ROUTINE);
    if holds > 0 && treasury(game) >= HORSES_PRICE {
        pay(game, HORSES_PRICE);
        current_colony_mut(game).set_stock(HORSES as usize, HORSES_KEPT);
    }
}

fn unit_record(game: &Game, unit: i16) -> Unit {
    if unit < 0 {
        // BUG(1995) B139: with no unit on the colony's square, the kind read is unit -1's,
        // the last bytes of the colony table.
        return unit_before_the_table(&game.colonies);
    }
    game.units.records[unit as usize]
}
