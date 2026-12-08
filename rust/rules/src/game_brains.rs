//! The record of the routines that take the game through its turns, power by power and
//! unit by unit.

use crate::arithmetic::max_int_1008_ce9c;
use crate::current::set_europe;
use crate::game::Game;
use crate::nation::{Nation, EUROPEAN_NATION_COUNT, PRICES_OFFSET};
use crate::record::{field_position, table_byte, table_byte_mut};
use crate::unit::{self, Unit};

/// What the turn routines keep between calls. The first number's meaning is not known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameBrains {
    pub first_number: i16,
    pub step: i16,
    pub phase: i16,
    pub awaiting_human: i16,
    pub nation: i16,
    pub unit_held: i16,
}

const PHASE_AFTER_RESET: i16 = 100;
const PHASE_FOR_THE_NEXT_UNIT: i16 = 0;
const FIRST_NUMBER_AT_START: i16 = -1;
const GO_TO_ORDERS: u8 = 3;

/// The original's `GameBrains_Reset`: puts the turn routines back to where no turn is
/// under way.
pub fn game_brains_reset(brains: &mut GameBrains) {
    brains.phase = PHASE_AFTER_RESET;
    brains.awaiting_human = 0;
    brains.step = 0;
}

/// The original's `GameBrains_NextUnitTurn`: has the turn routines go on to the next unit.
pub fn game_brains_next_unit_turn(brains: &mut GameBrains) {
    brains.phase = PHASE_FOR_THE_NEXT_UNIT;
}

/// What goods are counted as worth to a power: one less than their price in Europe, and
/// never less than nothing.
fn goods_value(game: &Game, goods: usize) -> u8 {
    const ROUTINE: &str = "GameBrains_Init";
    let prices = field_position::<Nation>(game.current.nation, PRICES_OFFSET);
    let price = table_byte(&game.nations, prices + goods as i32, ROUTINE) as i8;
    max_int_1008_ce9c(0, i16::from(price) - 1) as u8
}

/// The original's `GameBrains_Init`: marks a game as under way and starts the turn
/// routines from their beginning. For a game that was loaded it also works out what each
/// kind of goods is worth to each power, which leaves the last power current.
pub fn game_brains_init(game: &mut Game) {
    game.header.set_game_in_progress(1);
    if game.is_loaded {
        for nation in 0..EUROPEAN_NATION_COUNT {
            set_europe(game, i16::from(nation));
            game.goods_values[usize::from(nation)] =
                std::array::from_fn(|goods| goods_value(game, goods));
        }
    }
    game.brains.awaiting_human = 0;
    game.brains.step = 0;
    game.brains.first_number = FIRST_NUMBER_AT_START;
}

/// The original's `GameBrains_UnitGotoXY`: orders the unit the player is giving orders to
/// to go to a square, of whose column and row only the low bytes are kept, and has the
/// turn routines go on to the next unit. Always answers nought.
pub fn game_brains_unit_goto_xy(game: &mut Game, x: i16, y: i16) -> i16 {
    const ROUTINE: &str = "GameBrains_UnitGotoXY";
    let orders_given = [
        (unit::ORDERS_OFFSET, GO_TO_ORDERS),
        (unit::DESTINATION_X_OFFSET, x as u8),
        (unit::DESTINATION_Y_OFFSET, y as u8),
    ];
    for (field_offset, byte) in orders_given {
        let position = field_position::<Unit>(game.header.selected_unit(), field_offset);
        *table_byte_mut(&mut game.units.records, position, ROUTINE) = byte;
    }
    game.brains.phase = PHASE_FOR_THE_NEXT_UNIT;
    0
}

/// The original's `get_w_6`: whether the turn is waiting for the human player.
pub fn get_w_6(brains: &GameBrains) -> i16 {
    brains.awaiting_human
}

/// The original's `panel_clear_4`: sets the turn's phase back to nought. The original is
/// also handed a second number, which it never reads.
pub fn panel_clear_4(brains: &mut GameBrains) {
    brains.phase = PHASE_FOR_THE_NEXT_UNIT;
}
