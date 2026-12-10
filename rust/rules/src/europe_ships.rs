//! The units in the rows of ships on the Europe screen's sea lanes.

use crate::cargo::get_cargo;
use crate::current::set_europe;
use crate::drawing::{sprite_width_1048_e0ee, Port};
use crate::drawn_icons::icon;
use crate::game::Game;
use crate::host::Drawing;
use crate::icon::unit_icon;
use crate::screen_area::Rect;
use crate::screen_windows::EuropeWindow;
use crate::transit::get_transit_loc;
use crate::unit_facts::{is_ship, unit_record};
use crate::unit_piece::piece_draw;
use crate::unit_type::{unit_type_byte, ICON_OFFSET};

const ROUTINE: &str = "EuropeWin_DrawTransitUnit";

/// The Europe screen as its drawing routines see it: the port it draws on, where its
/// client area is, and whose Europe it shows.
pub struct EuropeView<'view> {
    pub port: &'view Port,
    pub frame: &'view Rect,
    pub window: &'view EuropeWindow,
}

/// A row of ships: where its lane starts, how many quarter-size ships it has room for, and
/// the extra gap between its full-size ships.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShipRow {
    pub lane_x: i16,
    pub quarter_size_ship_count: i16,
    pub full_size_gap: i16,
}

/// Units are drawn this far right of their cell, past half their picture's width.
const PICTURE_MARGIN: i16 = 5;
/// A half-size unit is drawn this much further left.
const HALF_SIZE_SHIFT: i16 = 4;
const PIECE_FLAGS: i16 = 0;
const PIECE_WITH_BOYCOTT: i16 = 0x64;

const WHOLE_SIZE: (i16, i16) = (1, 1);
const HALF_SIZE: (i16, i16) = (1, 2);
const CARGO_SIZE: (i16, i16) = (3, 4);
const PERCENT: i16 = 100;

/// A full-size ship shows its first cargo where the gap between ships is below this.
const NARROWEST_GAP_HIDING_CARGO: i16 = 2;
const ICON_GOODS: i16 = 23;
const CARGO_LEFT_SHIFT: i16 = 10;
const CARGO_UP_SHIFT: i16 = 5;
const OUTLINE_COLOR: u8 = 0;

/// The original's `EuropeWin_DrawTransitUnit`: draws a unit in the cell of a row of ships
/// that `ship_number` gives, outlines the cell unless `outline` is below nought, and counts
/// the unit in `ship_number`. A unit past the rows is counted and not drawn.
pub fn europe_win_draw_transit_unit(
    game: &mut Game,
    drawing: &mut impl Drawing,
    view: &EuropeView,
    unit_index: i16,
    row: &ShipRow,
    ship_number: &mut i16,
    outline: i16,
) {
    set_europe(game, view.window.nation);
    let location = get_transit_loc(
        *ship_number,
        row.lane_x,
        row.quarter_size_ship_count,
        row.full_size_gap,
    );
    let unit_picture = icon(game, unit_icon(game, unit_index), ROUTINE);
    let half_width = (sprite_width_1048_e0ee(unit_picture) / 2).wrapping_add(PICTURE_MARGIN);
    *ship_number = ship_number.wrapping_add(1);
    // The original hands back no top for a unit past the rows, and draws nothing for it.
    let Some(cell_top) = location.sprite else {
        return;
    };
    let cell = Rect {
        left: location.x,
        top: cell_top,
        right: location.x.wrapping_add(location.width),
        bottom: cell_top.wrapping_add(location.size),
    };
    let unit_left = view
        .frame
        .left
        .wrapping_add(half_width)
        .wrapping_add(cell.left);
    let unit_top = view.frame.top.wrapping_add(cell.top);
    match location.tier {
        0 => {
            draw_piece(game, drawing, view, unit_index, unit_left, unit_top);
            if row.full_size_gap < NARROWEST_GAP_HIDING_CARGO {
                draw_first_cargo(game, drawing, view, unit_index, unit_left, unit_top);
            }
        }
        1 => {
            drawing.set_sprite_scale(HALF_SIZE.0, HALF_SIZE.1);
            let left = unit_left.wrapping_sub(HALF_SIZE_SHIFT);
            draw_piece(game, drawing, view, unit_index, left, unit_top);
            drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
        }
        tier => {
            let percent = PERCENT / tier.wrapping_mul(2);
            drawing.set_sprite_scale(percent, PERCENT);
            let kind = unit_record(game, unit_index).kind();
            let picture = i16::from(unit_type_byte(&game.unit_types, kind, ICON_OFFSET, ROUTINE));
            let left = unit_left.wrapping_add(location.width >> 1).wrapping_sub(1);
            let top = unit_top.wrapping_add(location.size).wrapping_sub(1);
            drawing.draw_sprite(icon(game, picture, ROUTINE), view.port, left, top);
            drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
        }
    }
    if outline >= 0 {
        outline_cell(drawing, view, &cell);
    }
}

/// Draws a unit's picture with its flag at a place on the Europe screen, marked where the
/// unit is damaged.
pub(crate) fn draw_piece(
    game: &mut Game,
    drawing: &mut impl Drawing,
    view: &EuropeView,
    unit_index: i16,
    left: i16,
    top: i16,
) {
    piece_draw(
        game,
        drawing,
        view.port,
        unit_index,
        PIECE_FLAGS,
        left,
        top,
        PIECE_WITH_BOYCOTT,
    );
}

/// Draws the goods a ship carries in its first hold over its picture, smaller.
fn draw_first_cargo(
    game: &Game,
    drawing: &mut impl Drawing,
    view: &EuropeView,
    unit_index: i16,
    unit_left: i16,
    unit_top: i16,
) {
    let unit = unit_record(game, unit_index);
    if !is_ship(unit.kind()) || unit.cargo_count() == 0 {
        return;
    }
    drawing.set_sprite_scale(CARGO_SIZE.0, CARGO_SIZE.1);
    let goods = get_cargo(&game.units, unit_index, 0);
    let picture = icon(game, ICON_GOODS.wrapping_add(goods), ROUTINE);
    let left = unit_left.wrapping_sub(CARGO_LEFT_SHIFT);
    let top = unit_top.wrapping_sub(CARGO_UP_SHIFT);
    drawing.draw_sprite(picture, view.port, left, top);
    drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
}

fn outline_cell(drawing: &mut impl Drawing, view: &EuropeView, cell: &Rect) {
    let outline = Rect {
        left: cell.left.wrapping_add(view.frame.left),
        top: cell.top.wrapping_sub(1).wrapping_add(view.frame.top),
        right: cell.right.wrapping_add(view.frame.left),
        bottom: cell.bottom.wrapping_add(view.frame.top),
    };
    drawing.set_text_color(OUTLINE_COLOR);
    drawing.draw_rect(view.port, &outline);
}
