//! The whole state of one game: the original's global data as a single value.

use crate::about_credits::CreditSteps;
use crate::building::{Building, BuildingTable};
use crate::byte_order::{NationTripleTable, NATION_TRIPLE_BYTES};
use crate::cash_flow::{
    BuildNeed, BuildNeedTable, CashFlow, GoodsInputs, BUILD_NEED_COUNT, TALLIED_GOODS_COUNT,
};
use crate::child_window::OwnMessage;
use crate::colonist::{Specialty, SpecialtyTable, SPECIALTY_COUNT};
use crate::colony::{Colony, ColonyTable, COLONY_TABLE_CAPACITY};
use crate::colony_building_site::SiteKindLayout;
use crate::colony_facts::{
    BuildingOfJobTable, JobOfBuildingTable, BUILDING_COUNT, BUILDING_JOB_COUNT,
};
use crate::colony_fields::{FieldsReached, MAP_STATUS_COUNT};
use crate::colony_rows::SLOT_KINDS;
use crate::combat_strength::CombatSides;
use crate::congress_hall::FatherSeats;
use crate::control_look::ControlLook;
use crate::current::CurrentRecords;
use crate::data_words::{DataTables, DataWords};
use crate::directions::StepTables;
use crate::drawing::{Fonts, Port, Sprite};
use crate::drawn_icons::IconGrid;
use crate::drawn_square::DrawnSquares;
use crate::event_table::EventTable;
use crate::far_pointer::FarPointer;
use crate::fathers::{Father, FatherTable, FATHER_COUNT};
use crate::field_assignment::{PairedJobTable, PAIRED_JOB_COUNT};
use crate::file_names::DataFolder;
use crate::game_brains::GameBrains;
use crate::held_text_lines::HeldTextLines;
use crate::icon_drag::IconDrag;
use crate::indicators::{Indicator, INDICATOR_COUNT};
use crate::leader::{LeaderTraits, LEADER_TRAITS_BYTES};
use crate::map::MapSize;
use crate::map::{CoarseGrid, COARSE_GRID_COLUMNS, COARSE_GRID_ROWS};
use crate::map_file::MAP_FILE_NAME_BYTES;
use crate::map_making::{BrushBounds, WORLD_OPTION_COUNT};
use crate::map_pictures::{MapArt, MapDrawing};
use crate::map_planes::MapPlanes;
use crate::map_view::{MapCursor, MapView};
use crate::map_window::MapWindowObject;
use crate::market::{GoodsTrade, GoodsTradeTable, GOODS_KIND_COUNT};
use crate::message_arguments::MessageArguments;
use crate::message_buffer::MessageBuffer;
use crate::mini_window::MiniMapLayout;
use crate::named_lines::DISPLAY_NAME_BYTES;
use crate::nation::{Nation, NationTable, NationText, NationTextTable, EUROPEAN_NATION_COUNT};
use crate::nation_census::SiegeTally;
use crate::nation_words::{
    MiscWords, NationAdjectives, TribeWords, TribeWordsTable, MISC_WORD_COUNT,
};
use crate::native_trade::VillagePrices;
use crate::orders_menu::ORDER_COUNT;
use crate::path_search::PathSearch;
use crate::pedia_entries::PEDIA_WORD_COUNT;
use crate::pickup::{Pickup, PickupTable, PICKUP_COUNT};
use crate::popup_labels::{DEFAULT_POPUP_LABELS, POPUP_LABEL_COUNT};
use crate::production_row::ProductionRow;
use crate::purchase::{Purchase, PurchaseTable, PURCHASE_COUNT};
use crate::random::RandomGenerator;
use crate::ranking::Standings;
use crate::record::{read_i16, write_i16};
use crate::regions::{RegionCensus, REGION_COUNT};
use crate::resources::{TerrainBonuses, TERRAIN_BONUS_COUNT};
use crate::route::{Route, RouteTable, ROUTE_TABLE_CAPACITY};
use crate::screen_area::Point;
use crate::settlement::{Settlement, SettlementTable, SETTLEMENT_TABLE_CAPACITY};
use crate::sketch::Sketch;
use crate::strategy::{Plan, PlanTable, StrategyTable, PLAN_COUNT, STRATEGY_COUNT};
use crate::string_lists::LOADED_STRING_BYTES;
use crate::terrain::{TerrainFacts, TerrainFactsTable, TERRAIN_FACTS_COUNT};
use crate::text::{TextPlace, TextPool};
use crate::text_reader::TextReader;
use crate::tribe::{Tribe, TribeTable, TRIBE_COUNT};
use crate::unit_facts::JOB_UNIT_KIND_COUNT;
use crate::unit_table::UnitTable;
use crate::unit_type::{UnitType, UnitTypeJob, UnitTypeJobTable, UnitTypeTable, UNIT_TYPE_COUNT};
use crate::window_making::{EventWindowParts, GameWindowParts};
use crate::window_making_copies::game_win_ctor_1040_a6a2;
use crate::window_object::{Cursor, DialogWindow, GameWindow};
use crate::window_placement::GamePrefs;
use crate::window_ref::{ColorTable, EventWindow, Screen, WindowRef};

pub const GAME_HEADER_BYTES: usize = 142;
pub const CURSOR_COUNT: usize = 15;
pub const SPECIALTY_TALLY_COUNT: usize = 29;
pub const FOUNDING_WORD_COUNT: usize = 6;
pub const FEATURE_WORD_COUNT: usize = 5;
pub const SITE_KIND_COUNT: usize = 16;
pub const SITE_COUNT: usize = 15;
pub const DIFFICULTY_LEVEL_COUNT: usize = 5;
pub const GOODS_NAME_WORD_COUNT: usize = 20;
pub const COLONY_MESSAGE_WORD_COUNT: usize = 19;
pub const FOREST_PATTERN_SQUARES: usize = 9;
pub const RESOURCE_NAME_COUNT: usize = 14;
/// The colony screen's map is five squares by five.
pub const COLONY_MAP_SIDE: usize = 5;
/// The bodies of land whose size the game keeps.
pub const REGION_SIZE_COUNT: usize = 16;

const TUTORIAL_FLAGS_OFFSET: usize = 0;
const GAME_FLAGS_OFFSET: usize = 2;
const COLONY_OPTIONS_OFFSET: usize = 4;
const HINT_FLAGS_OFFSET: usize = 6;
const AMERICA_MAP_OFFSET: usize = 8;
const YEAR_OFFSET: usize = 10;
const SEASON_OFFSET: usize = 12;
const TURN_COUNTER_OFFSET: usize = 14;
const BASE_SALES_OFFSET: usize = 106;
const VIEW_MODE_OFFSET: usize = 16;
const GAME_IN_PROGRESS_OFFSET: usize = 66;
const HUMAN_TURN_ACTIVE_OFFSET: usize = 68;
const END_OF_TURN_PENDING_OFFSET: usize = 70;
const WAR_STARTED_OFFSET: usize = 72;
const SELECTED_UNIT_OFFSET: usize = 18;
const TURN_NATION_OFFSET: usize = 20;
const VIEW_NATION_OFFSET: usize = 22;
const PLAYER_NATION_OFFSET: usize = 24;
const SETTLEMENT_COUNT_OFFSET: usize = 26;
const UNIT_COUNT_OFFSET: usize = 28;
const COLONY_COUNT_OFFSET: usize = 30;
const TRADE_ROUTE_COUNT_OFFSET: usize = 32;
const IS_WHOLE_MAP_SHOWN_OFFSET: usize = 34;
const VIEW_OVERRIDE_OFFSET: usize = 36;
const DIFFICULTY_OFFSET: usize = 38;
const DECLARATION_HUNDREDS_OFFSET: usize = 39;
const DECLARATION_REST_OFFSET: usize = 40;
const REBEL_SENTIMENT_OFFSET: usize = 80;
const MOTHER_COUNTRY_OFFSET: usize = 82;
const INTERVENTION_NATION_OFFSET: usize = 84;
const MERCENARY_NATION_OFFSET: usize = 86;
const REBEL_STEP_OFFSET: usize = 88;
const ROYAL_FORCES_OFFSET: usize = 90;
const INTERVENTION_FORCES_OFFSET: usize = 98;
/// The kinds of unit a force is counted in: regulars, cavalry, men-of-war and artillery.
pub const FORCE_KINDS: usize = 4;
/// Four bytes of bits, one bit for each full-screen picture already shown.
pub const WOODCUTS_SEEN_OFFSET: usize = 138;

const INDEPENDENCE_DECLARED_FLAG: i16 = 0x0001;
const INTERVENTION_DECLARED_FLAG: i16 = 0x0002;
const REVOLUTION_WON_FLAG: i16 = 0x0008;
const SCORING_COMPLETE_FLAG: i16 = 0x0010;
const CHEAT_MENU_FLAG: i16 = 0x2000;

/// The game's own record of itself: the turn, the options, and how many of each thing exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameHeader(pub [u8; GAME_HEADER_BYTES]);

impl GameHeader {
    pub const BLANK: GameHeader = GameHeader([0; GAME_HEADER_BYTES]);

    /// The tutorial's messages already shown that the hint flags do not hold, a bit each.
    pub fn tutorial_flags(&self) -> i16 {
        read_i16(&self.0, TUTORIAL_FLAGS_OFFSET)
    }

    pub fn set_tutorial_flags(&mut self, flags: i16) {
        write_i16(&mut self.0, TUTORIAL_FLAGS_OFFSET, flags);
    }

    /// The game's flags word: independence declared, intervention declared and so on.
    pub fn game_flags(&self) -> i16 {
        read_i16(&self.0, GAME_FLAGS_OFFSET)
    }

    pub fn set_game_flags(&mut self, flags: i16) {
        write_i16(&mut self.0, GAME_FLAGS_OFFSET, flags);
    }

    /// The colony reports and labels turned off, one bit each.
    pub fn colony_options(&self) -> i16 {
        read_i16(&self.0, COLONY_OPTIONS_OFFSET)
    }

    pub fn set_colony_options(&mut self, options: i16) {
        write_i16(&mut self.0, COLONY_OPTIONS_OFFSET, options);
    }

    pub fn is_independence_declared(&self) -> bool {
        read_i16(&self.0, GAME_FLAGS_OFFSET) & INDEPENDENCE_DECLARED_FLAG != 0
    }

    pub fn is_cheat_menu_shown(&self) -> bool {
        read_i16(&self.0, GAME_FLAGS_OFFSET) & CHEAT_MENU_FLAG != 0
    }

    /// Marks the cheat menu as shown when it was not, and as not shown when it was.
    pub fn toggle_cheat_menu(&mut self) {
        let flags = read_i16(&self.0, GAME_FLAGS_OFFSET);
        write_i16(&mut self.0, GAME_FLAGS_OFFSET, flags ^ CHEAT_MENU_FLAG);
    }

    /// The season of the year, nought being spring.
    pub fn season(&self) -> i16 {
        read_i16(&self.0, SEASON_OFFSET)
    }

    pub fn year(&self) -> i16 {
        read_i16(&self.0, YEAR_OFFSET)
    }

    pub fn set_year(&mut self, year: i16) {
        write_i16(&mut self.0, YEAR_OFFSET, year);
    }

    /// Whether the game is played on the map of America, where the settlements stand where
    /// the game's texts place them, rather than on a new world.
    pub fn is_america_map(&self) -> bool {
        read_i16(&self.0, AMERICA_MAP_OFFSET) != 0
    }

    /// How many turns have been played.
    pub fn turn_counter(&self) -> i16 {
        read_i16(&self.0, TURN_COUNTER_OFFSET)
    }

    pub fn set_turn_counter(&mut self, turns: i16) {
        write_i16(&mut self.0, TURN_COUNTER_OFFSET, turns);
    }

    /// What Europe's market counts as sold of a kind of goods besides the powers' own sales.
    pub fn base_sales(&self, goods: usize) -> i16 {
        read_i16(&self.0, BASE_SALES_OFFSET + 2 * goods)
    }

    pub fn set_base_sales(&mut self, goods: usize, sales: i16) {
        write_i16(&mut self.0, BASE_SALES_OFFSET + 2 * goods, sales);
    }

    /// Marks whether a game is under way: not nought while one is.
    pub fn set_game_in_progress(&mut self, mark: i16) {
        write_i16(&mut self.0, GAME_IN_PROGRESS_OFFSET, mark);
    }

    /// The player's choices of hints and sounds, a bit each.
    pub fn hint_flags(&self) -> i16 {
        read_i16(&self.0, HINT_FLAGS_OFFSET)
    }

    pub fn set_hint_flags(&mut self, hint_flags: i16) {
        write_i16(&mut self.0, HINT_FLAGS_OFFSET, hint_flags);
    }

    /// The nation whose turn it is.
    pub fn turn_nation(&self) -> i16 {
        read_i16(&self.0, TURN_NATION_OFFSET)
    }

    pub fn set_turn_nation(&mut self, nation: i16) {
        write_i16(&mut self.0, TURN_NATION_OFFSET, nation);
    }

    /// The nation whose view of the map is on screen.
    pub fn view_nation(&self) -> i16 {
        read_i16(&self.0, VIEW_NATION_OFFSET)
    }

    pub fn set_view_nation(&mut self, nation: i16) {
        write_i16(&mut self.0, VIEW_NATION_OFFSET, nation);
    }

    /// The nation the human player leads.
    pub fn player_nation(&self) -> i16 {
        read_i16(&self.0, PLAYER_NATION_OFFSET)
    }

    pub fn set_player_nation(&mut self, nation: i16) {
        write_i16(&mut self.0, PLAYER_NATION_OFFSET, nation);
    }

    pub fn settlement_count(&self) -> i16 {
        read_i16(&self.0, SETTLEMENT_COUNT_OFFSET)
    }

    pub fn set_settlement_count(&mut self, settlement_count: i16) {
        write_i16(&mut self.0, SETTLEMENT_COUNT_OFFSET, settlement_count);
    }

    pub fn unit_count(&self) -> i16 {
        read_i16(&self.0, UNIT_COUNT_OFFSET)
    }

    pub fn set_unit_count(&mut self, unit_count: i16) {
        write_i16(&mut self.0, UNIT_COUNT_OFFSET, unit_count);
    }

    /// Nought while the map window shows units to give orders to; other values show the
    /// map without them.
    pub fn view_mode(&self) -> i16 {
        read_i16(&self.0, VIEW_MODE_OFFSET)
    }

    pub fn set_view_mode(&mut self, view_mode: i16) {
        write_i16(&mut self.0, VIEW_MODE_OFFSET, view_mode);
    }

    /// The unit the player is giving orders to.
    pub fn selected_unit(&self) -> i16 {
        read_i16(&self.0, SELECTED_UNIT_OFFSET)
    }

    pub fn set_selected_unit(&mut self, unit_index: i16) {
        write_i16(&mut self.0, SELECTED_UNIT_OFFSET, unit_index);
    }

    pub fn colony_count(&self) -> i16 {
        read_i16(&self.0, COLONY_COUNT_OFFSET)
    }

    pub fn set_colony_count(&mut self, colony_count: i16) {
        write_i16(&mut self.0, COLONY_COUNT_OFFSET, colony_count);
    }

    /// Whether the whole map is shown to every nation.
    pub fn is_whole_map_shown(&self) -> bool {
        read_i16(&self.0, IS_WHOLE_MAP_SHOWN_OFFSET) != 0
    }

    /// The power whose view each turn takes in place of the player's own, -1 for none.
    pub fn view_override(&self) -> i16 {
        read_i16(&self.0, VIEW_OVERRIDE_OFFSET)
    }

    /// Whether the turn is to end once the computer players have moved.
    pub fn is_end_of_turn_pending(&self) -> bool {
        read_i16(&self.0, END_OF_TURN_PENDING_OFFSET) != 0
    }

    pub fn set_end_of_turn_pending(&mut self, is_pending: bool) {
        write_i16(
            &mut self.0,
            END_OF_TURN_PENDING_OFFSET,
            i16::from(is_pending),
        );
    }

    /// Whether the person playing is giving orders in this turn.
    pub fn is_human_turn_active(&self) -> bool {
        read_i16(&self.0, HUMAN_TURN_ACTIVE_OFFSET) != 0
    }

    pub fn set_human_turn_active(&mut self, is_active: bool) {
        write_i16(&mut self.0, HUMAN_TURN_ACTIVE_OFFSET, i16::from(is_active));
    }

    /// The level of difficulty, from 0 for the easiest.
    pub fn difficulty(&self) -> u8 {
        self.0[DIFFICULTY_OFFSET]
    }

    pub fn set_difficulty(&mut self, difficulty: u8) {
        self.0[DIFFICULTY_OFFSET] = difficulty;
    }

    pub fn trade_route_count(&self) -> i16 {
        read_i16(&self.0, TRADE_ROUTE_COUNT_OFFSET)
    }

    pub fn set_trade_route_count(&mut self, trade_route_count: i16) {
        write_i16(&mut self.0, TRADE_ROUTE_COUNT_OFFSET, trade_route_count);
    }

    /// The nation whose crown the player's colonies belong to.
    pub fn mother_country(&self) -> i16 {
        read_i16(&self.0, MOTHER_COUNTRY_OFFSET)
    }

    pub fn set_mother_country(&mut self, nation: i16) {
        write_i16(&mut self.0, MOTHER_COUNTRY_OFFSET, nation);
    }

    /// Marks independence as declared.
    pub fn declare_independence(&mut self) {
        let flags = read_i16(&self.0, GAME_FLAGS_OFFSET);
        write_i16(
            &mut self.0,
            GAME_FLAGS_OFFSET,
            flags | INDEPENDENCE_DECLARED_FLAG,
        );
    }

    /// Whether the foreign power has come to the rebels' aid.
    pub fn is_intervention_declared(&self) -> bool {
        read_i16(&self.0, GAME_FLAGS_OFFSET) & INTERVENTION_DECLARED_FLAG != 0
    }

    /// Marks the foreign power as having come to the rebels' aid.
    pub fn declare_intervention(&mut self) {
        let flags = read_i16(&self.0, GAME_FLAGS_OFFSET);
        write_i16(
            &mut self.0,
            GAME_FLAGS_OFFSET,
            flags | INTERVENTION_DECLARED_FLAG,
        );
    }

    /// Whether the war of independence has been won.
    pub fn is_revolution_won(&self) -> bool {
        read_i16(&self.0, GAME_FLAGS_OFFSET) & REVOLUTION_WON_FLAG != 0
    }

    /// Whether the game has been scored at its end.
    pub fn is_scoring_complete(&self) -> bool {
        read_i16(&self.0, GAME_FLAGS_OFFSET) & SCORING_COMPLETE_FLAG != 0
    }

    /// The year independence was declared: its hundreds and the rest, a signed byte each.
    pub fn declaration_year(&self) -> (i8, i8) {
        (
            self.0[DECLARATION_HUNDREDS_OFFSET] as i8,
            self.0[DECLARATION_REST_OFFSET] as i8,
        )
    }

    pub fn set_declaration_year(&mut self, hundreds: i8, rest: i8) {
        self.0[DECLARATION_HUNDREDS_OFFSET] = hundreds as u8;
        self.0[DECLARATION_REST_OFFSET] = rest as u8;
    }

    /// Before independence is declared: how many times the king has married, a signed byte.
    /// The declaration writes the hundreds of its year over it.
    pub fn kings_marriages(&self) -> i8 {
        self.0[DECLARATION_HUNDREDS_OFFSET] as i8
    }

    pub fn set_kings_marriages(&mut self, marriages: i8) {
        self.0[DECLARATION_HUNDREDS_OFFSET] = marriages as u8;
    }

    /// Before independence is declared: the country the king last went to war with,
    /// counted from 1, a signed byte. The declaration writes the rest of its year over it.
    pub fn kings_enemy(&self) -> i8 {
        self.0[DECLARATION_REST_OFFSET] as i8
    }

    pub fn set_kings_enemy(&mut self, country: i8) {
        self.0[DECLARATION_REST_OFFSET] = country as u8;
    }

    /// Records the turn a European power's war, started by the crown, began.
    ///
    /// Panics for a nation that is not one of the four powers: the original would write
    /// over the fields that follow, and no routine has been shown to.
    pub fn set_war_started(&mut self, nation: i16, turn: i16) {
        assert!(
            (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
            "the turn a war started is recorded for nation {nation}"
        );
        write_i16(&mut self.0, WAR_STARTED_OFFSET + 2 * nation as usize, turn);
    }

    /// The share of the player's colonists, in percent, who back independence.
    pub fn rebel_sentiment(&self) -> i16 {
        read_i16(&self.0, REBEL_SENTIMENT_OFFSET)
    }

    pub fn set_rebel_sentiment(&mut self, sentiment: i16) {
        write_i16(&mut self.0, REBEL_SENTIMENT_OFFSET, sentiment);
    }

    /// The foreign power that comes to the rebels' aid.
    pub fn intervention_nation(&self) -> i16 {
        read_i16(&self.0, INTERVENTION_NATION_OFFSET)
    }

    pub fn set_intervention_nation(&mut self, nation: i16) {
        write_i16(&mut self.0, INTERVENTION_NATION_OFFSET, nation);
    }

    /// The power whose mercenaries are offered to the rebels.
    pub fn mercenary_nation(&self) -> i16 {
        read_i16(&self.0, MERCENARY_NATION_OFFSET)
    }

    pub fn set_mercenary_nation(&mut self, nation: i16) {
        write_i16(&mut self.0, MERCENARY_NATION_OFFSET, nation);
    }

    /// The last step of ten percent of rebel sentiment the player was told of.
    pub fn rebel_step(&self) -> i16 {
        read_i16(&self.0, REBEL_STEP_OFFSET)
    }

    pub fn set_rebel_step(&mut self, step: i16) {
        write_i16(&mut self.0, REBEL_STEP_OFFSET, step);
    }

    /// The Crown's expeditionary force still to come, by kind of unit.
    pub fn royal_forces(&self) -> [i16; FORCE_KINDS] {
        forces_at(&self.0, ROYAL_FORCES_OFFSET)
    }

    pub fn set_royal_forces(&mut self, forces: [i16; FORCE_KINDS]) {
        for (kind, count) in forces.into_iter().enumerate() {
            write_i16(&mut self.0, ROYAL_FORCES_OFFSET + 2 * kind, count);
        }
    }

    /// The force the foreign power sends to the rebels' aid, by kind of unit.
    pub fn intervention_forces(&self) -> [i16; FORCE_KINDS] {
        forces_at(&self.0, INTERVENTION_FORCES_OFFSET)
    }

    pub fn set_intervention_forces(&mut self, forces: [i16; FORCE_KINDS]) {
        for (kind, count) in forces.into_iter().enumerate() {
            write_i16(&mut self.0, INTERVENTION_FORCES_OFFSET + 2 * kind, count);
        }
    }
}

fn forces_at(header: &[u8], offset: usize) -> [i16; FORCE_KINDS] {
    std::array::from_fn(|kind| read_i16(header, offset + 2 * kind))
}

/// The square of the colony screen's map that a colonist is about to be put to work on,
/// noted so that a tribe that claims the land can object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingLandUse {
    /// Non-zero while a square is noted.
    pub is_noted: i16,
    pub column: i16,
    pub row: i16,
}

impl PendingLandUse {
    pub const NONE: PendingLandUse = PendingLandUse {
        is_noted: 0,
        column: 0,
        row: 0,
    };
}

#[derive(Clone)]
pub struct Game {
    pub header: GameHeader,
    pub map_size: MapSize,
    pub map: MapPlanes,
    pub map_mode: i16,
    /// The mode the map is being drawn again in, which nothing reads.
    pub redraw_mode: i16,
    /// How many squares the map has, its width times its height.
    pub map_cells: i32,
    /// How many bytes of each map plane are in use.
    pub map_bytes: u32,
    /// How large the map's view is, in pixels.
    pub view_pixel_width: i16,
    pub view_pixel_height: i16,
    /// The land of the map, a byte for each block of squares.
    pub coarse_land: CoarseGrid,
    /// The water of the map, a byte for each block of squares.
    pub coarse_sea: CoarseGrid,
    /// How near the map window is drawn.
    pub map_zoom: i16,
    pub units: UnitTable,
    pub unit_types: UnitTypeTable,
    pub unit_type_jobs: UnitTypeJobTable,
    /// The unit kind each job from the colonist's on makes when it leaves a colony.
    pub job_unit_kinds: [i8; JOB_UNIT_KIND_COUNT],
    pub colonies: ColonyTable,
    pub nations: NationTable,
    pub nation_texts: NationTextTable,
    pub tribes: TribeTable,
    pub settlements: SettlementTable,
    pub routes: RouteTable,
    /// The unit whose trade route the route editor shows, or a negative number for none.
    pub route_unit: i16,
    pub job_of_building: JobOfBuildingTable,
    pub building_of_job: BuildingOfJobTable,
    /// How wide the row of people's pictures is in each kind of slot of a building on the
    /// colony screen, as the program's data holds it.
    pub slot_spans: [i16; SLOT_KINDS],
    /// Where things are drawn on each kind of building site of the colony screen, as the
    /// program's data holds it.
    pub site_kind_layouts: [SiteKindLayout; SLOT_KINDS],
    pub random: RandomGenerator,
    pub combat: CombatSides,
    /// The first European power found with a colony next to a square looked at for threats.
    pub adjacent_colony_nation: i16,
    pub current: CurrentRecords,
    pub text_pool: TextPool,
    /// The buffer a string loaded from a list of strings is put in.
    pub loaded_string: [u8; LOADED_STRING_BYTES],
    pub tribe_words: TribeWordsTable,
    pub nation_adjectives: NationAdjectives,
    pub misc_words: MiscWords,
    /// The words of the founding fathers' screens.
    pub founding_words: [i16; FOUNDING_WORD_COUNT],
    /// The nation the report on the Continental Congress is about.
    pub congress_nation: i16,
    /// The name of each European power's country.
    pub nation_names: [i16; EUROPEAN_NATION_COUNT as usize],
    /// The words for what stands on a square.
    pub feature_words: [i16; FEATURE_WORD_COUNT],
    pub goods_trade: GoodsTradeTable,
    pub buildings: BuildingTable,
    pub specialties: SpecialtyTable,
    pub fathers: FatherTable,
    pub father_seats: FatherSeats,
    pub credit_steps: CreditSteps,
    pub strategies: StrategyTable,
    /// How the computer judges each European power to stand on each body of land.
    pub region_states: [[u8; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
    /// A coarse map of where the planning power has units and colonies.
    pub sketch: Sketch,
    /// For each European power, how many times planning found one of its colonies with
    /// cargo worth fetching.
    pub colonies_with_cargo: [i16; EUROPEAN_NATION_COUNT as usize],
    /// A count of units on each body of land that the computer's moves keep.
    pub region_unit_tallies: [u8; REGION_COUNT],
    /// For each body of land, the largest colony of another European power there, or the
    /// number of other powers' units there up to four, whichever is greater.
    pub rival_presence: [u8; REGION_COUNT],
    /// One bit for each body of land the planning power means to attack over land.
    pub regions_marked_for_attack: i16,
    /// One bit for each body of land the planning power means to settle from the sea.
    pub regions_marked_for_settling: i16,
    pub plans: PlanTable,
    pub pickups: PickupTable,
    pub cash_flow: CashFlow,
    pub goods_input: GoodsInputs,
    pub build_needs: BuildNeedTable,
    /// For each line of buildings, the kind of its buildings.
    pub site_kinds: [u8; SITE_KIND_COUNT],
    /// For each line of buildings, the place on the colony screen its building is drawn at.
    pub site_slots: [i8; SITE_COUNT],
    /// For each place on the colony screen, the building drawn there.
    pub site_buildings: [i8; SITE_COUNT],
    /// Where each place of the colony screen is, from the window's corner, as the program's
    /// data holds it.
    pub site_places: [Point; SITE_COUNT],
    /// The building the colony screen is to bring in with a wipe when it is next shown, or
    /// none.
    pub new_building: i16,
    /// Whether the player zoomed to the colony whose turn it is, from one of its messages:
    /// its later messages then no longer offer to.
    pub has_zoomed_to_the_colony: bool,
    /// The liberty bells the current colony's printing press and newspaper add.
    pub bells_extra: u8,
    /// How often this turn ore or silver was taken from a square with a resource of it.
    pub depletion_rolls: u8,
    /// The food the current colony's own square gives.
    pub center_food: u8,
    /// The goods besides food that the current colony's own square gives, negative for none.
    pub center_goods: i8,
    /// How much of those goods it gives.
    pub center_amount: i8,
    /// The food the current colony's fishermen catch.
    pub fish_food: u8,
    /// What can be bought in Europe besides goods and people.
    pub purchases: PurchaseTable,
    /// What every colony's order of building is reseeded from, with the colony's place.
    pub seed_base: i32,
    /// How many colonists of each speciality the nation last counted by `collect_stats_1` has.
    pub specialty_tally: [u8; SPECIALTY_TALLY_COUNT],
    /// The colour each European power's units and colonies are drawn in.
    pub nation_colours: [u8; EUROPEAN_NATION_COUNT as usize],
    /// The stored texts that name the levels of difficulty.
    pub difficulty_words: [i16; DIFFICULTY_LEVEL_COUNT],
    pub leader_traits: [LeaderTraits; EUROPEAN_NATION_COUNT as usize],
    pub view: MapView,
    pub cursor: MapCursor,
    pub map_window: MapWindowObject,
    pub mini_map: MiniMapLayout,
    pub standings: Standings,
    pub siege: SiegeTally,
    pub steps: StepTables,
    pub drawn_squares: DrawnSquares,
    /// The block of memory the makers of map pictures share, once there is one.
    pub seam_block: Option<Vec<u8>>,
    pub map_art: MapArt,
    pub map_drawing: MapDrawing,
    pub brains: GameBrains,
    /// Whether the game was loaded from a file and has not yet had a turn played.
    pub is_loaded: bool,
    pub is_super_window_open: bool,
    /// Whether the player has sent away a window that waits to be sent away.
    pub is_modal_done: bool,
    /// How far the pictures of the window about the game have come.
    pub about_step: i16,
    pub is_about_done: bool,
    /// Whether the player has sent the closing pictures away.
    pub is_closing_dismissed: bool,
    pub is_game_disc_in_drive: bool,
    /// Not nought while the colony screen writes counts over its stacks of pictures.
    pub show_icon_counts: u8,
    /// Not nought while tunes are played from the disc.
    pub background_music_on: i16,
    /// Not nought while the music of the game's events is played.
    pub event_music_on: i16,
    /// Not nought while sounds are played.
    pub sound_effects_on: i16,
    /// Not nought while the button that blinks on the colony screen is shown.
    pub colony_control_visible: i16,
    /// For each order on the orders menu, not nought while the order may be given.
    pub order_flags: [u8; ORDER_COUNT],
    /// Where the player left each window.
    pub prefs: GamePrefs,
    /// Whether a disc that is not the game's own was found in the drive and played from.
    pub is_other_disc_in_drive: bool,
    pub is_europe_screen_open: bool,
    /// Which step of loading a map failed, nought for none.
    pub map_load_error: i16,
    /// The name of the map file to read, ended by a zero byte.
    pub map_file_name: [u8; MAP_FILE_NAME_BYTES],
    /// The version of the map file read last; while it is below nought, any version is
    /// taken.
    pub map_version: i16,
    /// The name the encyclopedia shows for an entry, ended by a zero byte.
    pub display_name: [u8; DISPLAY_NAME_BYTES],
    pub main_window: Screen,
    pub village_prices: VillagePrices,
    pub event_window: WindowRef,
    /// The picture being dragged over a child window, and what is under it.
    pub icon_drag: IconDrag,
    /// Set while a right click on the map window is handled, so that one the system hands
    /// over meanwhile is let go.
    pub is_map_right_click_handled: bool,
    /// Set while a press of the left button on the map window is handled.
    pub is_map_left_press_handled: bool,
    /// Whether the left button was last pressed on the selected unit's square.
    pub is_press_on_selected_unit: bool,
    /// Whether exploring has called for the woodcut of the Pacific's discovery.
    pub is_pacific_woodcut_called: bool,
    /// Whether the selected unit blinks on the map, so that it is drawn only on the blink's
    /// frame.
    pub is_unit_blinking: bool,
    /// Whether the person playing has been handed the turn: the map waits for orders, or a
    /// unit was clicked. A turn handed over ends by itself once no unit is left to move,
    /// unless the game's options ask for the end of each turn to be confirmed.
    pub is_turn_handed_to_player: bool,
    /// Which half of the blink the map is in, flipped while a human player gives orders. In
    /// the second half a blinking unit is hidden and the cursor is shown.
    pub is_second_blink_half: bool,
    /// Whether the information panel's frame is shown before the panel is written on. No
    /// routine of the 1995 program is known to raise it.
    pub is_panel_shown_before_writing: bool,
    /// Which pointer the map window shows, so that it is set only when it changes.
    pub map_pointer_state: i16,
    /// The game's own mouse pointers, loaded when it starts.
    pub cursors: [Cursor; CURSOR_COUNT],
    /// Whether the Europe screen's modal loop runs, so that the screen acts on keys; cleared
    /// before the loop starts and when the last ship that can sail leaves.
    pub is_europe_modal: bool,
    pub modal_window: WindowRef,
    pub popup_parent: WindowRef,
    /// Whether a popup is the one its controls' routines act on, which the original keeps
    /// as a pointer to it. No other popup runs while one is.
    pub popup_is_current: bool,
    /// Not nought while a click on the trade routes report is handled, so that a click
    /// while its popups wait is let go.
    pub trade_click_busy: i16,
    /// Not nought while units are put aboard a ship, so that the ships found on its square
    /// meanwhile are not sorted again.
    pub boarding_in_progress: i16,
    /// Why the last step `move_is_legal` judged was refused, when the game has something
    /// to say about it, and the unit that could go ashore when that is the reason.
    pub move_reason: i16,
    pub move_reason_unit: i16,
    /// The game's own table of colours, which the system's palette for it is made for when
    /// the game starts.
    pub game_palette: ColorTable,
    pub backdrop_window: WindowRef,
    /// The window object `backdrop_window` points to, made with `new` while it is open.
    pub backdrop: Option<EventWindowParts>,
    /// The window that names what the mouse points at on the colony screen, made with `new`
    /// while it shows.
    pub colony_label: Option<GameWindowParts>,
    /// The building, the kind of goods and the square the colony screen's label names, -1
    /// for none.
    pub labelled_building: i16,
    pub labelled_goods: i16,
    pub labelled_cell: i16,
    /// The window that names what the mouse points at on the Europe screen, made with `new`
    /// while it shows.
    pub europe_label: Option<GameWindowParts>,
    /// What the Europe screen's label names, -1 for nothing.
    pub europe_labelled: i16,
    pub map_window_message: OwnMessage,
    pub colony_window_message: OwnMessage,
    /// The number of the stored text for each word of the colony screen's messages.
    pub colony_message_words: [i16; COLONY_MESSAGE_WORD_COUNT],
    /// How many settlements each tribe has.
    pub tribe_settlement_counts: [u8; TRIBE_COUNT],
    /// The attack strength of each tribe's units, 255 at most.
    pub tribe_strengths: [u8; TRIBE_COUNT],
    /// How many people live in each tribe's settlements.
    pub tribe_populations: [u8; TRIBE_COUNT],
    /// The attack strength of each tribe's units on each body of land, 255 at most.
    pub tribe_region_strengths: [[u8; REGION_COUNT]; TRIBE_COUNT],
    /// The number of the stored text that names each kind of goods.
    pub goods_name_words: [i16; GOODS_NAME_WORD_COUNT],
    /// How many of `pedia_words` name an article of the encyclopedia.
    pub pedia_count: i16,
    /// The stored text naming each of the encyclopedia's articles on the game's concepts.
    pub pedia_words: [i16; PEDIA_WORD_COUNT],
    /// The options of the debug menu, one bit each.
    pub debug_options: i16,
    pub colony_mode: u8,
    /// Which panel of the colony screen is chosen.
    pub panel_mode: i16,
    /// Flipped between nought and one each time the colony screen's cursor is updated.
    pub panel_toggle: i16,
    /// The colony whose custom house the custom house dialog shows.
    pub custom_house_colony: i16,
    /// Raised while the colony screen buys what its colony is building.
    pub is_buying_construction: bool,
    /// A mark `flag_4bee_set` raises and nothing in the 1995 program reads.
    pub is_mark_4bee_raised: bool,
    pub control_look: ControlLook,
    /// Raised by a button of a dialog for the routine that opened the dialog.
    pub is_dialog_done: bool,
    pub is_quitting: bool,
    pub is_opening_dismissed: bool,
    /// The window the opening's pages are shown in, an object of the program's data that
    /// lasts as long as the program.
    pub opening_window: GameWindowParts,
    /// The page of the opening shown next while the map is made.
    pub next_opening_page: i16,
    /// When the last page of the opening was shown, in ticks; below nought for never.
    pub opening_page_shown_at: i32,
    /// Raised once the opening's pages are over.
    pub are_opening_pages_over: bool,
    /// Where the brushes that make a new map may walk.
    pub brush_bounds: BrushBounds,
    /// The player's choices for the new world's land, from 0 to 2 each.
    pub world_options: [i16; WORLD_OPTION_COUNT],
    /// How many times the strokes that raise a new map's land have touched a square, all
    /// told.
    pub land_count: i16,
    pub is_viewer_dismissed: bool,
    pub is_work_buffer_dismissed: bool,
    pub is_bordered_window_dismissed: bool,
    /// The part of the bordered window that takes events.
    pub bordered_window: EventWindow,
    /// The pictures of units, buildings and goods the screens draw in rows.
    pub icon_sprites: [Sprite; ICON_SPRITE_COUNT],
    /// The flags a unit's picture carries, one for each letter of its state.
    pub flag_art: [Sprite; FLAG_ART_COUNT],
    /// The flag a unit's picture is drawn with, in its nation's colour.
    pub flag_sprite: Sprite,
    /// A unit's picture with its flag, as it was last put together.
    pub icon_sprite: Sprite,
    /// Where a unit's picture is put together with its flag.
    pub icon_port: Port,
    pub fonts: Fonts,
    /// The colour the windows fill their boxes with.
    pub draw_color: u8,
    /// The colour the game's text is drawn in.
    pub text_color: u8,
    /// Whose portrait the next popup shows: a figure of the game's own, a power or a
    /// tribe, the first that is not [`NO_PORTRAIT`](crate::popup_portrait::NO_PORTRAIT).
    pub popup_figure: i16,
    /// The labels of a popup's buttons, and the number of the text each was read as.
    pub popup_labels: [TextPlace; POPUP_LABEL_COUNT],
    pub popup_label_numbers: [i16; POPUP_LABEL_COUNT],
    pub popup_nation: i16,
    pub popup_tribe: i16,
    /// The picture a popup's box is tiled with.
    pub background_tile: Sprite,
    /// The picture the trade routes report and the colony screen's left half are tiled with.
    pub route_panel_sprite: Sprite,
    /// What each kind of goods is counted as worth to each European power.
    pub goods_values: [[u8; GOODS_KIND_COUNT]; EUROPEAN_NATION_COUNT as usize],
    pub data_folder: DataFolder,
    pub production_row: ProductionRow,
    /// Not nought while rows of icons are drawn with their counts.
    pub draw_labels: i16,
    pub icon_grid: IconGrid,
    /// The colour each ground and two more kinds of terrain are shown in on the small map,
    /// read off the sheet of pictures.
    pub terrain_colours: [u8; TERRAIN_COLOUR_COUNT],
    /// The picture the game cuts its sprites from.
    pub sprite_sheet: Port,
    pub regions: RegionCensus,
    /// How many of the field steps a colony reaches, by the number `colony_map_status` gives
    /// for it less one.
    pub fields_reached: FieldsReached,
    /// The bonus resource each kind of terrain can have.
    pub terrain_bonuses: TerrainBonuses,
    pub terrain_facts: TerrainFactsTable,
    /// Which of the forest, hill or mountain pictures each square of the encyclopedia's
    /// three by three picture of a terrain takes.
    pub forest_pattern: [u8; FOREST_PATTERN_SQUARES],
    /// The stored text that names each bonus resource.
    pub resource_names: [i16; RESOURCE_NAME_COUNT],
    /// The top unit on the current colony's square.
    pub colony_square_first_unit: i16,
    /// Whether moving a colonist has left the current colony with no people.
    pub is_colony_left_empty: bool,
    /// How much the cargo slot last found by `find_cargo` holds.
    pub found_cargo_amount: i16,
    /// Not nought while the cargo `capture_cargo` gave is to be announced as captured.
    pub cargo_captured: i16,
    pub pending_land_use: PendingLandUse,
    /// The nation of the tribe that still claims each square of the colony screen's map, by
    /// column and then row, or -1 for none.
    pub land_claims: [[i8; COLONY_MAP_SIDE]; COLONY_MAP_SIDE],
    /// A second copy of `land_claims` that `colony_indian_table` writes and nothing reads.
    pub land_claims_copy: [[i8; COLONY_MAP_SIDE]; COLONY_MAP_SIDE],
    /// Marks on the squares of the colony screen's map, by column and then row; a colonist
    /// working a square marked other than nought is taken off it.
    pub grid_marks: [[i8; COLONY_MAP_SIDE]; COLONY_MAP_SIDE],
    /// Set while colonists are put on squares only to try where they would go, so no land is
    /// taken.
    pub is_placing_on_trial: bool,
    pub is_colony_managed_by_computer: bool,
    pub best_job_amount: i16,
    pub best_job_score: i16,
    pub paired_jobs: PairedJobTable,
    /// The speciality a computer's colony prefers to put on its land. The game never
    /// changes it from the value the program starts with.
    pub wanted_specialty: i16,
    /// How far away the place last found by `find_close_colony` or `find_close_village` is.
    pub nearest_distance: i16,
    /// The ocean square last found by `water_access`.
    pub ocean_x: i16,
    pub ocean_y: i16,
    /// How many squares each body of land numbered on the map has.
    pub region_sizes: [i16; REGION_SIZE_COUNT],
    /// How far away the unit last found by `find_my_close_unit` is.
    pub nearest_unit_distance: i16,
    /// The nation last found by `zoc_4`, -1 for none.
    pub foreign_owner: i16,
    /// What decides where rumours of lost cities are; zero for none anywhere.
    pub scenery_seed: i16,
    /// The one of the current colony's people picked on the colony screen.
    pub selected_colonist: i16,
    /// The colonist the colony screen's row of people has picked while its panel shows them.
    pub row_colonist: i16,
    /// The place among the current colony's people of the one last brought in from its
    /// square on the colony screen, or -1 once one is sent out. The original keeps it and
    /// never reads it.
    pub person_brought_in: i16,
    /// Whether the colony screen is running.
    pub is_colony_window_running: bool,
    /// Whether the colony screen is open, from before it first runs until after it stops.
    pub is_colony_window_open: bool,
    /// Non-zero while a scout visits the colony rather than its owner.
    pub scout_visit: i16,
    /// Non-zero while the colony screen's job menu is changing a colonist's job.
    pub job_popup_active: i16,
    /// How many colonists stand on the current colony's square, shown after its people.
    pub colony_square_colonists: i16,
    /// How many units stand on the current colony's square.
    pub colony_square_units: i16,
    /// How many of the units on the current colony's square cannot carry cargo.
    pub colony_square_non_carriers: i16,
    /// Which of the units on the current colony's square that cannot carry cargo is picked.
    pub colony_square_picked: i16,
    /// How many of the units on the current colony's square can carry cargo.
    pub colony_square_carriers: i16,
    /// Which of the units on the current colony's square that can carry cargo is picked.
    pub selected_carrier: i16,
    /// Which of the units on the current colony's square that can carry cargo is lit.
    pub highlighted_carrier: i16,
    /// How many of the current power's units in Europe are not ships.
    pub europe_land_units: i16,
    /// Which of the current power's units in Europe that are not ships is picked.
    pub europe_land_picked: i16,
    /// What the mouse is dragging on the Europe screen, by the original's numbers; nought for
    /// nothing.
    pub europe_drag_mode: i16,
    /// How many of the current power's units in Europe can carry cargo.
    pub ships_in_port: i16,
    /// How many of the ships in port are damaged.
    pub damaged_ships_in_port: i16,
    /// Which ship in port is picked on the Europe screen; nought for none.
    pub europe_selected_ship: i16,
    /// Which ship in port is drawn highlighted on the Europe screen; nought for none.
    pub europe_ship_highlight: i16,
    /// The debugging displays turned on from the cheat menu, one bit each.
    pub debug_flags: i16,
    /// What the route searches are given and keep between calls.
    pub path_search: PathSearch,
    /// The space after each portrait in the colony screen's row of people; it can be below
    /// nought.
    pub portrait_gap: i8,
    pub message_arguments: MessageArguments,
    /// The mercenaries offered to the rebels, by kind of unit as a force is counted.
    pub mercenaries_offered: [i16; FORCE_KINDS],
    /// The group of tunes the music is playing from.
    pub mood: i16,
    /// The group of tunes to play from once the tune that is playing ends.
    pub next_mood: i16,
    /// The group the tune that is playing was picked from.
    pub previous_mood: i16,
    /// The tune that is playing.
    pub current_tune: i16,
    /// The tune the player asked for, below nought for none.
    pub pending_tune: i16,
    /// Not nought when the next check of the music is to start a tune whatever else holds.
    pub music_change: i16,
    /// Not nought while the game is run to be tried out.
    pub debug_mode: i8,
    /// Set once the cheat menu has handed every power to the computer, so that the game plays
    /// on by itself.
    pub is_autoplay: bool,
    /// Set when the human player's turn is to start again from choosing a unit.
    pub is_unit_reselected: bool,
    /// Sixteen numbered marks a list of choices keeps, one bit each.
    pub check_mask: i16,
    /// Which of its buttons besides its own the last text dialog run was closed with. Kept,
    /// and read nowhere.
    pub dialog_extra_button: i16,
    /// Not nought when the last text dialog run offered help. Kept, and read nowhere.
    pub dialog_offered_help: i16,
    /// Where the game is in the text file it has loaded.
    pub text_reader: TextReader,
    /// Which text held in memory the game is reading lines of, and how far it has read.
    pub held_text_lines: HeldTextLines,
    /// The message being built for the screen.
    pub message_buffer: MessageBuffer,
    /// The three indicators of the screen redrawn when their status is cleared.
    pub indicators: [Indicator; INDICATOR_COUNT],
    /// Six bytes for each European power, saved with the game.
    pub nation_triples: NationTripleTable,
    pub data_words: DataWords,
    pub data_tables: DataTables,
}

/// How many pictures the original keeps for drawing in rows.
pub const ICON_SPRITE_COUNT: usize = 0x84;
pub const FLAG_ART_COUNT: usize = 0x12;
/// The bytes the original keeps for the terrain colours, up to the sprite sheet's port.
pub const TERRAIN_COLOUR_COUNT: usize = 0x1e;

impl Game {
    /// A game with every record zeroed, as the original's data is before a game is set up.
    pub fn blank() -> Game {
        Game {
            header: GameHeader::BLANK,
            map_size: MapSize {
                width: 0,
                height: 0,
            },
            map: MapPlanes::empty(),
            map_mode: 0,
            redraw_mode: 0,
            map_cells: 0,
            map_bytes: 0,
            view_pixel_width: 0,
            view_pixel_height: 0,
            coarse_land: [[0; COARSE_GRID_ROWS]; COARSE_GRID_COLUMNS],
            coarse_sea: [[0; COARSE_GRID_ROWS]; COARSE_GRID_COLUMNS],
            map_zoom: 0,
            units: UnitTable::empty(),
            unit_types: [UnitType::BLANK; UNIT_TYPE_COUNT],
            unit_type_jobs: [UnitTypeJob::BLANK; UNIT_TYPE_COUNT],
            job_unit_kinds: [0; JOB_UNIT_KIND_COUNT],
            colonies: [Colony::BLANK; COLONY_TABLE_CAPACITY],
            nations: [Nation::BLANK; EUROPEAN_NATION_COUNT as usize],
            nation_texts: [NationText::BLANK; EUROPEAN_NATION_COUNT as usize],
            tribes: [Tribe::BLANK; TRIBE_COUNT],
            settlements: [Settlement::BLANK; SETTLEMENT_TABLE_CAPACITY],
            routes: [Route::BLANK; ROUTE_TABLE_CAPACITY],
            route_unit: 0,
            job_of_building: [0; BUILDING_COUNT as usize],
            building_of_job: [0; BUILDING_JOB_COUNT as usize],
            slot_spans: [0; SLOT_KINDS],
            site_kind_layouts: [SiteKindLayout::NOTHING; SLOT_KINDS],
            random: RandomGenerator::seeded_with(0),
            combat: CombatSides::NOTHING_NOTED,
            adjacent_colony_nation: 0,
            current: CurrentRecords::NONE_CHOSEN,
            text_pool: TextPool::empty(),
            loaded_string: [0; LOADED_STRING_BYTES],
            tribe_words: [TribeWords::BLANK; TRIBE_COUNT],
            nation_adjectives: [0; EUROPEAN_NATION_COUNT as usize],
            misc_words: [0; MISC_WORD_COUNT],
            founding_words: [0; FOUNDING_WORD_COUNT],
            congress_nation: 0,
            nation_names: [0; EUROPEAN_NATION_COUNT as usize],
            feature_words: [0; FEATURE_WORD_COUNT],
            goods_trade: [GoodsTrade::BLANK; GOODS_KIND_COUNT],
            buildings: [Building::BLANK; BUILDING_COUNT as usize],
            specialties: [Specialty::BLANK; SPECIALTY_COUNT],
            fathers: [Father::BLANK; FATHER_COUNT],
            father_seats: FatherSeats::BLANK,
            credit_steps: CreditSteps::BLANK,
            strategies: [Plan::BLANK; STRATEGY_COUNT],
            region_states: [[0; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
            sketch: Sketch::BLANK,
            colonies_with_cargo: [0; EUROPEAN_NATION_COUNT as usize],
            region_unit_tallies: [0; REGION_COUNT],
            rival_presence: [0; REGION_COUNT],
            regions_marked_for_attack: 0,
            regions_marked_for_settling: 0,
            plans: [Plan::BLANK; PLAN_COUNT],
            pickups: [Pickup::BLANK; PICKUP_COUNT],
            cash_flow: CashFlow::NOTHING,
            goods_input: [0; TALLIED_GOODS_COUNT],
            build_needs: [BuildNeed::BLANK; BUILD_NEED_COUNT],
            site_kinds: [0; SITE_KIND_COUNT],
            site_slots: [0; SITE_COUNT],
            site_buildings: [0; SITE_COUNT],
            site_places: [Point { x: 0, y: 0 }; SITE_COUNT],
            new_building: 0,
            has_zoomed_to_the_colony: false,
            bells_extra: 0,
            depletion_rolls: 0,
            center_food: 0,
            center_goods: 0,
            center_amount: 0,
            fish_food: 0,
            purchases: [Purchase::BLANK; PURCHASE_COUNT],
            seed_base: 0,
            specialty_tally: [0; SPECIALTY_TALLY_COUNT],
            nation_colours: [0; EUROPEAN_NATION_COUNT as usize],
            difficulty_words: [0; DIFFICULTY_LEVEL_COUNT],
            leader_traits: [LeaderTraits([0; LEADER_TRAITS_BYTES]); EUROPEAN_NATION_COUNT as usize],
            view: MapView::BLANK,
            cursor: MapCursor::default(),
            map_window: MapWindowObject::default(),
            mini_map: MiniMapLayout {
                origin_x: 0,
                origin_y: 0,
                square_width: 0,
                square_height: 0,
            },
            standings: Standings::BLANK,
            siege: SiegeTally::NONE,
            steps: StepTables::BLANK,
            drawn_squares: DrawnSquares::default(),
            seam_block: None,
            map_art: MapArt::EMPTY,
            map_drawing: MapDrawing::default(),
            brains: GameBrains::default(),
            is_loaded: false,
            is_super_window_open: false,
            is_modal_done: false,
            about_step: 0,
            is_about_done: false,
            is_closing_dismissed: false,
            is_game_disc_in_drive: false,
            show_icon_counts: 0,
            background_music_on: 0,
            event_music_on: 0,
            sound_effects_on: 0,
            colony_control_visible: 0,
            order_flags: [0; ORDER_COUNT],
            prefs: GamePrefs::EMPTY,
            is_other_disc_in_drive: false,
            is_europe_screen_open: false,
            map_load_error: 0,
            map_file_name: [0; MAP_FILE_NAME_BYTES],
            map_version: 0,
            display_name: [0; DISPLAY_NAME_BYTES],
            main_window: Screen {
                style: 0,
                window: WindowRef::NONE,
                color_table: FarPointer::NONE,
                disabled: 0,
                unread_word: 0,
            },
            village_prices: VillagePrices::NONE,
            event_window: WindowRef::NONE,
            icon_drag: IconDrag::default(),
            is_map_right_click_handled: false,
            is_map_left_press_handled: false,
            is_press_on_selected_unit: false,
            is_pacific_woodcut_called: false,
            is_unit_blinking: false,
            is_turn_handed_to_player: false,
            is_second_blink_half: false,
            is_panel_shown_before_writing: false,
            map_pointer_state: 0,
            cursors: [Cursor::default(); CURSOR_COUNT],
            is_europe_modal: false,
            modal_window: WindowRef::NONE,
            popup_parent: WindowRef::NONE,
            trade_click_busy: 0,
            boarding_in_progress: 0,
            move_reason: 0,
            move_reason_unit: 0,
            popup_is_current: false,
            game_palette: ColorTable::default(),
            backdrop_window: WindowRef::NONE,
            backdrop: None,
            colony_label: None,
            labelled_building: 0,
            labelled_goods: 0,
            labelled_cell: 0,
            europe_label: None,
            europe_labelled: 0,
            map_window_message: OwnMessage::BLANK,
            colony_window_message: OwnMessage::BLANK,
            colony_message_words: [0; COLONY_MESSAGE_WORD_COUNT],
            tribe_settlement_counts: [0; TRIBE_COUNT],
            tribe_strengths: [0; TRIBE_COUNT],
            tribe_populations: [0; TRIBE_COUNT],
            tribe_region_strengths: [[0; REGION_COUNT]; TRIBE_COUNT],
            goods_name_words: [0; GOODS_NAME_WORD_COUNT],
            pedia_count: 0,
            pedia_words: [0; PEDIA_WORD_COUNT],
            debug_options: 0,
            colony_mode: 0,
            panel_mode: 0,
            panel_toggle: 0,
            custom_house_colony: 0,
            is_buying_construction: false,
            is_mark_4bee_raised: false,
            control_look: ControlLook::UNSET,
            is_dialog_done: false,
            is_quitting: false,
            is_opening_dismissed: false,
            opening_window: opening_window_made(),
            next_opening_page: 0,
            opening_page_shown_at: 0,
            are_opening_pages_over: false,
            brush_bounds: BrushBounds::default(),
            world_options: [0; WORLD_OPTION_COUNT],
            land_count: 0,
            is_viewer_dismissed: false,
            is_work_buffer_dismissed: false,
            is_bordered_window_dismissed: false,
            bordered_window: EventWindow::NOT_RUNNING,
            icon_sprites: [Sprite::EMPTY; ICON_SPRITE_COUNT],
            flag_art: [Sprite::EMPTY; FLAG_ART_COUNT],
            flag_sprite: Sprite::EMPTY,
            icon_sprite: Sprite::EMPTY,
            icon_port: Port::default(),
            fonts: Fonts::UNLOADED,
            draw_color: 0,
            text_color: 0,
            popup_figure: 0,
            popup_labels: DEFAULT_POPUP_LABELS,
            popup_label_numbers: [0; POPUP_LABEL_COUNT],
            popup_nation: 0,
            popup_tribe: 0,
            background_tile: Sprite::EMPTY,
            route_panel_sprite: Sprite::EMPTY,
            goods_values: [[0; GOODS_KIND_COUNT]; EUROPEAN_NATION_COUNT as usize],
            data_folder: DataFolder::UNUSED,
            production_row: ProductionRow::default(),
            draw_labels: 0,
            icon_grid: IconGrid { x: 0, y: 0 },
            terrain_colours: [0; TERRAIN_COLOUR_COUNT],
            sprite_sheet: Port::default(),
            regions: RegionCensus::BLANK,
            fields_reached: [0; MAP_STATUS_COUNT],
            terrain_bonuses: [0; TERRAIN_BONUS_COUNT],
            terrain_facts: [TerrainFacts::BLANK; TERRAIN_FACTS_COUNT],
            forest_pattern: [0; FOREST_PATTERN_SQUARES],
            resource_names: [0; RESOURCE_NAME_COUNT],
            colony_square_first_unit: 0,
            is_colony_left_empty: false,
            found_cargo_amount: 0,
            cargo_captured: 0,
            job_popup_active: 0,
            pending_land_use: PendingLandUse::NONE,
            land_claims: [[0; COLONY_MAP_SIDE]; COLONY_MAP_SIDE],
            land_claims_copy: [[0; COLONY_MAP_SIDE]; COLONY_MAP_SIDE],
            grid_marks: [[0; COLONY_MAP_SIDE]; COLONY_MAP_SIDE],
            is_placing_on_trial: false,
            is_colony_managed_by_computer: false,
            best_job_amount: 0,
            best_job_score: 0,
            paired_jobs: [0; PAIRED_JOB_COUNT],
            wanted_specialty: 0,
            nearest_distance: 0,
            ocean_x: 0,
            ocean_y: 0,
            region_sizes: [0; REGION_SIZE_COUNT],
            nearest_unit_distance: 0,
            foreign_owner: 0,
            scenery_seed: 0,
            selected_colonist: 0,
            row_colonist: 0,
            person_brought_in: 0,
            is_colony_window_running: false,
            is_colony_window_open: false,
            scout_visit: 0,
            colony_square_colonists: 0,
            colony_square_units: 0,
            colony_square_non_carriers: 0,
            colony_square_picked: 0,
            colony_square_carriers: 0,
            selected_carrier: 0,
            highlighted_carrier: 0,
            europe_land_units: 0,
            europe_land_picked: 0,
            europe_drag_mode: 0,
            ships_in_port: 0,
            damaged_ships_in_port: 0,
            europe_selected_ship: 0,
            europe_ship_highlight: 0,
            debug_flags: 0,
            path_search: PathSearch::BLANK,
            portrait_gap: 0,
            message_arguments: MessageArguments::BLANK,
            mercenaries_offered: [0; FORCE_KINDS],
            mood: 0,
            next_mood: 0,
            previous_mood: 0,
            current_tune: 0,
            pending_tune: 0,
            music_change: 0,
            debug_mode: 0,
            is_autoplay: false,
            is_unit_reselected: false,
            check_mask: 0,
            dialog_extra_button: 0,
            dialog_offered_help: 0,
            text_reader: TextReader::empty(),
            held_text_lines: HeldTextLines::EMPTY,
            message_buffer: MessageBuffer::BLANK,
            indicators: [Indicator::default(); INDICATOR_COUNT],
            nation_triples: [[0; NATION_TRIPLE_BYTES]; EUROPEAN_NATION_COUNT as usize],
            data_words: DataWords::BLANK,
            data_tables: DataTables::BLANK,
        }
    }
}

/// The opening's window as the program makes it when it starts.
fn opening_window_made() -> GameWindowParts {
    let mut window = GameWindowParts {
        port: Port::default(),
        screen: Screen::default(),
        table: EventTable::EMPTY,
        events: EventWindow::default(),
        dialog: DialogWindow::default(),
        game: GameWindow::default(),
    };
    game_win_ctor_1040_a6a2(&mut window);
    window
}
