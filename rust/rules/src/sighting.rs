//! Which European powers have seen a unit.

use crate::arithmetic::shift_left_in_sixteen_bits;
use crate::directions::in_view;
use crate::game::Game;
use crate::map_planes::owner_of;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::record::{field_position, table_byte_mut};
use crate::unit::{Unit, OWNER_AND_FLAGS_OFFSET};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_table::UnitTable;

/// The flag that says the first European power has seen the unit; the next three powers'
/// flags follow it.
const SEEN_BY_FIRST_NATION: u16 = 0x10;

/// The original's `spot_unit`: marks a unit as seen by a European power. A negative unit is
/// no unit. The nation is not checked: one past the fourth sets no flag.
pub fn spot_unit(units: &mut UnitTable, unit_index: i16, nation: i16) {
    if unit_index < 0 {
        return;
    }
    let seen_by_nation = shift_left_in_sixteen_bits(SEEN_BY_FIRST_NATION, nation) as u8;
    let position = field_position::<Unit>(unit_index, OWNER_AND_FLAGS_OFFSET);
    *table_byte_mut(&mut units.records, position, "spot_unit") |= seen_by_nation;
}

/// The original's `spot_stack`: marks every unit on a unit's square as seen by a European
/// power.
pub fn spot_stack(units: &mut UnitTable, unit_index: i16, nation: i16) {
    let mut current_unit = top_unit(units, unit_index);
    while current_unit >= 0 {
        spot_unit(units, current_unit, nation);
        current_unit = next_unit(units, current_unit);
    }
}

/// The original's `possibly_spot_stack`: every European power that has a unit or a colony
/// beside a unit's square sees all the units on that square.
pub fn possibly_spot_stack(game: &mut Game, unit_index: i16) {
    let unit = game.units.records[unit_index as usize];
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        if in_view(game, i16::from(unit.x()), i16::from(unit.y()), nation) {
            spot_stack(&mut game.units, unit_index, nation);
        }
    }
}

/// The original's `additional_spotting`: sets flags on a unit and on every unit below it on
/// its square. Only the low byte of the flags is kept.
pub fn additional_spotting(units: &mut UnitTable, unit_index: i16, flags: i16) {
    let mut current_unit = unit_index;
    while current_unit >= 0 {
        let position = field_position::<Unit>(current_unit, OWNER_AND_FLAGS_OFFSET);
        *table_byte_mut(&mut units.records, position, "additional_spotting") |= flags as u8;
        current_unit = next_unit(units, current_unit);
    }
}

/// The original's `get_spotting`: the flags of the European powers that see a square: each
/// with a unit or a colony beside it and, when a European power asks, the nation that holds
/// the square, whose flag is no flag when nobody or a tribe holds it.
pub fn get_spotting(game: &Game, x: i16, y: i16, nation: i16) -> i16 {
    let mut seen_by: u16 = 0;
    if nation < i16::from(EUROPEAN_NATION_COUNT) {
        let holder = i16::from(owner_of(game, x, y));
        seen_by |= shift_left_in_sixteen_bits(SEEN_BY_FIRST_NATION, holder);
    }
    for viewer in 0..i16::from(EUROPEAN_NATION_COUNT) {
        if in_view(game, x, y, viewer) {
            seen_by |= shift_left_in_sixteen_bits(SEEN_BY_FIRST_NATION, viewer);
        }
    }
    seen_by as i16
}
