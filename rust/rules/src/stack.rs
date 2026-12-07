//! Tallies over, and orders for, all the units on one square.

use crate::arithmetic::max_int_1038_86a6;
use crate::combat_strength::get_combat;
use crate::game::Game;
use crate::map_planes::terrain_is_ocean;
use crate::record::{field_position, table_byte_mut};
use crate::unit::{self, Specialty, Unit, UnitKind};
use crate::unit_chain::{move_to_bottom, next_unit, top_unit};
use crate::unit_facts::{is_ship, unspot_unit};
use crate::unit_type::{
    unit_type_byte, ATTACK_OFFSET, FLAGS_OFFSET, HAMMERS_OFFSET, HOLDS_OFFSET, SIZE_OFFSET,
};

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

/// How many ships' room [`cargo_check`] has space to note.
const SHIPS_NOTED_AT_MOST: usize = 0x40;
/// A unit kind of this size or more is never carried, so it needs no room.
const SIZE_NEVER_CARRIED: u8 = 0x63;

fn units_on_square_from_top(game: &Game, unit_index: i16) -> Vec<i16> {
    let mut units = Vec::new();
    let mut current_unit = top_unit(&game.units, unit_index);
    while current_unit >= 0 {
        units.push(current_unit);
        current_unit = next_unit(&game.units, current_unit);
    }
    units
}

/// The original's `cargo_check`: how much room a ship on a unit's square has left once
/// every unit on the square that is not a ship has a place aboard one, or nought when they
/// do not all fit, when there is no ship, or when no ship has `room_needed`. With
/// `only_last_ship` the unit is first sent to the bottom of its square and only the last
/// ship's room is given; otherwise the first ship's that has room.
pub fn cargo_check(
    game: &mut Game,
    unit_index: i16,
    room_needed: i16,
    only_last_ship: bool,
) -> i16 {
    const ROUTINE: &str = "cargo_check";

    if only_last_ship {
        move_to_bottom(game, unit_index);
    }
    let units = units_on_square_from_top(game, unit_index);
    let kind_of = |unit: i16| game.units.records[unit as usize].kind();
    let byte_of_kind = |kind, offset| unit_type_byte(&game.unit_types, kind, offset, ROUTINE);

    let mut rooms: Vec<u8> = units
        .iter()
        .filter(|unit| is_ship(kind_of(**unit)))
        .map(|unit| {
            let cargo_count = game.units.records[*unit as usize].cargo_count();
            byte_of_kind(kind_of(*unit), HOLDS_OFFSET).wrapping_sub(cargo_count)
        })
        .collect();
    assert!(
        rooms.len() <= SHIPS_NOTED_AT_MOST,
        "{ROUTINE} notes the room of {} ships, past the {SHIPS_NOTED_AT_MOST} it has space for",
        rooms.len()
    );

    for unit in units.iter().filter(|unit| !is_ship(kind_of(**unit))) {
        let size = byte_of_kind(kind_of(*unit), SIZE_OFFSET);
        if size >= SIZE_NEVER_CARRIED {
            continue;
        }
        let Some(room) = rooms.iter_mut().find(|room| **room >= size) else {
            return 0;
        };
        *room -= size;
    }

    let room_needed = room_needed as u8;
    let room_found = if only_last_ship {
        rooms.last().filter(|room| **room >= room_needed)
    } else {
        rooms
            .iter()
            .find(|room| **room >= room_needed && **room != 0)
    };
    room_found.map_or(0, |room| i16::from(*room))
}

const CARRIED_AS_PASSENGER_FLAG: u8 = 0x40;
const NO_UNIT: i16 = -1;

/// The original's `passenger`: among a unit and those below it on its square, the unit of
/// the highest kind whose kind is flagged as one carried as a passenger, the first of them
/// when several are of that kind; -1 when there is none.
pub fn passenger(game: &Game, unit_index: i16) -> i16 {
    let mut best_unit = NO_UNIT;
    let mut current_unit = unit_index;
    while current_unit >= 0 {
        let kind = game.units.records[current_unit as usize].kind();
        let kind_flags = unit_type_byte(&game.unit_types, kind, FLAGS_OFFSET, "passenger");
        let is_passenger = kind_flags & CARRIED_AS_PASSENGER_FLAG != 0;
        if is_passenger
            && (best_unit < 0 || kind.0 > game.units.records[best_unit as usize].kind().0)
        {
            best_unit = current_unit;
        }
        current_unit = next_unit(&game.units, current_unit);
    }
    best_unit
}

/// The original's `unspot_stack`: clears, for every unit on a unit's square, the flags that
/// say who has seen it.
pub fn unspot_stack(game: &mut Game, unit_index: i16) {
    let mut current_index = top_unit(&game.units, unit_index);
    while current_index >= 0 {
        unspot_unit(game, current_index);
        current_index = next_unit(&game.units, current_index);
    }
}

/// The original's `issue_stack_orders`: gives every unit on a unit's square the same
/// orders. Only the low byte of the orders is kept.
pub fn issue_stack_orders(game: &mut Game, unit_index: i16, orders: i16) {
    let mut current_index = top_unit(&game.units, unit_index);
    while current_index >= 0 {
        let position = field_position::<Unit>(current_index, unit::ORDERS_OFFSET);
        *table_byte_mut(&mut game.units.records, position, "issue_stack_orders") = orders as u8;
        current_index = next_unit(&game.units, current_index);
    }
}
