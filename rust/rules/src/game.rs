//! The whole state of one game: the original's global data as a single value.

use crate::building::{Building, BuildingTable};
use crate::colony::{Colony, ColonyTable, COLONY_TABLE_CAPACITY};
use crate::colony_facts::{JobOfBuildingTable, BUILDING_COUNT};
use crate::colony_fields::ColonyFieldOffsets;
use crate::colony_production::{BuildingOfJobTable, JOB_WITH_BUILDING_COUNT};
use crate::combat_strength::CombatSides;
use crate::current::CurrentRecords;
use crate::expansion::{LeaderTraits, LeaderTraitsTable, NationCensus};
use crate::goods::{Goods, GoodsTable, GOODS_COUNT};
use crate::map::MapSize;
use crate::map_planes::MapPlanes;
use crate::message_slots::MessageSlots;
use crate::names::{
    MiscWordTable, NationAdjectiveTable, TextNumber, TribeName, TribeNameTable, MISC_WORD_COUNT,
};
use crate::nation::{Nation, NationTable, NationText, NationTextTable, EUROPEAN_NATION_COUNT};
use crate::random::RandomGenerator;
use crate::record::read_i16;
use crate::route::{Route, RouteTable, ROUTE_TABLE_CAPACITY};
use crate::settlement::{Settlement, SettlementTable, SETTLEMENT_TABLE_CAPACITY};
use crate::text::TextPool;
use crate::tribe::{Tribe, TribeTable, TRIBE_COUNT};
use crate::unit_table::UnitTable;
use crate::unit_type::{UnitType, UnitTypeJob, UnitTypeJobTable, UnitTypeTable, UNIT_TYPE_COUNT};

pub const GAME_HEADER_BYTES: usize = 142;

const TURN_NATION_OFFSET: usize = 20;
const GAME_FLAGS_OFFSET: usize = 2;
const VIEW_NATION_OFFSET: usize = 22;
const PLAYER_NATION_OFFSET: usize = 24;
const SETTLEMENT_COUNT_OFFSET: usize = 26;
const UNIT_COUNT_OFFSET: usize = 28;
const COLONY_COUNT_OFFSET: usize = 30;
const MOTHER_COUNTRY_OFFSET: usize = 82;

/// The game's own record of itself: the turn, the options, and how many of each thing exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameHeader(pub [u8; GAME_HEADER_BYTES]);

impl GameHeader {
    pub const BLANK: GameHeader = GameHeader([0; GAME_HEADER_BYTES]);

    /// The nation whose turn it is.
    pub fn turn_nation(&self) -> i16 {
        read_i16(&self.0, TURN_NATION_OFFSET)
    }

    /// One bit for each thing that has happened in the game once and for all.
    pub fn game_flags(&self) -> i16 {
        read_i16(&self.0, GAME_FLAGS_OFFSET)
    }

    /// The nation whose view of the map is on screen.
    pub fn view_nation(&self) -> i16 {
        read_i16(&self.0, VIEW_NATION_OFFSET)
    }

    /// The nation the person at the keyboard plays.
    pub fn player_nation(&self) -> i16 {
        read_i16(&self.0, PLAYER_NATION_OFFSET)
    }

    pub fn settlement_count(&self) -> i16 {
        read_i16(&self.0, SETTLEMENT_COUNT_OFFSET)
    }

    pub fn unit_count(&self) -> i16 {
        read_i16(&self.0, UNIT_COUNT_OFFSET)
    }

    pub fn colony_count(&self) -> i16 {
        read_i16(&self.0, COLONY_COUNT_OFFSET)
    }

    /// The nation the player's colonies rebel against.
    pub fn mother_country(&self) -> i16 {
        read_i16(&self.0, MOTHER_COUNTRY_OFFSET)
    }
}

#[derive(Clone)]
pub struct Game {
    pub header: GameHeader,
    pub map_size: MapSize,
    pub map_planes: MapPlanes,
    pub map_mode: i16,
    pub units: UnitTable,
    pub unit_types: UnitTypeTable,
    pub unit_type_jobs: UnitTypeJobTable,
    pub colonies: ColonyTable,
    pub nations: NationTable,
    pub nation_texts: NationTextTable,
    pub tribes: TribeTable,
    pub settlements: SettlementTable,
    pub routes: RouteTable,
    pub job_of_building: JobOfBuildingTable,
    pub building_of_job: BuildingOfJobTable,
    pub buildings: BuildingTable,
    pub goods: GoodsTable,
    pub colony_field_offsets: ColonyFieldOffsets,
    pub leader_traits: LeaderTraitsTable,
    pub nation_census: NationCensus,
    pub random: RandomGenerator,
    pub combat: CombatSides,
    pub current: CurrentRecords,
    /// The top of the chain of units on the square the colony routines are working on.
    pub colony_square_first_unit: i16,
    /// How much the cargo slot that `find_cargo` last found holds.
    pub found_cargo_amount: i16,
    pub text_pool: TextPool,
    pub tribe_names: TribeNameTable,
    pub nation_adjectives: NationAdjectiveTable,
    pub misc_words: MiscWordTable,
    pub message_slots: MessageSlots,
}

impl Game {
    /// A game with every record zeroed, as the original's data is before a game is set up.
    pub fn blank() -> Game {
        Game {
            header: GameHeader::BLANK,
            map_size: MapSize {
                width: 0,
                height: 0,
            },
            map_planes: MapPlanes::empty(),
            map_mode: 0,
            units: UnitTable::empty(),
            unit_types: [UnitType::BLANK; UNIT_TYPE_COUNT],
            unit_type_jobs: [UnitTypeJob::BLANK; UNIT_TYPE_COUNT],
            colonies: [Colony::BLANK; COLONY_TABLE_CAPACITY],
            nations: [Nation::BLANK; EUROPEAN_NATION_COUNT as usize],
            nation_texts: [NationText::BLANK; EUROPEAN_NATION_COUNT as usize],
            tribes: [Tribe::BLANK; TRIBE_COUNT],
            settlements: [Settlement::BLANK; SETTLEMENT_TABLE_CAPACITY],
            routes: [Route::BLANK; ROUTE_TABLE_CAPACITY],
            job_of_building: [0; BUILDING_COUNT as usize],
            building_of_job: [0; JOB_WITH_BUILDING_COUNT as usize],
            buildings: [Building::BLANK; BUILDING_COUNT as usize],
            goods: [Goods::BLANK; GOODS_COUNT],
            colony_field_offsets: ColonyFieldOffsets::BLANK,
            leader_traits: [LeaderTraits::BLANK; EUROPEAN_NATION_COUNT as usize],
            nation_census: NationCensus::BLANK,
            random: RandomGenerator::seeded_with(0),
            combat: CombatSides::NOTHING_NOTED,
            current: CurrentRecords::NONE_CHOSEN,
            colony_square_first_unit: 0,
            found_cargo_amount: 0,
            text_pool: TextPool::empty(),
            tribe_names: [TribeName::BLANK; TRIBE_COUNT],
            nation_adjectives: [TextNumber::BLANK; EUROPEAN_NATION_COUNT as usize],
            misc_words: [TextNumber::BLANK; MISC_WORD_COUNT],
            message_slots: MessageSlots::EMPTY,
        }
    }
}
