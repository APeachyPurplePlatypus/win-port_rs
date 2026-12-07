//! What one of a colony's people makes on a square of the land or water around the colony.

use crate::arithmetic::max_int_1018_b34f;
use crate::colonist::CONVERT;
use crate::colony_facts::has_building;
use crate::colony_people::get_yield_type;
use crate::colony_yield::tory_penalty;
use crate::directions::scan_for_terrain;
use crate::game::Game;
use crate::map_planes::{feature_get, map_get, OCEAN, SEA_LANE};
use crate::nation::has_father;
use crate::record::{field_position, table_byte};
use crate::resources::{resource_at, resource_bonus};
use crate::terrain::{terrain_type, TerrainFacts, YIELDS_OFFSET};

const ROUTINE: &str = "compute_yield";

const FOOD: i16 = 0;
const SUGAR: i16 = 1;
const TOBACCO: i16 = 2;
const COTTON: i16 = 3;
const FURS: i16 = 4;
const LUMBER: i16 = 5;
const ORE: i16 = 6;
const SILVER: i16 = 7;
/// Kinds from this one up are the catch from water.
const FIRST_WATER_KIND: i16 = 8;
const NOTHING_WORKED: i16 = -1;

const RIVER: u8 = 0x40;
const MAJOR_RIVER: u8 = 0x80;
const SETTLEMENT_OR_ROAD: u8 = 0x0a;
const DEPLETED: u8 = 0x04;
const PLOWED: u8 = 0x40;

const NO_RESOURCE: i16 = -1;
const ORE_RESOURCE: i16 = 6;
const RESOURCE_THAT_NEEDS_OUTPUT: i16 = 7;
const SILVER_RESOURCE: i16 = 12;

const DOCKS: i16 = 6;
const HENRY_HUDSON: i16 = 8;
const MIDDLE_OF_COLONY_MAP: i16 = 2;

/// How much a field makes in a turn, and of what: one of the first eight kinds of goods, a
/// kind from 8 up for the catch from water, or -1 where nobody works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldYield {
    pub amount: i16,
    pub kind: i16,
}

/// A worked square and who works it.
struct WorkedField {
    kind: i16,
    terrain_byte: u8,
    features: u8,
    resource: i16,
    is_expert: bool,
    is_convert: bool,
    /// What the colony's support for independence adds to each worker's output, or takes
    /// from it when negative.
    morale: i16,
}

impl WorkedField {
    fn is_water(&self) -> bool {
        self.kind >= FIRST_WATER_KIND
    }

    fn is_farmed_or_fished(&self) -> bool {
        self.kind == FOOD || self.kind == FIRST_WATER_KIND
    }

    fn has_road(&self) -> bool {
        self.features & SETTLEMENT_OR_ROAD != 0
    }

    fn has_river(&self) -> bool {
        self.terrain_byte & RIVER != 0
    }

    fn has_major_river(&self) -> bool {
        self.terrain_byte & MAJOR_RIVER != 0
    }
}

fn yield_of_terrain(game: &Game, terrain_byte: u8, kind: i16) -> i16 {
    let terrain = terrain_type(i16::from(terrain_byte));
    let position = field_position::<TerrainFacts>(terrain, YIELDS_OFFSET) + i32::from(kind);
    i16::from(table_byte(&game.terrain_facts, position, ROUTINE))
}

/// Water gives less the more open it is. The original goes on to give more to water with
/// fewer than four, three and one square of sea beside it, in arms it can never reach.
fn change_for_open_water(squares_of_sea_around: i16) -> i16 {
    match squares_of_sea_around {
        8.. => -2,
        6..=7 => -1,
        _ => 1,
    }
}

fn furs_from_traffic(field: &WorkedField) -> i16 {
    i16::from(field.has_road())
        + i16::from(field.has_river())
        + i16::from(field.has_river() && field.has_major_river())
}

fn with_skill(field: &WorkedField, amount: i16) -> i16 {
    let mut amount = amount;
    if amount != 0 && field.morale > 0 {
        amount = amount.wrapping_add(field.morale);
    }
    if !field.is_expert || amount == 0 {
        return amount;
    }
    if !field.is_farmed_or_fished() {
        return amount.wrapping_mul(2);
    }
    amount = amount.wrapping_add(2);
    if field.morale > 0 {
        amount = amount.wrapping_add(field.morale);
    }
    amount
}

fn with_resource(field: &WorkedField, amount: i16) -> i16 {
    let is_wasted = field.resource == RESOURCE_THAT_NEEDS_OUTPUT && amount <= 0;
    let bonus = if is_wasted {
        0
    } else {
        resource_bonus(field.resource, field.kind)
    };
    if bonus < 0 {
        amount.wrapping_mul(2)
    } else if field.is_expert {
        amount.wrapping_add(bonus.wrapping_mul(2))
    } else {
        amount.wrapping_add(bonus)
    }
}

fn depletion_rolls(field: &WorkedField) -> u8 {
    match (field.resource, field.kind) {
        (ORE_RESOURCE, ORE) => 1,
        (ORE_RESOURCE, SILVER) => 2,
        (SILVER_RESOURCE, SILVER) => 1,
        _ => 0,
    }
}

/// Silver from a square with no resource that has not been mined out: one at most, and that
/// only by a road or for an expert.
fn is_plain_silver_square(field: &WorkedField) -> bool {
    field.kind == SILVER && field.resource == NO_RESOURCE && field.features & DEPLETED == 0
}

fn improvements(field: &WorkedField) -> i16 {
    let is_doubled = (field.is_expert && !field.is_farmed_or_fished()) || field.kind == LUMBER;
    let step = if is_doubled { 2 } else { 1 };
    let mut bonus = 0;
    if field.kind == FOOD {
        bonus += step;
    }
    if field.has_road() && field.kind > COTTON {
        bonus += step;
    }
    if field.features & PLOWED != 0 && field.kind <= COTTON {
        bonus += step;
    }
    if field.has_river() {
        bonus += step;
        if field.has_major_river() && bonus == step {
            bonus += step;
        }
    }
    bonus
}

fn do_converts_make_more_of(kind: i16) -> bool {
    matches!(kind, FOOD | SUGAR | TOBACCO | COTTON | FURS) || kind >= FIRST_WATER_KIND
}

/// The original's `compute_yield`: how much the colonist at a place of the colony screen's
/// map makes there, and of what. It also counts, for the turn's reckoning of mines running
/// out, the ore and silver taken from squares with a resource of them. With
/// `is_catch_counted_as_food` the catch from water is reported as food.
pub fn compute_yield(
    game: &mut Game,
    column: i16,
    row: i16,
    is_catch_counted_as_food: bool,
) -> FieldYield {
    let Some(work) = get_yield_type(game, column, row) else {
        return FieldYield {
            amount: 0,
            kind: NOTHING_WORKED,
        };
    };
    let kind = work.job;
    if kind < 0 {
        return FieldYield { amount: 0, kind };
    }
    let colony = &game.colonies[game.current.colony_record];
    let owner = i16::from(colony.nation());
    let x = i16::from(colony.x()) + column - MIDDLE_OF_COLONY_MAP;
    let y = i16::from(colony.y()) + row - MIDDLE_OF_COLONY_MAP;
    let field = WorkedField {
        kind,
        terrain_byte: map_get(game, x, y),
        features: feature_get(game, x, y),
        resource: resource_at(game, x, y),
        is_expert: work.specialty == kind,
        is_convert: work.specialty == CONVERT,
        morale: tory_penalty(game, ROUTINE),
    };

    let mut amount = yield_of_terrain(game, field.terrain_byte, kind);
    if amount != 0 && field.is_water() {
        let squares_of_sea_around = scan_for_terrain(game, x, y, OCEAN, SEA_LANE);
        amount = amount.wrapping_add(change_for_open_water(squares_of_sea_around));
    }
    if amount != 0 && kind == FURS {
        amount = amount.wrapping_add(furs_from_traffic(&field));
    }
    amount = max_int_1018_b34f(0, amount);
    amount = with_skill(&field, amount);
    amount = with_resource(&field, amount);
    game.depletion_rolls = game.depletion_rolls.wrapping_add(depletion_rolls(&field));
    if is_plain_silver_square(&field) && amount != 0 {
        amount = i16::from(field.has_road() || field.is_expert);
    }
    if kind == LUMBER {
        amount = amount.wrapping_mul(2);
    }
    if amount > 0 && !is_plain_silver_square(&field) {
        amount = amount.wrapping_add(improvements(&field));
    }
    if field.is_water() && has_building(game, DOCKS) == 0 {
        amount = 0;
    }
    if kind == FURS && has_father(&game.nations, owner, HENRY_HUDSON) {
        amount = amount.wrapping_add(amount);
    }
    if field.is_convert && amount >= 0 && do_converts_make_more_of(kind) {
        amount = amount.wrapping_add(1);
    }
    amount = max_int_1018_b34f(0, amount);
    if amount != 0 && field.morale < 0 {
        amount = max_int_1018_b34f(0, amount.wrapping_add(field.morale));
    }
    let is_reported_as_food = is_catch_counted_as_food && field.is_water();
    FieldYield {
        amount,
        kind: if is_reported_as_food { FOOD } else { kind },
    }
}
