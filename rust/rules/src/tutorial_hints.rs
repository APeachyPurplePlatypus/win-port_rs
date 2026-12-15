//! The tutorial's hints about the unit whose turn it is: each shown once, the first that
//! fits of nine, in the original's order.

use crate::colonist::{Specialty, NAME_OFFSET as SPECIALTY_NAME_OFFSET};
use crate::colony;
use crate::control_chain::Controls;
use crate::diplomacy::get_treaty;
use crate::directions::water_access;
use crate::game::{Game, REGION_SIZE_COUNT};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{
    continent_at, feature_get, land_region_at, terrain_at, terrain_is_ocean, ARCTIC, FIRST_FOREST,
    OCEAN, SEA_LANE,
};
use crate::map_searches::find_colony;
use crate::map_unit_picture::selected_unit;
use crate::message_arguments::{popup_say, set_name_slot_1008_cdca};
use crate::nearest::find_close_colony;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte, table_i16};
use crate::resources::resource_at;
use crate::terrain::{TerrainFacts, HILLS, MOUNTAINS, YIELDS_OFFSET};
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::unit::{Orders, Unit, UnitKind};
use crate::unit_facts::is_ship;
use crate::unit_type::{self, UnitType};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "check_tut";

/// The bits of the hint flags and of the tutorial flags that mark each hint as shown.
const CARGO_HINT_SHOWN: i16 = 0x0010;
const COLONY_SITE_HINT_SHOWN: i16 = 0x0040;
const NATIVE_TEACHERS_HINT_SHOWN: i16 = 0x0800;
const ROAD_HINT_SHOWN: i16 = 0x1000;
const PLOUGH_HINT_SHOWN: i16 = 0x2000;
const EXPLORING_HINT_SHOWN: i16 = 0x4000;
const SITE_SEARCH_HINT_SHOWN: i16 = 0x0001;
const SOLDIERS_HINT_SHOWN: i16 = 0x0002;
const WORK_HINT_SHOWN: i16 = 0x0008;

/// The figures the hints are framed with.
const NARRATOR: i16 = 0;
const SOLDIER: i16 = 1;
const SCOUT: i16 = 3;
const ADVISOR: i16 = 5;

/// The turns before which the early hints are given.
const EARLY_TURNS: i16 = 20;
const WORK_HINT_TURNS: i16 = 40;
/// The turn from which a forest is worth clearing.
const FIRST_TURN_TO_CLEAR_FOREST: i16 = 16;

const FIRST_SLOT: i16 = 0;
const SECOND_SLOT: i16 = 1;
const NO_LINK: i16 = 0;
const ANY_NATION: i16 = -1;
const ANY_LAND: i16 = -1;
const NEXT_DOOR: i16 = 1;
const NO_RESOURCE: i16 = -1;

/// The ocean a good colony site touches is in the map's first body of water.
const OPEN_OCEAN_REGION: u8 = 1;
/// A colony site wants at least this many of its nine squares to grow food; a small body
/// of land counts as one more.
const FOOD_SQUARES_WANTED: i16 = 5;
const SMALL_REGION_BELOW: i16 = 7;
const SQUARES_AROUND_AND_ON: usize = 9;
const SQUARES_AROUND: usize = 8;
const FOOD_YIELD: i32 = 0;

const PLAINS: i16 = 2;
const SAVANNAH: i16 = 5;
const FOREST_KIND_MASK: i16 = 7;
const FIRST_OPEN_GROUND_KIND: i16 = 2;
const LAST_OPEN_GROUND_KIND: i16 = 5;
const FORESTS_AROUND_WANTED: i16 = 2;

const SETTLEMENT_FEATURE: u8 = 0x02;
const ROAD_FEATURE: u8 = 0x08;
const PLOUGHED_FEATURE: u8 = 0x40;

const TRADE_TERM: i16 = 0x20;
const FIRST_TRIBE_NATION: i16 = 4;
const TRIBE_COUNT: i16 = 8;
const EUROPEAN_NATION_COUNT: usize = 4;

const INDENTURED_SERVANT: i8 = 25;
const COLONIST_FROM_DOCKS: i8 = 28;
/// The speciality a plain colonist from the docks is named as.
const NAMED_AS_FREE_COLONIST: i16 = 19;

/// The original's `check_tut`: in the tutorial, shows the first hint that fits the unit
/// selected, unless it has standing orders, and marks the hint as shown.
pub fn check_tut(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let unit = selected_unit(game, ROUTINE);
    if unit.orders() != Orders::NONE {
        return;
    }
    let mut hints = Hints {
        game,
        host,
        controls,
        report,
        fonts,
        unit,
    };
    let _ = hints.cargo()
        || hints.exploring()
        || hints.site_search()
        || hints.soldiers()
        || hints.work()
        || hints.colony_site()
        || hints.native_teachers()
        || hints.road()
        || hints.plough();
}

struct Hints<'a, H> {
    game: &'a mut Game,
    host: &'a mut H,
    controls: &'a mut Controls,
    report: &'a mut ReportWindowParts,
    fonts: PopupFonts,
    unit: Unit,
}

impl<H: Drawing + WindowSystem + SystemControls + TickClock + Resources> Hints<'_, H> {
    /// On the first turn: what the ship carries.
    fn cargo(&mut self) -> bool {
        if self.game.header.turn_counter() != 0 || self.is_hint_shown(CARGO_HINT_SHOWN) {
            return false;
        }
        self.name_the_unit_kind();
        self.show(b"TUTORIAL1", NARRATOR);
        self.mark_hint_shown(CARGO_HINT_SHOWN);
        true
    }

    /// Early, for an empty ship: explore with it.
    fn exploring(&mut self) -> bool {
        let unit = self.unit;
        let is_empty_ship = is_ship(unit.kind())
            && unit.cargo_count() == 0
            && unit.unit_above() < NO_LINK
            && unit.unit_below() < NO_LINK;
        if self.is_hint_shown(EXPLORING_HINT_SHOWN) || !self.is_early() || !is_empty_ship {
            return false;
        }
        self.name_the_unit_kind();
        let country = self.game.nation_names[self.nation_index()];
        popup_say(self.game, SECOND_SLOT, country);
        self.show(b"TUTORIAL11", NARRATOR);
        self.mark_hint_shown(EXPLORING_HINT_SHOWN);
        true
    }

    /// Early, for pioneers ashore of a power with no colony: find a site.
    fn site_search(&mut self) -> bool {
        let is_due = !self.is_tutorial_shown(SITE_SEARCH_HINT_SHOWN)
            && self.is_early()
            && self.unit.kind() == UnitKind::PIONEERS
            && self.colonies_of_the_power() == 0
            && !self.is_at_sea();
        if !is_due {
            return false;
        }
        self.show(b"TUTORIAL13", SCOUT);
        self.mark_tutorial_shown(SITE_SEARCH_HINT_SHOWN);
        true
    }

    /// Early, for soldiers ashore: what soldiers are for.
    fn soldiers(&mut self) -> bool {
        let is_due = !self.is_tutorial_shown(SOLDIERS_HINT_SHOWN)
            && self.is_early()
            && !self.is_at_sea()
            && self.unit.kind() == UnitKind::SOLDIERS;
        if !is_due {
            return false;
        }
        self.show(b"TUTORIAL14", SOLDIER);
        self.mark_tutorial_shown(SOLDIERS_HINT_SHOWN);
        true
    }

    /// For a colonist standing in a colony: put them to work.
    fn work(&mut self) -> bool {
        let is_due = self.game.header.turn_counter() < WORK_HINT_TURNS
            && !self.is_tutorial_shown(WORK_HINT_SHOWN)
            && self.unit.kind() == UnitKind::COLONISTS;
        if !is_due {
            return false;
        }
        let (x, y) = self.place();
        let colony = find_colony(
            self.game,
            self.host,
            self.controls,
            self.report,
            x,
            y,
            self.fonts,
        );
        if colony < 0 {
            return false;
        }
        let record = self.game.colonies[colony as usize];
        let name = terminated_text(&record.0, colony::NAME_OFFSET, ROUTINE);
        set_name_slot_1008_cdca(&mut self.game.message_arguments, FIRST_SLOT, name);
        self.show(b"TUTORIAL15", ADVISOR);
        self.mark_tutorial_shown(WORK_HINT_SHOWN);
        true
    }

    /// For pioneers of a power with no colony, on a good site: settle here, for the goods
    /// of the best resource around.
    fn colony_site(&mut self) -> bool {
        let is_due = !self.is_hint_shown(COLONY_SITE_HINT_SHOWN)
            && self.colonies_of_the_power() == 0
            && self.unit.kind() == UnitKind::PIONEERS;
        if !is_due || !self.is_good_site() {
            return false;
        }
        let food_squares = self.food_squares_around();
        let best_goods = self.best_goods_around();
        let Some(goods) = best_goods.filter(|_| food_squares >= FOOD_SQUARES_WANTED) else {
            return false;
        };
        let goods_name = self.game.goods_name_words[goods];
        popup_say(self.game, FIRST_SLOT, goods_name);
        self.show(b"TUTORIAL3", SCOUT);
        self.mark_hint_shown(COLONY_SITE_HINT_SHOWN);
        true
    }

    /// For a plain colonist or an indentured servant of a power that trades with a tribe:
    /// the natives teach.
    fn native_teachers(&mut self) -> bool {
        let specialty = self.unit.specialty().0;
        let is_due = !self.is_hint_shown(NATIVE_TEACHERS_HINT_SHOWN)
            && self.unit.kind() == UnitKind::COLONISTS
            && (specialty == COLONIST_FROM_DOCKS || specialty == INDENTURED_SERVANT);
        if !is_due || !self.trades_with_a_tribe() {
            return false;
        }
        let named_specialty = if specialty == COLONIST_FROM_DOCKS {
            NAMED_AS_FREE_COLONIST
        } else {
            i16::from(specialty)
        };
        let position = field_position::<Specialty>(named_specialty, SPECIALTY_NAME_OFFSET);
        let name = table_i16(&self.game.specialties, position, ROUTINE);
        popup_say(self.game, FIRST_SLOT, name);
        self.show(b"TUTORIAL8", ADVISOR);
        self.mark_hint_shown(NATIVE_TEACHERS_HINT_SHOWN);
        true
    }

    /// For pioneers beside their own colony on rough land without a road: build one.
    fn road(&mut self) -> bool {
        let is_due = !self.is_hint_shown(ROAD_HINT_SHOWN) && self.unit.kind() == UnitKind::PIONEERS;
        if !is_due || !self.is_beside_own_colony() {
            return false;
        }
        let (x, y) = self.place();
        if feature_get(self.game, x, y) & (SETTLEMENT_FEATURE | ROAD_FEATURE) != 0 {
            return false;
        }
        let terrain = terrain_at(self.game, x, y);
        if !is_forest(terrain) && terrain != MOUNTAINS && terrain != HILLS {
            return false;
        }
        self.show(b"TUTORIAL9", SCOUT);
        self.mark_hint_shown(ROAD_HINT_SHOWN);
        true
    }

    /// For pioneers beside their own colony on unploughed open ground, or later on a forest
    /// worth clearing: plough or clear it.
    fn plough(&mut self) -> bool {
        let is_due =
            !self.is_hint_shown(PLOUGH_HINT_SHOWN) && self.unit.kind() == UnitKind::PIONEERS;
        if !is_due || !self.is_beside_own_colony() {
            return false;
        }
        let (x, y) = self.place();
        if feature_get(self.game, x, y) & PLOUGHED_FEATURE != 0 {
            return false;
        }
        let terrain = terrain_at(self.game, x, y);
        if !self.is_forest_worth_clearing(terrain) && !is_open_ground(terrain) {
            return false;
        }
        self.show(b"TUTORIAL10", SCOUT);
        self.mark_hint_shown(PLOUGH_HINT_SHOWN);
        true
    }

    /// Whether a forest kind with open ground under it lies here late enough, by a colony
    /// with other forests around and no open ground. Every square around is looked at.
    fn is_forest_worth_clearing(&self, terrain: i16) -> bool {
        let mut is_worth = is_forest(terrain)
            && (FIRST_OPEN_GROUND_KIND..=LAST_OPEN_GROUND_KIND)
                .contains(&(terrain & FOREST_KIND_MASK))
            && self.game.header.turn_counter() >= FIRST_TURN_TO_CLEAR_FOREST;
        let colony = self.game.colonies[self.game.current.colony_record];
        let (colony_x, colony_y) = (i16::from(colony.x()), i16::from(colony.y()));
        let mut forests = 0;
        for direction in 0..SQUARES_AROUND {
            let x = colony_x.wrapping_add(i16::from(self.game.steps.column_steps[direction]));
            let y = colony_y.wrapping_add(i16::from(self.game.steps.row_steps[direction]));
            let around = terrain_at(self.game, x, y);
            if is_open_ground(around) {
                is_worth = false;
            }
            if is_forest(around) {
                forests += 1;
            }
        }
        is_worth && forests >= FORESTS_AROUND_WANTED
    }

    /// Whether a colony stands next door that is the unit's power's. The nearest colony is
    /// made current.
    fn is_beside_own_colony(&mut self) -> bool {
        let (x, y) = self.place();
        let colony = find_close_colony(self.game, x, y, ANY_NATION, ANY_LAND);
        colony >= 0
            && self.game.nearest_distance == NEXT_DOOR
            && self.game.colonies[self.game.current.colony_record].nation()
                == self.unit.owner_nation()
    }

    /// Whether the square is land that is neither hilly nor next door to a colony, and has
    /// water beside it in the open ocean. Every test is made, whatever the one before found.
    fn is_good_site(&mut self) -> bool {
        let (x, y) = self.place();
        let terrain = terrain_at(self.game, x, y);
        let mut is_good =
            ![i16::from(OCEAN), i16::from(SEA_LANE), MOUNTAINS, HILLS].contains(&terrain);
        let colony = find_close_colony(self.game, x, y, ANY_NATION, ANY_LAND);
        if colony >= 0 && self.game.nearest_distance == NEXT_DOOR {
            is_good = false;
        }
        let is_on_the_ocean = water_access(self.game, x, y)
            && continent_at(self.game, self.game.ocean_x, self.game.ocean_y) == OPEN_OCEAN_REGION;
        is_good && is_on_the_ocean
    }

    /// The goods to boast of for the resources on the square and around it: each resource
    /// outranks those met before it, but plain food and lumber only count where nothing
    /// was found before them.
    fn best_goods_around(&self) -> Option<usize> {
        let mut best = None;
        for direction in 0..SQUARES_AROUND_AND_ON {
            let (x, y) = self.place_toward(direction);
            best = match (resource_at(self.game, x, y), best) {
                (NO_RESOURCE, _) => best,
                (2, None) => Some(0),
                (3, _) => Some(3),
                (4, _) => Some(2),
                (5, _) => Some(1),
                (8 | 9, _) => Some(4),
                (10, None) => Some(5),
                (12, _) => Some(7),
                (6 | 13, _) => Some(6),
                _ => best,
            };
        }
        best
    }

    /// How many of the nine squares grow food, with one more for a small body of land.
    fn food_squares_around(&self) -> i16 {
        let mut food_squares = 0;
        for direction in 0..SQUARES_AROUND_AND_ON {
            let (x, y) = self.place_toward(direction);
            if self.food_yield(terrain_at(self.game, x, y)) != 0 {
                food_squares += 1;
            }
        }
        let (x, y) = self.place();
        let region = land_region_at(self.game, x, y);
        if region > 0 && self.region_size(region) < SMALL_REGION_BELOW {
            food_squares += 1;
        }
        food_squares
    }

    fn food_yield(&self, terrain: i16) -> u8 {
        let position = field_position::<TerrainFacts>(terrain, YIELDS_OFFSET) + FOOD_YIELD;
        table_byte(&self.game.terrain_facts, position, ROUTINE)
    }

    fn region_size(&self, region: i16) -> i16 {
        *self
            .game
            .region_sizes
            .get(region as usize)
            .unwrap_or_else(|| {
                panic!("{ROUTINE} reads the size of land region {region}, past the {REGION_SIZE_COUNT} kept")
            })
    }

    /// Whether the unit's power trades with any tribe. Every tribe is asked.
    fn trades_with_a_tribe(&self) -> bool {
        let nation = i16::from(self.unit.owner_nation());
        let mut trades = false;
        for tribe in 0..TRIBE_COUNT {
            let other = FIRST_TRIBE_NATION + tribe;
            if get_treaty(&self.game.nations, &self.game.tribes, nation, other) & TRADE_TERM != 0 {
                trades = true;
            }
        }
        trades
    }

    fn name_the_unit_kind(&mut self) {
        let kind = i16::from(self.unit.kind().0);
        let position = field_position::<UnitType>(kind, unit_type::NAME_OFFSET);
        let name = table_i16(&self.game.unit_types, position, ROUTINE);
        popup_say(self.game, FIRST_SLOT, name);
    }

    fn show(&mut self, text: &[u8], figure: i16) {
        popm(
            self.game,
            self.host,
            self.controls,
            self.report,
            text,
            figure,
            self.fonts,
        );
    }

    fn colonies_of_the_power(&self) -> u8 {
        self.game.standings.colony_counts[self.nation_index()]
    }

    /// The unit's power, which the tables of powers are read with.
    fn nation_index(&self) -> usize {
        let nation = usize::from(self.unit.owner_nation());
        assert!(
            nation < EUROPEAN_NATION_COUNT,
            "{ROUTINE} reads power {nation}'s entry of a table of the {EUROPEAN_NATION_COUNT} powers"
        );
        nation
    }

    fn is_early(&self) -> bool {
        self.game.header.turn_counter() < EARLY_TURNS
    }

    fn is_at_sea(&self) -> bool {
        let (x, y) = self.place();
        terrain_is_ocean(self.game, x, y)
    }

    fn place(&self) -> (i16, i16) {
        (i16::from(self.unit.x()), i16::from(self.unit.y()))
    }

    fn place_toward(&self, direction: usize) -> (i16, i16) {
        let (x, y) = self.place();
        let steps = &self.game.steps;
        (
            x.wrapping_add(i16::from(steps.column_steps[direction])),
            y.wrapping_add(i16::from(steps.row_steps[direction])),
        )
    }

    fn is_hint_shown(&self, hint: i16) -> bool {
        self.game.header.hint_flags() & hint != 0
    }

    fn mark_hint_shown(&mut self, hint: i16) {
        let flags = self.game.header.hint_flags() | hint;
        self.game.header.set_hint_flags(flags);
    }

    fn is_tutorial_shown(&self, hint: i16) -> bool {
        self.game.header.tutorial_flags() & hint != 0
    }

    fn mark_tutorial_shown(&mut self, hint: i16) {
        let flags = self.game.header.tutorial_flags() | hint;
        self.game.header.set_tutorial_flags(flags);
    }
}

fn is_forest(terrain: i16) -> bool {
    (i16::from(FIRST_FOREST)..i16::from(ARCTIC)).contains(&terrain)
}

fn is_open_ground(terrain: i16) -> bool {
    (PLAINS..=SAVANNAH).contains(&terrain)
}
