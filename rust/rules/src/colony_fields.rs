//! The squares around the current colony that its people work.

use crate::colony::{Colony, WORKPLACES_OFFSET};
use crate::colony_facts::colony_map_status;
use crate::directions::field_index;
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::feature_set;
use crate::record::{field_position, table_byte};

const NOBODY: i8 = -1;
/// The feature bit of land that has been paid for or taken from the tribe that claimed it.
const CLAIM_SETTLED_FEATURE: i16 = 0x10;
/// Where the colony itself is on the colony screen's map of five squares by five.
const MIDDLE_OF_COLONY_MAP: i16 = 2;

/// The original's `get_field`: the colonist of the current colony who works a place of the
/// colony screen's map, or -1 for nobody and for a place that is not a field.
pub fn get_field(game: &Game, column: i16, row: i16) -> i8 {
    let field = field_index(&game.steps, column, row);
    if field < 0 {
        return NOBODY;
    }
    let current_colony = game.current.colony_record as i16;
    let position = field_position::<Colony>(current_colony, WORKPLACES_OFFSET) + i32::from(field);
    table_byte(&game.colonies, position, "get_field") as i8
}

/// The original's `set_indian`: marks the square at a place of the colony screen's map as
/// land whose claim is settled, or as not. A place that is not a field is left alone.
pub fn set_indian(game: &mut Game, column: i16, row: i16, is_settled: bool) {
    if field_index(&game.steps, column, row) < 0 {
        return;
    }
    let colony = game.colonies[game.current.colony_record];
    let x = column.wrapping_add(i16::from(colony.x()) - MIDDLE_OF_COLONY_MAP);
    let y = row.wrapping_add(i16::from(colony.y()) - MIDDLE_OF_COLONY_MAP);
    feature_set(game, x, y, CLAIM_SETTLED_FEATURE, is_settled);
}

const COLONY_MAP_SIDE: i16 = 5;

/// The original's `colonist_find`: the place of the colony screen's map that names a
/// colonist as its worker, the last such place in reading order when several do. Asked
/// about nobody, it finds the places that are not fields as well as the fields left idle.
pub fn colonist_find(game: &Game, colonist: i8) -> Option<(i16, i16)> {
    let mut last_place = None;
    for row in 0..COLONY_MAP_SIDE {
        for column in 0..COLONY_MAP_SIDE {
            if get_field(game, column, row) == colonist {
                last_place = Some((column, row));
            }
        }
    }
    last_place
}

pub const MAP_STATUS_COUNT: usize = 4;
pub type FieldsReached = [u8; MAP_STATUS_COUNT];

/// How many of the field steps lead to squares the current colony reaches: more with each
/// town hall it has built past its first.
///
/// Panics, naming `routine`, when the game's files give more steps than there are: the
/// original would read whatever follows its table of steps.
pub fn reached_field_count(game: &Game, routine: &str) -> usize {
    let map_status = colony_map_status(game);
    let reached_count = usize::from(game.fields_reached[(map_status - 1) as usize]);
    let step_count = game.steps.field_column_steps.len();
    assert!(
        reached_count <= step_count,
        "{routine} reads {reached_count} field steps of a table that holds {step_count}"
    );
    reached_count
}

/// The original's `colony_owns_tile`: whether a square is the current colony's own or one
/// its fields reach. Squares are compared by the low bytes of their columns and rows.
pub fn colony_owns_tile(game: &Game, x: i16, y: i16) -> bool {
    if !on_map(game.map_size, x, y) {
        return false;
    }
    let reached_count = reached_field_count(game, "colony_owns_tile");
    let colony = game.colonies[game.current.colony_record];
    if colony.x() == x as u8 && colony.y() == y as u8 {
        return true;
    }
    let column_steps = &game.steps.field_column_steps[..reached_count];
    let row_steps = &game.steps.field_row_steps[..reached_count];
    column_steps
        .iter()
        .zip(row_steps)
        .any(|(column_step, row_step)| {
            colony.x().wrapping_add(*column_step as u8) == x as u8
                && colony.y().wrapping_add(*row_step as u8) == y as u8
        })
}
