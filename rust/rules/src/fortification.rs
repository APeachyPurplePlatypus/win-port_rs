//! Units dug in beside a colony.

use crate::directions::DIRECTION_COUNT;
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::is_colony;
use crate::unit::Orders;
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET};

/// A unit kind that attacks no harder than this does not threaten a colony.
const ATTACK_OF_THE_HARMLESS: u8 = 1;

/// The original's `unfortify`: clears the orders of every unit of `owner` that can attack
/// on land and is fortified, or fortifying, beside a colony of `nation`. Only the low byte
/// of `owner` counts.
pub fn unfortify(game: &mut Game, nation: i16, owner: i16) {
    for unit_index in 0..game.header.unit_count() {
        if threatens_colony_of(game, unit_index, nation, owner) {
            let unit = &mut game.units.records[unit_index as usize];
            if [Orders::FORTIFY, Orders::FORTIFIED].contains(&unit.orders()) {
                unit.set_orders(Orders::NONE);
            }
        }
    }
}

fn threatens_colony_of(game: &Game, unit_index: i16, nation: i16, owner: i16) -> bool {
    let unit = game.units.records[unit_index as usize];
    if unit.owner_nation() != owner as u8 || is_ship(unit.kind()) {
        return false;
    }
    let attack = unit_type_byte(&game.unit_types, unit.kind(), ATTACK_OFFSET, "unfortify");
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    if attack <= ATTACK_OF_THE_HARMLESS || !on_map(game.map_size, x, y) {
        return false;
    }
    (0..DIRECTION_COUNT).any(|direction| {
        let (neighbour_x, neighbour_y) = game.steps.neighbour(x, y, direction);
        is_colony(game, neighbour_x, neighbour_y) == nation
    })
}
