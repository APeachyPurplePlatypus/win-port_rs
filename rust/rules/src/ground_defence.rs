//! How much the ground a defender stands on adds to its strength.

use crate::colony_facts::get_colony_defense;
use crate::combat_strength::{get_combat, ATTACKING_SIDE, DEFENDING_SIDE};
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{is_colony, is_village, terrain_at};
use crate::map_searches::find_colony;
use crate::nation::NationControl;
use crate::nearest::find_village;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::settlement::Settlement;
use crate::terrain::{TerrainFacts, DEFENCE_OFFSET};
use crate::unit::{Orders, Unit};
use crate::unit_facts::is_ship;
use crate::window_classes::ReportWindowParts;

pub const ON_SETTLEMENT_FLAG: i16 = 0x0008;
pub const ADVANCED_TRIBE_FLAG: i16 = 0x0010;
pub const CAPITAL_FLAG: i16 = 0x0020;
pub const IN_COLONY_FLAG: i16 = 0x0040;
/// On the defending side, the terrain's defence applied; on the attacking side, it did not.
pub const TERRAIN_FLAG: i16 = 0x0080;
pub const FORTIFIED_FLAG: i16 = 0x2000;

const ROUTINE: &str = "get_defense";
const EUROPEAN_NATION_COUNT: u8 = 4;
const FIRST_TRIBE_NATION: i16 = 4;
const ADVANCED_LEVEL: u8 = 2;
const SETTLEMENT_BONUS: i16 = 2;
const ADVANCED_TRIBE_BONUS: i16 = 2;
const CAPITAL_MULTIPLIER: i16 = 2;
const COLONY_BONUS: i16 = 2;
const BONUS_PER_DEFENCE_BUILDING: i16 = 2;
const FORTIFIED_BONUS: i16 = 2;
/// Fortifying helps only a defender whose bonus is below this.
const FORTIFYING_LIMIT: i16 = 5;
/// The bonus is counted in quarters of the defender's strength.
const QUARTERS_IN_WHOLE: i16 = 4;
const QUARTERS_SHIFT: u32 = 2;

/// The original's `get_defense`: a defender's strength in eighths, raised by the settlement,
/// colony or terrain it stands on and by being fortified. Notes the bonuses that applied, the
/// settlement or colony defended, and the terrain's defence where it did not apply.
#[allow(clippy::too_many_arguments)]
pub fn get_defense(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    attacker_index: i16,
    fonts: PopupFonts,
) -> i16 {
    let defender = game.units.records[unit_index as usize];
    let attacker = game.units.records[attacker_index as usize];
    let (x, y) = square_of(&defender);
    let strength = get_combat(game, unit_index, false);
    game.combat.unused_terrain_defence = 0;
    let ground_bonus = if is_village(game, x, y) >= 0 {
        settlement_bonus(game, x, y)
    } else if is_colony(game, x, y) >= 0 {
        colony_bonus(game, host, controls, report, x, y, fonts)
    } else {
        terrain_bonus(game, &defender, &attacker)
    };
    let bonus = with_fortification(game, &defender, ground_bonus);
    bonus.wrapping_add(QUARTERS_IN_WHOLE).wrapping_mul(strength) >> QUARTERS_SHIFT
}

fn square_of(unit: &Unit) -> (i16, i16) {
    (i16::from(unit.x()), i16::from(unit.y()))
}

fn note_defending(game: &mut Game, flag: i16) {
    game.combat.flags[DEFENDING_SIDE] |= flag;
}

fn settlement_bonus(game: &mut Game, x: i16, y: i16) -> i16 {
    let village = find_village(game, x, y);
    game.combat.defending_settlement = village;
    let settlement = settlement_record(game, village);
    let tribe = i16::from(settlement.owner()) - FIRST_TRIBE_NATION;
    let mut bonus = SETTLEMENT_BONUS;
    if tribe_level(game, tribe) >= ADVANCED_LEVEL {
        bonus += ADVANCED_TRIBE_BONUS;
        note_defending(game, ADVANCED_TRIBE_FLAG);
    }
    if settlement.is_capital() {
        bonus *= CAPITAL_MULTIPLIER;
        note_defending(game, CAPITAL_FLAG);
    }
    note_defending(game, ON_SETTLEMENT_FLAG);
    bonus
}

/// Panics when the map marks a tribe's settlement where none is recorded: the original
/// would read the record before the first.
fn settlement_record(game: &Game, village: i16) -> Settlement {
    match usize::try_from(village)
        .ok()
        .and_then(|index| game.settlements.get(index))
    {
        Some(&settlement) => settlement,
        None => panic!("{ROUTINE} reads settlement {village}"),
    }
}

/// Panics for a settlement owned by no tribe: the original would read outside the tribes.
fn tribe_level(game: &Game, tribe: i16) -> u8 {
    match usize::try_from(tribe)
        .ok()
        .and_then(|index| game.tribes.get(index))
    {
        Some(record) => record.level(),
        None => panic!("{ROUTINE} reads the level of tribe {tribe}"),
    }
}

fn colony_bonus(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> i16 {
    let colony = find_colony(game, host, controls, report, x, y, fonts);
    game.combat.defending_colony = colony;
    set_colony(game, colony);
    let bonus = COLONY_BONUS + get_colony_defense(game) * BONUS_PER_DEFENCE_BUILDING;
    note_defending(game, IN_COLONY_FLAG);
    bonus
}

/// A European defender in the open gets nothing from the terrain against natives, nor
/// against a human player who has declared independence unless either side stands in a
/// colony; the report is told what it would have had.
fn terrain_bonus(game: &mut Game, defender: &Unit, attacker: &Unit) -> i16 {
    let (x, y) = square_of(defender);
    let terrain_defence = terrain_defence(game, terrain_at(game, x, y));
    let attacking_nation = attacker.owner_nation();
    let is_attacker_european = attacking_nation < EUROPEAN_NATION_COUNT;
    let is_attacker_human = is_attacker_european
        && game.nation_texts[usize::from(attacking_nation)].control() == NationControl::HUMAN;
    let is_war_of_independence = game.header.is_independence_declared() && is_attacker_human;
    let is_terrain_counted = defender.owner_nation() >= EUROPEAN_NATION_COUNT
        || (is_attacker_european && !is_war_of_independence);
    let is_fought_from_a_colony = is_attacker_human && {
        let (attacker_x, attacker_y) = square_of(attacker);
        is_colony(game, x, y) >= 0 || is_colony(game, attacker_x, attacker_y) >= 0
    };
    if is_terrain_counted || is_fought_from_a_colony {
        note_defending(game, TERRAIN_FLAG);
        return terrain_defence;
    }
    game.combat.unused_terrain_defence = terrain_defence;
    game.combat.flags[ATTACKING_SIDE] |= TERRAIN_FLAG;
    0
}

fn terrain_defence(game: &Game, terrain: i16) -> i16 {
    let position = field_position::<TerrainFacts>(terrain, DEFENCE_OFFSET);
    i16::from(table_byte(&game.terrain_facts, position, ROUTINE))
}

fn with_fortification(game: &mut Game, defender: &Unit, bonus: i16) -> i16 {
    let is_fortified_on_land = defender.orders() == Orders::FORTIFIED && !is_ship(defender.kind());
    if !is_fortified_on_land || bonus >= FORTIFYING_LIMIT {
        return bonus;
    }
    note_defending(game, FORTIFIED_FLAG);
    bonus + FORTIFIED_BONUS
}
