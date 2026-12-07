//! Taking a European power out of the game.

use crate::diplomacy::{treaty_off, treaty_on};
use crate::game::Game;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::unit_removal::delete_unit;
use crate::unit_table::UNIT_TABLE_CAPACITY;

/// The terms a defeated power's treaties with the two sides of the war lose.
const TERMS_ENDED: i16 = 0x0b;
/// The terms they gain.
const TERMS_IMPOSED: i16 = 0x60;

/// The original's `intern`: takes a European power out of the game. Its treaties with the
/// player's nation and with the mother country lose some terms and gain others, every unit
/// it owns is removed, from the last in the table to the first, and it is marked defeated.
///
/// Panics for a nation that is no European power, whose mark the original would write
/// beside the table of the powers' names, and for a count of units past the unit table.
pub fn intern(game: &mut Game, nation: i16) {
    let sides = [game.header.player_nation(), game.header.mother_country()];
    for side in sides {
        treaty_off(
            &mut game.nations,
            &mut game.tribes,
            nation,
            side,
            TERMS_ENDED,
        );
    }
    for side in sides {
        treaty_on(
            &mut game.nations,
            &mut game.tribes,
            nation,
            side,
            TERMS_IMPOSED,
        );
    }

    let unit_count = game.header.unit_count();
    assert!(
        i32::from(unit_count) <= UNIT_TABLE_CAPACITY as i32,
        "intern would pass over {unit_count} units of a table that holds {UNIT_TABLE_CAPACITY}"
    );
    for unit_index in (0..unit_count).rev() {
        // The original compares the low bytes of the owner and of the nation.
        if game.units.records[unit_index as usize].owner_nation() == nation as u8 {
            delete_unit(game, unit_index);
        }
    }

    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "intern marks nation {nation} defeated in a table that holds {EUROPEAN_NATION_COUNT}"
    );
    game.nation_texts[nation as usize].set_control(NationControl::DEFEATED);
}
