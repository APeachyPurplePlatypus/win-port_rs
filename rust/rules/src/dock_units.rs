//! The units waiting on the Europe screen's docks.

use crate::cargo::get_cargo;
use crate::current::set_europe;
use crate::docks::get_unit_loc;
use crate::drawn_icons::icon;
use crate::europe_ships::{draw_piece, EuropeView};
use crate::game::Game;
use crate::host::Drawing;
use crate::screen_area::Rect;
use crate::unit_facts::{is_ship, unit_record};

const ROUTINE: &str = "EuropeWin_DrawLandUnit";

const FIRST_ROW: i16 = 0;
const ICON_GOODS: i16 = 23;
const OUTLINE_HALF_WIDTH: i16 = 0x10;
const OUTLINE_HEIGHT: i16 = 0x20;
const OUTLINE_COLOR: u8 = 0;

/// The original's `EuropeWin_DrawLandUnit`: draws a unit in the cell of the docks that
/// `unit_number` gives, row `row_x` starting where the rows start, outlines the cell unless
/// `outline` is below nought, and counts the unit in `unit_number`. A unit past the rows is
/// counted and not drawn.
pub fn europe_win_draw_land_unit(
    game: &mut Game,
    drawing: &mut impl Drawing,
    view: &EuropeView,
    unit_index: i16,
    row_x: i16,
    unit_number: &mut i16,
    outline: i16,
) {
    set_europe(game, view.window.nation);
    let location = get_unit_loc(*unit_number, row_x);
    *unit_number = unit_number.wrapping_add(1);
    // The original hands back no top for a unit past the rows, and draws nothing for it.
    let Some(cell_top) = location.y else {
        return;
    };
    let unit_left = view.frame.left.wrapping_add(location.x);
    let unit_top = view.frame.top.wrapping_add(cell_top);
    draw_piece(game, drawing, view, unit_index, unit_left, unit_top);
    if location.row == FIRST_ROW {
        // BUG(1995) B80: the goods are placed down from the window's left edge, not its top.
        let cargo_top = view.frame.left.wrapping_add(cell_top);
        draw_first_cargo(game, drawing, view, unit_index, unit_left, cargo_top);
    }
    if outline >= 0 {
        outline_cell(drawing, view, unit_left, unit_top);
    }
}

/// Draws the goods a ship carries in its first hold over its picture.
fn draw_first_cargo(
    game: &Game,
    drawing: &mut impl Drawing,
    view: &EuropeView,
    unit_index: i16,
    left: i16,
    top: i16,
) {
    let unit = unit_record(game, unit_index);
    if !is_ship(unit.kind()) || unit.cargo_count() == 0 {
        return;
    }
    let goods = get_cargo(&game.units, unit_index, 0);
    let picture = icon(game, ICON_GOODS.wrapping_add(goods), ROUTINE);
    drawing.draw_sprite(picture, view.port, left, top);
}

fn outline_cell(drawing: &mut impl Drawing, view: &EuropeView, unit_left: i16, unit_top: i16) {
    let outline = Rect {
        left: unit_left.wrapping_sub(OUTLINE_HALF_WIDTH),
        top: unit_top,
        right: unit_left.wrapping_add(OUTLINE_HALF_WIDTH),
        bottom: unit_top.wrapping_add(OUTLINE_HEIGHT),
    };
    drawing.set_text_color(OUTLINE_COLOR);
    drawing.draw_rect(view.port, &outline);
}
