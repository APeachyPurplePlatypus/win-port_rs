//! What a unit carries.

use crate::arithmetic::min_int_1018_b329;
use crate::colony::{Colony, STOCK_OFFSET};
use crate::game::Game;
use crate::record::{field_position, table_byte, table_byte_mut, table_i16, write_table_i16};
use crate::unit::{Orders, Unit, CARGO_OFFSET, HOLD_OFFSET};
use crate::unit_table::UnitTable;
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};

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

const UPPER_HALF: i16 = 0xf0;
const LOWER_HALF: i16 = 0x0f;

/// The original's `set_cargo`: puts goods in one of a unit's cargo slots and returns what
/// the byte the slot shares was worked out to be, before it was cut to a byte.
///
/// The goods are not kept to their half of the byte, so a number above 15 or below zero
/// also sets bits of the neighbouring slot and of the returned value.
pub fn set_cargo(units: &mut UnitTable, unit_index: i16, slot: i16, goods: i16) -> i16 {
    let position = field_position::<Unit>(unit_index, CARGO_OFFSET) + i32::from(slot >> 1);
    let shared_byte = table_byte_mut(&mut units.records, position, "set_cargo");
    let is_upper_half = slot & 1 != 0;
    let combined = if is_upper_half {
        (i16::from(*shared_byte) & LOWER_HALF) | (goods << GOODS_BITS)
    } else {
        (i16::from(*shared_byte) & UPPER_HALF) | goods
    };
    *shared_byte = combined as u8;
    combined
}

/// The original's `set_cargo_amount`: sets how much one of a unit's cargo slots holds.
pub fn set_cargo_amount(units: &mut UnitTable, unit_index: i16, slot: i16, amount: i16) {
    let position = field_position::<Unit>(unit_index, HOLD_OFFSET) + i32::from(slot);
    *table_byte_mut(&mut units.records, position, "set_cargo_amount") = amount as u8;
}

fn used_slot_count(units: &UnitTable, unit_index: i16) -> u8 {
    units.records[unit_index as usize].cargo_count()
}

/// The original's `unload_cargo`: takes one cargo slot away from a unit, moving the later
/// slots down one, and returns the goods it held. The game notes how much it held. An
/// unused slot gives [`EMPTY_SLOT`] and changes nothing.
pub fn unload_cargo(game: &mut Game, unit_index: i16, slot: i16) -> i16 {
    let goods = get_cargo(&game.units, unit_index, slot);
    if goods < 0 {
        return goods;
    }
    game.found_cargo_amount = get_cargo_amount(&game.units, unit_index, slot);
    let units = &mut game.units;
    let mut emptied_slot = slot;
    // The count is read afresh for every slot: moving an amount into a slot before the
    // first can overwrite the count itself.
    while emptied_slot < i16::from(used_slot_count(units, unit_index)) - 1 {
        let following_slot = emptied_slot + 1;
        let goods_moved_down = get_cargo(units, unit_index, following_slot);
        set_cargo(units, unit_index, emptied_slot, goods_moved_down);
        let amount_moved_down = get_cargo_amount(units, unit_index, following_slot);
        set_cargo_amount(units, unit_index, emptied_slot, amount_moved_down);
        emptied_slot = following_slot;
    }
    let slot_count_left = used_slot_count(units, unit_index).wrapping_sub(1);
    units.records[unit_index as usize].set_cargo_count(slot_count_left);
    goods
}

/// What a full cargo slot holds.
pub const FULL_SLOT_AMOUNT: i16 = 100;

fn top_up_slots_holding(units: &mut UnitTable, unit_index: i16, goods: i16, amount: i16) -> i16 {
    let mut amount_left = amount;
    let used_slot_count = i16::from(units.records[unit_index as usize].cargo_count());
    for slot in 0..used_slot_count {
        if get_cargo(units, unit_index, slot) != goods {
            continue;
        }
        let amount_held = get_cargo_amount(units, unit_index, slot);
        let room = FULL_SLOT_AMOUNT - amount_held;
        if room == 0 {
            continue;
        }
        // A slot holding more than a full load has negative room, and gives goods back.
        let amount_added = min_int_1018_b329(room, amount_left);
        set_cargo_amount(units, unit_index, slot, amount_held + amount_added);
        amount_left = amount_left.wrapping_sub(amount_added);
    }
    amount_left
}

/// The original's `stow_cargo`: loads goods onto a unit. Slots already holding the goods are
/// filled up first; what is left goes into one new slot, however much it is, when the unit's
/// kind has a slot to spare, and is lost when it has none.
///
/// Returns the slots the unit used before any new one. When nothing was left for a new
/// slot the original returns a value it never set, which no caller reads: `None` here.
pub fn stow_cargo(game: &mut Game, unit_index: i16, goods: i16, amount: i16) -> Option<i16> {
    let amount_left = top_up_slots_holding(&mut game.units, unit_index, goods, amount);
    if amount_left == 0 {
        return None;
    }
    let unit = game.units.records[unit_index as usize];
    let used_slot_count = unit.cargo_count();
    let new_slot = i16::from(used_slot_count);
    let slots_of_kind = unit_type_byte(&game.unit_types, unit.kind(), HOLDS_OFFSET, "stow_cargo");
    if i16::from(slots_of_kind) > new_slot {
        set_cargo(&mut game.units, unit_index, new_slot, goods);
        set_cargo_amount(&mut game.units, unit_index, new_slot, amount_left);
        game.units.records[unit_index as usize].set_cargo_count(used_slot_count.wrapping_add(1));
    }
    Some(new_slot)
}

const TRADE_GOODS: i16 = 9;
const GOODS_STANDING_IN_FOR_TRADE_GOODS: i16 = 17;
const FOLDED_TRADE_GOODS: i16 = 8;
const FIRST_GOODS_FOLDED: i16 = 8;
const FOLD_DISTANCE: i16 = 15;

/// The original's `fold_goods_index`: a goods number brought into a shorter list: the
/// first eight keep their numbers, 9 and 17 share number 8, and every other number is
/// moved down by 15.
pub fn fold_goods_index(goods: i16) -> i16 {
    match goods {
        TRADE_GOODS | GOODS_STANDING_IN_FOR_TRADE_GOODS => FOLDED_TRADE_GOODS,
        goods if goods >= FIRST_GOODS_FOLDED => goods.wrapping_sub(FOLD_DISTANCE),
        goods => goods,
    }
}

const BYTES_OF_A_STOCK_ENTRY: i32 = 2;

fn current_colony_stock_position(game: &Game, goods: i16) -> i32 {
    field_position::<Colony>(game.current.colony_record as i16, STOCK_OFFSET)
        + i32::from(goods) * BYTES_OF_A_STOCK_ENTRY
}

/// The original's `colony_unload_slot`: takes one cargo slot away from a unit and adds
/// what it held to the current colony's stock of those goods. An unused slot changes
/// nothing.
///
/// The original returns a value it never set, which nothing reads: nothing is given here.
pub fn colony_unload_slot(game: &mut Game, unit_index: i16, slot: i16) {
    const ROUTINE: &str = "colony_unload_slot";

    let goods = unload_cargo(game, unit_index, slot);
    if goods < 0 {
        return;
    }
    let stock_position = current_colony_stock_position(game, goods);
    let stock = table_i16(&game.colonies, stock_position, ROUTINE);
    let stock_with_cargo = stock.wrapping_add(game.found_cargo_amount);
    write_table_i16(
        &mut game.colonies,
        stock_position,
        stock_with_cargo,
        ROUTINE,
    );
}

/// The original's `cargo_to_ship`: a unit takes goods aboard from the current colony's
/// stock, a hundred at most and no more than `most_wanted`. The game notes the amount taken.
/// A unit that is not following a trade route loses its orders.
///
/// The original returns a value it never set, which nothing reads: nothing is given here.
pub fn cargo_to_ship(game: &mut Game, unit_index: i16, goods: i16, most_wanted: i16) {
    const ROUTINE: &str = "cargo_to_ship";

    let stock_position = current_colony_stock_position(game, goods);
    let stock = table_i16(&game.colonies, stock_position, ROUTINE);
    let amount = min_int_1018_b329(min_int_1018_b329(stock, FULL_SLOT_AMOUNT), most_wanted);
    game.found_cargo_amount = amount;
    write_table_i16(
        &mut game.colonies,
        stock_position,
        stock.wrapping_sub(amount),
        ROUTINE,
    );
    stow_cargo(game, unit_index, goods, amount);
    let unit = &mut game.units.records[unit_index as usize];
    if unit.orders() != Orders::TRADE_ROUTE {
        unit.set_orders(Orders::NONE);
    }
}
