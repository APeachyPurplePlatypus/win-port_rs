//! The info window's row of the goods a unit carries.

use crate::arithmetic::sort_16x16;
use crate::cargo::{get_cargo, get_cargo_amount};
use crate::drawing::{port_width_1058_bcfb, sprite_width_1058_c203, Port};
use crate::game::Game;
use crate::host::Drawing;

const ROUTINE: &str = "InfoCargo";

/// The most cargo slots the original's sorting lists hold.
const MOST_CARGO_SLOTS: usize = 6;

const HORSES: i16 = 8;
const CIGARS: i16 = 10;
const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;
/// Horses sort just above the goods counted as worth nothing.
const HORSES_SORTING_VALUE: i16 = 1;
const GOODS_VALUE_SCALE: u32 = 4;

/// The first picture of a full load of goods, and of a smaller one.
const FULL_LOAD_PICTURES: i16 = 0x17;
const PART_LOAD_PICTURES: i16 = 0x27;
const FULL_LOAD: i16 = 100;

const ROW_INDENT: i16 = 0xe;
const GAP_AFTER_LOAD: i16 = 6;
/// How much of the window's width the row may not reach into.
const RIGHT_MARGIN: i16 = 0x14;
const EIGHTHS_IN_A_WHOLE: i16 = 8;
const WHOLE_SIZE: i16 = 1;

/// One of the unit's loads, as the row shows it.
struct Load {
    goods: i16,
    picture: i16,
}

impl Load {
    /// Cigars and muskets are drawn whole however small the row is drawn.
    fn is_drawn_whole(&self) -> bool {
        self.goods == CIGARS || self.goods == MUSKETS
    }
}

/// The original's `InfoCargo`: draws the goods a unit carries in a row at a place in a
/// port, the most valuable to its owner last, at the largest size in eighths at which the
/// row fits the port's width.
pub fn info_cargo(game: &Game, drawing: &mut impl Drawing, port: &Port, unit: i16, x: i16, y: i16) {
    let loads = loads_by_value(game, unit);
    let eighths = eighths_that_fit(game, port, &loads, x);
    drawing.set_sprite_scale(eighths, EIGHTHS_IN_A_WHOLE);
    let mut across = x.wrapping_add(ROW_INDENT);
    for load in &loads {
        let half_width = half_drawn_width(game, load, eighths);
        across = across.wrapping_add(half_width);
        let sprite = &game.icon_sprites[load.picture as usize];
        if load.is_drawn_whole() {
            drawing.set_sprite_scale(WHOLE_SIZE, WHOLE_SIZE);
            drawing.draw_sprite(sprite, port, across, y);
            drawing.set_sprite_scale(eighths, EIGHTHS_IN_A_WHOLE);
        } else {
            drawing.draw_sprite(sprite, port, across, y);
        }
        across = across.wrapping_add(half_width).wrapping_add(GAP_AFTER_LOAD);
    }
    drawing.set_sprite_scale(WHOLE_SIZE, WHOLE_SIZE);
}

/// The unit's loads that hold anything, in rising order of what they are worth to its
/// owner; muskets and tools count as worth nothing and horses next to nothing.
fn loads_by_value(game: &Game, unit: i16) -> Vec<Load> {
    let slot_count = cargo_slot_count(game, unit);
    let mut slots = [0; MOST_CARGO_SLOTS];
    let mut values = [0; MOST_CARGO_SLOTS];
    for slot in 0..slot_count {
        slots[slot] = slot as i16;
        let goods = get_cargo(&game.units, unit, slot as i16);
        let amount = get_cargo_amount(&game.units, unit, slot as i16);
        values[slot] = sorting_value(game, unit, goods).wrapping_mul(amount);
    }
    sort_16x16(slot_count as i16, &mut slots, &mut values);
    slots[..slot_count]
        .iter()
        .filter_map(|slot| {
            let goods = get_cargo(&game.units, unit, *slot);
            let amount = get_cargo_amount(&game.units, unit, *slot);
            let first_picture = if amount >= FULL_LOAD {
                FULL_LOAD_PICTURES
            } else {
                PART_LOAD_PICTURES
            };
            (amount > 0).then_some(Load {
                goods,
                picture: first_picture.wrapping_add(goods),
            })
        })
        .collect()
}

fn cargo_slot_count(game: &Game, unit: i16) -> usize {
    let record = usize::try_from(unit)
        .ok()
        .and_then(|unit| game.units.records.get(unit))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"));
    let slot_count = usize::from(record.cargo_count());
    assert!(
        slot_count <= MOST_CARGO_SLOTS,
        "{ROUTINE} sorts {slot_count} cargo slots, past the {MOST_CARGO_SLOTS} its lists hold"
    );
    slot_count
}

fn sorting_value(game: &Game, unit: i16, goods: i16) -> i16 {
    if goods == MUSKETS || goods == TOOLS {
        return 0;
    }
    if goods == HORSES {
        return HORSES_SORTING_VALUE;
    }
    let owner = usize::from(game.units.records[unit as usize].owner_nation());
    let value = game
        .goods_values
        .get(owner)
        .map(|values| values[goods as usize])
        .unwrap_or_else(|| {
            panic!("{ROUTINE} reads the goods values of nation {owner}, past the European ones")
        });
    i16::from(value) << GOODS_VALUE_SCALE
}

/// Starting whole, the row is drawn an eighth smaller until it fits the port, it can grow
/// no narrower, or it has room for nothing.
fn eighths_that_fit(game: &Game, port: &Port, loads: &[Load], x: i16) -> i16 {
    let start = x.wrapping_add(ROW_INDENT);
    let room = port_width_1058_bcfb(port).wrapping_sub(RIGHT_MARGIN);
    let mut eighths = EIGHTHS_IN_A_WHOLE;
    let mut previous_end = -1;
    loop {
        let end = row_end(game, loads, start, eighths);
        let is_too_wide = room < end && end > 1;
        if end == start || !is_too_wide {
            return eighths;
        }
        eighths = eighths.wrapping_sub(1);
        if end == previous_end {
            return eighths;
        }
        previous_end = end;
    }
}

fn row_end(game: &Game, loads: &[Load], start: i16, eighths: i16) -> i16 {
    loads.iter().fold(start, |across, load| {
        let half_width = half_drawn_width(game, load, eighths);
        across
            .wrapping_add(half_width)
            .wrapping_add(half_width)
            .wrapping_add(GAP_AFTER_LOAD)
    })
}

/// Half the width of a load's picture as drawn, cut toward nought, as the original's
/// floating-point scaling does.
fn half_drawn_width(game: &Game, load: &Load, eighths: i16) -> i16 {
    let width = sprite_width_1058_c203(&game.icon_sprites[load.picture as usize]);
    let drawn_width = if load.is_drawn_whole() {
        width
    } else {
        (i32::from(width) * i32::from(eighths) / i32::from(EIGHTHS_IN_A_WHOLE)) as i16
    };
    drawn_width / 2
}
