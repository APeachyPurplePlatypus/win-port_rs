//! Tallies over all the units on one square.

use crate::arithmetic::max_int_1038_86a6;
use crate::combat_strength::get_combat;
use crate::game::Game;
use crate::map_planes::terrain_is_ocean;
use crate::unit::{Specialty, Unit, UnitKind};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET, HAMMERS_OFFSET, HOLDS_OFFSET};

/// The tallies [`stack_check`] knows, numbered as the original numbers them. Any other
/// number tallies nothing.
pub const HAMMERS_TO_BUILD: i16 = 0;
pub const UNITS: i16 = 2;
pub const PIONEERS: i16 = 3;
pub const ARMED_UNITS: i16 = 4;
pub const SCOUTS: i16 = 5;
pub const ARMED_UNITS_AND_VETERANS: i16 = 6;
pub const LAND_UNITS_THAT_ATTACK: i16 = 10;
pub const STRENGTH_IN_ITS_ELEMENT: i16 = 11;
pub const ARTILLERY: i16 = 12;
pub const CARGO_SLOTS: i16 = 13;
pub const LARGEST_SOUND_SHIP: i16 = 14;

const WEAKEST_ATTACK_THAT_COUNTS: u8 = 2;

/// The original's `stack_check`: one tally over every unit on a unit's square, from the top
/// of the square down. Finding strengths notes each unit as an attacker, as `get_combat`
/// does.
pub fn stack_check(game: &mut Game, unit_index: i16, tally: i16) -> i16 {
    let mut total = 0;
    let mut current_unit = top_unit(&game.units, unit_index);
    while current_unit >= 0 {
        total = total_with_unit(game, tally, total, current_unit);
        current_unit = next_unit(&game.units, current_unit);
    }
    total
}

fn total_with_unit(game: &mut Game, tally: i16, total: i16, unit_index: i16) -> i16 {
    const ROUTINE: &str = "stack_check";

    let unit = game.units.records[unit_index as usize];
    let kind = unit.kind();
    let byte_of_kind = |offset| unit_type_byte(&game.unit_types, kind, offset, ROUTINE);
    match tally {
        HAMMERS_TO_BUILD => total.wrapping_add(i16::from(byte_of_kind(HAMMERS_OFFSET))),
        UNITS => total.wrapping_add(1),
        PIONEERS => counted_if(kind == UnitKind::PIONEERS, total),
        ARMED_UNITS => {
            let with_armed_colonists = counted_if(is_armed_colonist(kind), total);
            counted_if(is_trained_soldier(kind), with_armed_colonists)
        }
        ARMED_UNITS_AND_VETERANS => {
            let is_armed_or_veteran = is_armed_colonist(kind) || is_veteran(&unit);
            let with_colonists = counted_if(is_armed_or_veteran, total);
            counted_if(is_trained_soldier(kind), with_colonists)
        }
        SCOUTS => counted_if(kind == UnitKind::SCOUTS, total),
        LAND_UNITS_THAT_ATTACK => {
            let attacks =
                !is_ship(kind) && byte_of_kind(ATTACK_OFFSET) >= WEAKEST_ATTACK_THAT_COUNTS;
            counted_if(attacks, total)
        }
        STRENGTH_IN_ITS_ELEMENT => {
            let is_on_water = terrain_is_ocean(game, i16::from(unit.x()), i16::from(unit.y()));
            if is_on_water != is_ship(kind) {
                return total;
            }
            total.wrapping_add(get_combat(game, unit_index, true))
        }
        ARTILLERY => counted_if(kind == UnitKind::ARTILLERY, total),
        CARGO_SLOTS if is_ship(kind) => total.wrapping_add(i16::from(byte_of_kind(HOLDS_OFFSET))),
        LARGEST_SOUND_SHIP if is_ship(kind) && !unit.is_damaged() => {
            max_int_1038_86a6(total, i16::from(byte_of_kind(HOLDS_OFFSET)))
        }
        _ => total,
    }
}

fn counted_if(is_counted: bool, total: i16) -> i16 {
    total.wrapping_add(i16::from(is_counted))
}

fn is_armed_colonist(kind: UnitKind) -> bool {
    kind == UnitKind::SOLDIERS || kind == UnitKind::DRAGOONS
}

fn is_trained_soldier(kind: UnitKind) -> bool {
    (UnitKind::REGULARS.0..=UnitKind::CONTINENTAL_ARMY.0).contains(&kind.0)
}

fn is_veteran(unit: &Unit) -> bool {
    unit.specialty() == Specialty::SOLDIER
}
