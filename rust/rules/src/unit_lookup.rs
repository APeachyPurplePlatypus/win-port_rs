//! Finding a unit in the unit table, and questions and marks that concern one unit.

use crate::cargo::{get_cargo, get_cargo_amount};
use crate::colonist::colonist_icon;
use crate::game::Game;
use crate::map::on_map;
use crate::unit::{Specialty, Unit, UnitKind};
use crate::unit_chain::next_unit;
use crate::unit_facts::{is_colonist, move_rate};
use crate::unit_table::{UnitTable, UNIT_TABLE_CAPACITY};
use crate::unit_type::{unit_type_byte, ICON_OFFSET};

/// Returned by the searches here when nothing answers.
pub const NOT_FOUND: i16 = -1;

fn is_in_unit_table(unit_index: i16) -> bool {
    unit_index >= 0 && (unit_index as usize) < UNIT_TABLE_CAPACITY
}

/// The record of a unit. Panics, naming `reader`, for a number outside the unit table, where
/// the original would read whatever lies beside the table.
fn unit_record<'a>(units: &'a UnitTable, unit_index: i16, reader: &str) -> &'a Unit {
    assert!(
        is_in_unit_table(unit_index),
        "{reader} reads unit {unit_index} of a table that holds {UNIT_TABLE_CAPACITY}"
    );
    &units.records[unit_index as usize]
}

/// The record of a unit, to change. Panics, naming `writer`, for a number outside the unit
/// table, where the original would overwrite whatever lies beside the table.
fn unit_record_mut<'a>(units: &'a mut UnitTable, unit_index: i16, writer: &str) -> &'a mut Unit {
    assert!(
        is_in_unit_table(unit_index),
        "{writer} writes unit {unit_index} of a table that holds {UNIT_TABLE_CAPACITY}"
    );
    &mut units.records[unit_index as usize]
}

const WEAKENED_FLAG: u8 = 0x80;

const PIONEERS_WITHOUT_SPECIALTY_ICON: i16 = 0x4a;
const SOLDIERS_WITHOUT_SPECIALTY_ICON: i16 = 0x4b;
const SCOUTS_WITHOUT_SPECIALTY_ICON: i16 = 0x4c;
const DRAGOONS_WITHOUT_SPECIALTY_ICON: i16 = 0x4d;
const MISSIONARIES_WITHOUT_SPECIALTY_ICON: i16 = 0x4e;
const WEAKENED_ARTILLERY_ICON: i16 = 0x42;

/// The original's `UnitIcon`: the number of the picture that shows a unit. A colonist is shown
/// by its speciality; an equipped unit whose colonist is not trained for the equipment, and
/// weakened artillery, have pictures of their own; anything else is shown by its kind.
pub fn unit_icon(game: &Game, unit_index: i16) -> i16 {
    let unit = unit_record(&game.units, unit_index, "unit_icon");
    let kind = unit.kind();
    let specialty = unit.specialty();
    let icon_of_kind = i16::from(unit_type_byte(
        &game.unit_types,
        kind,
        ICON_OFFSET,
        "unit_icon",
    ));
    let is_weakened = unit.condition_flags() & WEAKENED_FLAG != 0;
    match kind {
        UnitKind::COLONISTS => colonist_icon(i16::from(specialty.0)),
        UnitKind::PIONEERS if specialty != Specialty::PIONEER => PIONEERS_WITHOUT_SPECIALTY_ICON,
        UnitKind::SOLDIERS if specialty != Specialty::SOLDIER => SOLDIERS_WITHOUT_SPECIALTY_ICON,
        UnitKind::DRAGOONS if specialty != Specialty::SOLDIER => DRAGOONS_WITHOUT_SPECIALTY_ICON,
        UnitKind::SCOUTS if specialty != Specialty::SCOUT => SCOUTS_WITHOUT_SPECIALTY_ICON,
        UnitKind::MISSIONARIES if specialty != Specialty::MISSIONARY => {
            MISSIONARIES_WITHOUT_SPECIALTY_ICON
        }
        UnitKind::ARTILLERY if is_weakened => WEAKENED_ARTILLERY_ICON,
        _ => icon_of_kind,
    }
}

/// The colonists among the units on the colony routines' square, from the top of the chain
/// down, each with its place among them counted from zero.
///
/// The place is a 16-bit count that wraps, as the original's does. A chain that loops back on
/// itself never ends, here as in the original.
fn colonists_on_colony_square(game: &Game) -> impl Iterator<Item = (i16, i16)> + '_ {
    let mut unit_index = game.colony_square_first_unit;
    let units_in_chain = std::iter::from_fn(move || {
        if unit_index < 0 {
            return None;
        }
        let this_unit = unit_index;
        unit_index = next_unit(&game.units, this_unit);
        Some(this_unit)
    });
    units_in_chain
        .filter(|&unit_index| is_colonist(game, unit_index))
        .scan(NOT_FOUND, |place, unit_index| {
            *place = place.wrapping_add(1);
            Some((*place, unit_index))
        })
}

/// The original's `nth_unit_with_job`: the unit that is colonist number `place`, counted from
/// zero, among the units on the colony routines' square; -1 when there are not that many.
pub fn nth_unit_with_job(game: &Game, place: i16) -> i16 {
    colonists_on_colony_square(game)
        .find(|&(place_of_unit, _)| place_of_unit == place)
        .map_or(NOT_FOUND, |(_, unit_index)| unit_index)
}

/// The original's `guy_number_of_unit`: the colonist number a unit on the colony routines'
/// square answers to, which follows on from the current colony's population; -1 for a unit
/// that is not a colonist on that square.
///
/// The original's search ends at a number of zero or more, not at the unit: a negative number
/// is returned only once the chain has ended, and a chain that loops is gone round until the
/// number is no longer negative.
pub fn guy_number_of_unit(game: &Game, unit_index: i16) -> i16 {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let mut colonist_number = NOT_FOUND;
    for (place, colonist_unit) in colonists_on_colony_square(game) {
        if colonist_unit != unit_index {
            continue;
        }
        colonist_number = population.wrapping_add(place);
        if colonist_number >= 0 {
            break;
        }
    }
    colonist_number
}

const SENTRY_ORDERS: u8 = 1;
const FORTIFIED_ORDERS: u8 = 6;

/// The original's `unit_is_active`: whether a unit can be given a move now. It must exist, be
/// on the map, belong to the nation whose turn it is, be neither on sentry nor fortified, not
/// be a damaged ship, and have moves left.
pub fn unit_is_active(game: &Game, unit_index: i16) -> bool {
    if unit_index < 0 || game.header.unit_count() <= unit_index {
        return false;
    }
    let unit = unit_record(&game.units, unit_index, "unit_is_active");
    if !on_map(game.map_size, i16::from(unit.x()), i16::from(unit.y())) {
        return false;
    }
    let is_turn_of_owner = unit.owner_nation() == game.header.turn_nation() as u8;
    let is_awaiting_orders = unit.orders() != SENTRY_ORDERS && unit.orders() != FORTIFIED_ORDERS;
    let is_out_of_action =
        unit.condition_flags() & WEAKENED_FLAG != 0 && unit.kind() != UnitKind::ARTILLERY;
    is_turn_of_owner
        && is_awaiting_orders
        && !is_out_of_action
        && move_rate(game, unit_index) > unit.moves_used()
}

const DESTINATION_BITS: u32 = 4;
const ROUTE_MASK: u8 = 0x0f;

/// The original's `set_unit_dest`: stores a number in the upper half of the byte whose lower
/// half is the unit's trade route. Only the low four bits of the number fit.
pub fn set_unit_dest(units: &mut UnitTable, unit_index: i16, destination: i16) {
    let unit = unit_record_mut(units, unit_index, "set_unit_dest");
    let route_half = unit.specialty().0 as u8 & ROUTE_MASK;
    let destination_half = (destination as u8) << DESTINATION_BITS;
    unit.set_specialty(Specialty((route_half | destination_half) as i8));
}

const SEEN_BY_FIRST_NATION_FLAG: u32 = 0x10;
const SHIFT_COUNT_MASK: u32 = 0x1f;

/// The flag in a unit's owner byte that says `nation` has seen it; no flag at all for a number
/// that is not a European nation's.
///
/// The original shifts a 16-bit register and keeps the low byte, on a processor that uses only
/// the low five bits of the shift count: nations 32 to 35 give the flags of nations 0 to 3.
fn seen_by_flag(nation: i16) -> u8 {
    let shift_count = nation as u32 & SHIFT_COUNT_MASK;
    (SEEN_BY_FIRST_NATION_FLAG << shift_count) as u8
}

/// The original's `spot_unit`: marks a unit as seen by a nation, which lets the map draw it for
/// that nation. A negative unit number is ignored.
pub fn spot_unit(units: &mut UnitTable, unit_index: i16, nation: i16) {
    if unit_index < 0 {
        return;
    }
    let unit = unit_record_mut(units, unit_index, "spot_unit");
    unit.set_owner_and_flags(unit.owner_and_flags() | seen_by_flag(nation));
}

/// The original's `find_cargo`: the first of a unit's cargo slots that holds `goods`, or -1.
/// When there is one, the amount it holds is left in the game for the caller.
pub fn find_cargo(game: &mut Game, unit_index: i16, goods: i16) -> i16 {
    let slots_in_use = i16::from(unit_record(&game.units, unit_index, "find_cargo").cargo_count());
    let slot_found =
        (0..slots_in_use).find(|&slot| get_cargo(&game.units, unit_index, slot) == goods);
    match slot_found {
        Some(slot) => {
            game.found_cargo_amount = get_cargo_amount(&game.units, unit_index, slot);
            slot
        }
        None => NOT_FOUND,
    }
}
