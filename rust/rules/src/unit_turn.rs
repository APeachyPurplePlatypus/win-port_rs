//! The end of a unit's turn.

use crate::game::Game;
use crate::game_brains::panel_clear_4;
use crate::unit::Orders;
use crate::unit_facts::move_rate;

/// The original's `end_unit_turn`: marks the whole of a unit's movement allowance as spent
/// and, for the selected unit, sets the turn's phase to the one that looks for the next unit.
pub fn end_unit_turn(game: &mut Game, unit_index: i16) {
    let allowance = move_rate(game, unit_index);
    game.units.records[unit_index as usize].set_moves_used(allowance);
    if game.header.selected_unit() == unit_index {
        panel_clear_4(&mut game.brains);
    }
}

/// The original's `orders_hold`: ends the turn of the selected unit.
pub fn orders_hold(game: &mut Game) {
    end_unit_turn(game, game.header.selected_unit());
}

/// The original's `perform_orders_fortify`: fortifies a unit and ends its turn.
pub fn perform_orders_fortify(game: &mut Game, unit_index: i16) {
    game.units.records[unit_index as usize].set_orders(Orders::FORTIFIED);
    end_unit_turn(game, unit_index);
}
