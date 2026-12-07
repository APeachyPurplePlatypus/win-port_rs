//! What the current colony may build.

use crate::building::{Building, LEAST_POPULATION_OFFSET, LESSER_BUILDING_OFFSET};
use crate::colony_facts::{get_production_class, get_warehouse, has_building, ProductionClass};
use crate::colony_fields::reached_field_count;
use crate::game::Game;
use crate::map_planes::terrain_is_ocean;
use crate::nation::has_father;
use crate::record::{field_position, table_byte};
use crate::unit::UnitKind;

const ALLOWED: i16 = 1;
const REFUSED: i16 = 0;

const ARMORY: i16 = 3;
const ARSENAL: i16 = 5;
const DOCKS: i16 = 6;
const DRYDOCKS: i16 = 7;
const SHIPYARD: i16 = 8;
const SECOND_TOWN_HALL: i16 = 10;
const COLONIAL_ASSEMBLY: i16 = 11;
const WAREHOUSE_EXPANSION: i16 = 16;
const CUSTOM_HOUSE: i16 = 18;
const TEXTILE_MILL: i16 = 23;
const CIGAR_FACTORY: i16 = 26;
const RUM_FACTORY: i16 = 29;
const CAPITOL: i16 = 30;
const COAT_FACTORY: i16 = 34;
const LUMBER_MILL: i16 = 36;
const IRON_WORKS: i16 = 41;

const ADAM_SMITH: i16 = 0;
const PETER_STUYVESANT: i16 = 3;

const ARTILLERY_KIND: i16 = 11;
const WAGON_TRAIN_KIND: i16 = 12;
const FIRST_SHIP_KIND: i16 = 13;
const LAST_SHIP_KIND: i16 = 18;

const MOST_STORAGE_TO_EXPAND: i16 = 300;

/// The original's `eligible_to_build`: whether the current colony may build a construction
/// item: 0 for no, and for yes 1 or, for artillery, the armoury's bit among the colony's
/// buildings. An item that is neither a building nor a unit is allowed.
pub fn eligible_to_build(game: &Game, item: i16) -> i16 {
    let production = get_production_class(item);
    let verdict_by_the_rules = match production.class {
        ProductionClass::Nothing => return ALLOWED,
        ProductionClass::Building => {
            let is_storage_full_grown = get_warehouse(game) >= MOST_STORAGE_TO_EXPAND;
            if production.index == WAREHOUSE_EXPANSION && is_storage_full_grown {
                return REFUSED;
            }
            i16::from(may_build_building(game, production.index))
        }
        ProductionClass::Unit => verdict_on_unit(game, production.index),
    };
    if is_kept_as_item_under_construction(game, item, production.index) {
        ALLOWED
    } else {
        verdict_by_the_rules
    }
}

fn may_build_building(game: &Game, building: i16) -> bool {
    const ROUTINE: &str = "eligible_to_build";

    let colony = game.colonies[game.current.colony_record];
    let least_population_position = field_position::<Building>(building, LEAST_POPULATION_OFFSET);
    let least_population = table_byte(&game.buildings, least_population_position, ROUTINE) as i8;
    let lesser_building_position = field_position::<Building>(building, LESSER_BUILDING_OFFSET);
    let lesser_building = table_byte(&game.buildings, lesser_building_position, ROUTINE) as i8;
    let owner = i16::from(colony.nation());

    least_population <= colony.population()
        && (lesser_building < 0 || has_building(game, i16::from(lesser_building)) != 0)
        && has_building(game, building) == 0
        && match building {
            DOCKS => reaches_ocean(game),
            DRYDOCKS => colony.is_port(),
            CUSTOM_HOUSE => has_father(&game.nations, owner, PETER_STUYVESANT),
            SECOND_TOWN_HALL | COLONIAL_ASSEMBLY | CAPITOL => false,
            TEXTILE_MILL | CIGAR_FACTORY | RUM_FACTORY | COAT_FACTORY | ARSENAL | IRON_WORKS => {
                has_father(&game.nations, owner, ADAM_SMITH)
            }
            _ => true,
        }
}

fn reaches_ocean(game: &Game) -> bool {
    let reached_count = reached_field_count(game, "eligible_to_build");
    let colony = game.colonies[game.current.colony_record];
    let column_steps = &game.steps.field_column_steps[..reached_count];
    let row_steps = &game.steps.field_row_steps[..reached_count];
    column_steps
        .iter()
        .zip(row_steps)
        .any(|(column_step, row_step)| {
            let x = i16::from(colony.x()) + i16::from(*column_step);
            let y = i16::from(colony.y()) + i16::from(*row_step);
            terrain_is_ocean(game, x, y)
        })
}

fn verdict_on_unit(game: &Game, kind: i16) -> i16 {
    match kind {
        FIRST_SHIP_KIND..=LAST_SHIP_KIND => i16::from(has_building(game, SHIPYARD) != 0),
        WAGON_TRAIN_KIND => ALLOWED,
        ARTILLERY_KIND => has_building(game, ARMORY),
        _ => i16::from(has_building(game, LUMBER_MILL) != 0),
    }
}

// BUG(1995) B19: the item is used as a unit's number, and its building or unit kind as a
// building's, so whether the item under construction stays allowed depends on an unrelated
// unit and an unrelated building.
fn is_kept_as_item_under_construction(game: &Game, item: i16, building_or_kind: i16) -> bool {
    let colony = game.colonies[game.current.colony_record];
    if colony.construction_item() != item as u8 {
        return false;
    }
    let unit_numbered_as_the_item = game.units.records[item as usize];
    unit_numbered_as_the_item.kind() != UnitKind::SOLDIERS
        || has_building(game, building_or_kind) == 0
}
