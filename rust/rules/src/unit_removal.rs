//! Taking a unit out of the game.

use crate::game::Game;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::unit_chain::pick_up_unit;

/// The original's `delete_unit`: removes a unit. Its owner's count of units drops, or its
/// home settlement notes the loss; it leaves its square; the units after it in the table
/// move down one place, and every note of a unit past it follows. A negative unit is
/// ignored.
pub fn delete_unit(game: &mut Game, unit_index: i16) {
    if unit_index < 0 {
        return;
    }
    note_loss_to_owner(game, unit_index);
    pick_up_unit(game, unit_index);
    close_gap_in_table(game, unit_index);
    renumber_units_past(game, unit_index);
}

fn note_loss_to_owner(game: &mut Game, unit_index: i16) {
    let unit = game.units.records[unit_index as usize];
    let owner = unit.owner_nation();
    if owner < EUROPEAN_NATION_COUNT {
        let unit_count = &mut game.standings.unit_counts[usize::from(owner)];
        *unit_count = unit_count.wrapping_sub(1);
    } else if unit.home() >= 0 {
        let home = unit.home() as usize;
        assert!(
            home < game.settlements.len(),
            "delete_unit notes a loss in settlement {home}, past the table of settlements"
        );
        game.settlements[home].note_lost_unit();
    }
}

// BUG(1995) A1: the last live record is copied down but not cleared, so its bytes stay in
// the slot just past the new count, where the throwaway unit is later made.
fn close_gap_in_table(game: &mut Game, removed_unit: i16) {
    let last_unit = game.header.unit_count().wrapping_sub(1);
    for unit_index in removed_unit..last_unit {
        game.units.records[unit_index as usize] = game.units.records[unit_index as usize + 1];
    }
    game.header.set_unit_count(last_unit);
}

fn renumber_units_past(game: &mut Game, removed_unit: i16) {
    for unit in &mut game.units.records[..game.header.unit_count().max(0) as usize] {
        if unit.unit_above() > removed_unit {
            unit.set_unit_above(unit.unit_above() - 1);
        }
        if unit.unit_below() > removed_unit {
            unit.set_unit_below(unit.unit_below() - 1);
        }
    }
    let selected_unit = game.header.selected_unit();
    if selected_unit != 0 && selected_unit >= removed_unit {
        game.header.set_selected_unit(selected_unit - 1);
    }
}
