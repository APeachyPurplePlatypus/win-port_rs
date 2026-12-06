//! What a unit carries.

use crate::game::Game;
use crate::record::{field_position, table_byte};
use crate::unit::{Unit, CARGO_OFFSET, HOLD_OFFSET};
use crate::unit_table::UnitTable;

/// Returned by [`get_cargo`] for a slot the unit is not using.
pub const EMPTY_SLOT: i16 = -1;

const GOODS_BITS: u8 = 4;
const GOODS_MASK: u8 = 0x0f;

/// The original's `get_cargo`: the goods in one of a unit's cargo slots. Two slots share a
/// byte, the even slot in its low half.
pub fn get_cargo(units: &UnitTable, unit_index: i16, slot: i16) -> i16 {
    let unit = &units.records[unit_index as usize];
    if i16::from(unit.cargo_count()) <= slot {
        return EMPTY_SLOT;
    }
    let position = field_position::<Unit>(unit_index, CARGO_OFFSET) + i32::from(slot >> 1);
    let shared_byte = table_byte(&units.records, position, "get_cargo");
    let is_upper_half = slot & 1 != 0;
    let goods = if is_upper_half {
        shared_byte >> GOODS_BITS
    } else {
        shared_byte & GOODS_MASK
    };
    i16::from(goods)
}

/// The original's `get_cargo_amount`: how much one of a unit's cargo slots holds.
pub fn get_cargo_amount(units: &UnitTable, unit_index: i16, slot: i16) -> i16 {
    let position = field_position::<Unit>(unit_index, HOLD_OFFSET) + i32::from(slot);
    i16::from(table_byte(&units.records, position, "get_cargo_amount"))
}

/// Returned by [`find_cargo`] for a unit that carries none of the goods.
pub const NO_SLOT: i16 = -1;

/// The original's `find_cargo`: the first of a unit's cargo slots that holds `goods`, or
/// [`NO_SLOT`]. When one is found the game also notes how much it holds.
pub fn find_cargo(game: &mut Game, unit_index: i16, goods: i16) -> i16 {
    let used_slot_count = i16::from(game.units.records[unit_index as usize].cargo_count());
    let slot_with_goods =
        (0..used_slot_count).find(|slot| get_cargo(&game.units, unit_index, *slot) == goods);
    let Some(slot) = slot_with_goods else {
        return NO_SLOT;
    };
    game.found_cargo_amount = get_cargo_amount(&game.units, unit_index, slot);
    slot
}

const HORSES: i16 = 8;
const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;

const PIONEER_JOB: i16 = 20;
const SOLDIER_JOB: i16 = 21;
const SCOUT_JOB: i16 = 22;
const DRAGOON_JOB: i16 = 23;

/// The original's `job_cargo`: the goods a colonist must be given to do a job, none for a
/// job that needs no equipment. The original writes them into a list of the caller's and
/// returns how many; here the list itself comes back.
pub fn job_cargo(job: i16) -> &'static [i16] {
    match job {
        SOLDIER_JOB => &[MUSKETS],
        PIONEER_JOB => &[TOOLS],
        SCOUT_JOB => &[HORSES],
        DRAGOON_JOB => &[MUSKETS, HORSES],
        _ => &[],
    }
}
