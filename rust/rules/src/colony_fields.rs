//! The squares around the current colony that its people work.

use crate::colony::{Colony, WORKPLACES_OFFSET};
use crate::directions::field_index;
use crate::game::Game;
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
