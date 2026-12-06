//! Questions about one unit that its record and its kind's table entry answer.

use crate::cargo::{get_cargo, get_cargo_amount};
use crate::game::Game;
use crate::nation::has_father;
use crate::unit::{Unit, UnitKind};
use crate::unit_type::{unit_type_byte, unit_type_job, HOLDS_OFFSET, MOVES_OFFSET};

const FERDINAND_MAGELLAN: i16 = 5;
/// Moves are counted in thirds, so this is one whole move.
const MAGELLAN_EXTRA_MOVES: u8 = 3;

/// Whether a unit kind is one of the six ships.
pub fn is_ship(kind: UnitKind) -> bool {
    (UnitKind::FIRST_SHIP.0..=UnitKind::LAST_SHIP.0).contains(&kind.0)
}

fn unit_record(game: &Game, unit_index: i16) -> &Unit {
    &game.units.records[unit_index as usize]
}

/// The original's `move_rate`: a unit's movement allowance in thirds of a move, one move more
/// for a ship whose nation has Magellan. The sum is kept in a byte.
pub fn move_rate(game: &Game, unit_index: i16) -> u8 {
    let unit = unit_record(game, unit_index);
    let moves_of_kind = unit_type_byte(&game.unit_types, unit.kind(), MOVES_OFFSET, "move_rate");
    let owner_has_magellan = has_father(
        &game.nations,
        i16::from(unit.owner_nation()),
        FERDINAND_MAGELLAN,
    );
    if owner_has_magellan && is_ship(unit.kind()) {
        moves_of_kind.wrapping_add(MAGELLAN_EXTRA_MOVES)
    } else {
        moves_of_kind
    }
}

/// The original's `job_of_unit`: the job a unit's kind does as a colonist, negative for a
/// kind that is not a colonist.
pub fn job_of_unit(game: &Game, unit_index: i16) -> i16 {
    let kind = unit_record(game, unit_index).kind();
    i16::from(unit_type_job(&game.unit_type_jobs, kind, "job_of_unit"))
}

/// The original's `is_colonist`: whether a unit's kind is a colonist rather than a ship, a
/// wagon or the like.
pub fn is_colonist(game: &Game, unit_index: i16) -> bool {
    let kind = unit_record(game, unit_index).kind();
    unit_type_job(&game.unit_type_jobs, kind, "is_colonist") >= 0
}

const FULL_SLOT_AMOUNT: i16 = 100;

/// What [`cargo_holds_free`] finds: the slots a goods can go into and the amount they take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CargoRoom {
    pub usable_slots: i16,
    pub amount: i16,
}

/// The original's `cargo_holds_free`: how much more of `goods` a unit can take. Each unused
/// slot takes a full load; only a unit with no unused slot has its part-filled slots of that
/// goods counted.
pub fn cargo_holds_free(game: &Game, unit_index: i16, goods: i16) -> CargoRoom {
    let unit = unit_record(game, unit_index);
    let slots_of_kind = unit_type_byte(
        &game.unit_types,
        unit.kind(),
        HOLDS_OFFSET,
        "cargo_holds_free",
    );
    let slots_in_use = i16::from(unit.cargo_count());
    let unused_slots = i16::from(slots_of_kind) - slots_in_use;
    let mut room = CargoRoom {
        usable_slots: unused_slots,
        amount: unused_slots.wrapping_mul(FULL_SLOT_AMOUNT),
    };
    if unused_slots != 0 {
        return room;
    }
    for slot in 0..slots_in_use {
        if get_cargo(&game.units, unit_index, slot) != goods {
            continue;
        }
        let amount_held = get_cargo_amount(&game.units, unit_index, slot);
        if amount_held < FULL_SLOT_AMOUNT {
            room.usable_slots = room.usable_slots.wrapping_add(1);
            room.amount = room
                .amount
                .wrapping_add(FULL_SLOT_AMOUNT.wrapping_sub(amount_held));
        }
    }
    room
}
