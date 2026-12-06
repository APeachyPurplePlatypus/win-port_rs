//! Which goods a colony's custom house sells on its own.

use crate::colony::{Colony, CUSTOM_HOUSE_GOODS_OFFSET};
use crate::game::Game;
use crate::record::{field_position, table_byte, table_byte_mut};

const BITS_PER_BYTE_SHIFT: u32 = 3;
const BIT_IN_BYTE_MASK: i16 = 7;

/// The original's `custom_sell`: whether the current colony's custom house sells the goods,
/// as the goods' bit of its byte: zero when it does not. The number is not checked: one past
/// the kinds of goods reads a bit of whatever follows in the colony table.
pub fn custom_sell(game: &Game, goods: i16) -> i16 {
    let position = position_of_byte_with(game, goods);
    let goods_bits = table_byte(&game.colonies, position, "custom_sell");
    i16::from(goods_bits & bit_of(goods))
}

/// The original's `custom_set`: records that the current colony's custom house sells the
/// goods, or that it does not. The number is not checked, as in [`custom_sell`].
pub fn custom_set(game: &mut Game, goods: i16, is_sold: bool) {
    let position = position_of_byte_with(game, goods);
    let goods_bits = table_byte_mut(&mut game.colonies, position, "custom_set");
    if is_sold {
        *goods_bits |= bit_of(goods);
    } else {
        *goods_bits &= !bit_of(goods);
    }
}

fn position_of_byte_with(game: &Game, goods: i16) -> i32 {
    let current_colony = game.current.colony_record as i16;
    field_position::<Colony>(current_colony, CUSTOM_HOUSE_GOODS_OFFSET)
        + i32::from(goods >> BITS_PER_BYTE_SHIFT)
}

fn bit_of(goods: i16) -> u8 {
    1 << (goods & BIT_IN_BYTE_MASK)
}
