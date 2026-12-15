//! The units waiting on the Europe screen's docks.

use crate::cargo::get_cargo;
use crate::control_chain::Controls;
use crate::current::set_europe;
use crate::docks::get_unit_loc;
use crate::drawn_icons::icon;
use crate::europe_ships::{draw_piece, EuropeView};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::screen_area::Rect;
use crate::screen_windows::{europe_win_update_europe, ScreenPicture};
use crate::unit_chain::next_unit;
use crate::unit_facts::{is_ship, unit_record};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen;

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

/// The docks' part of the Europe screen, in the screen's picture and on its window.
const DOCKS_LEFT: i16 = 0x1bf;
const DOCKS_TOP: i16 = 0x102;
const DOCKS_WIDTH: i16 = 0xc1;
const DOCKS_HEIGHT: i16 = 0x93;
/// Where the docks' rows of units start across the window.
const DOCKS_ROW_X: i16 = 0x1d2;
/// A power's units in Europe stand on a square of their own, this far below its number.
const EUROPE_SQUARE_BELOW_NATION: i16 = 20;
const NO_OUTLINE: i16 = -1;
const PICKED_OUTLINE: i16 = 10;
const DRAGGED_OUTLINE: i16 = 15;
const DRAGGING_DOCK_UNIT: i16 = 4;

/// The original's `EuropeWin_DrawUnits`: puts the docks back from the screen's picture and
/// draws on them, in order, each of the power's units in Europe that is not a ship, the
/// picked one outlined; then, when asked, shows the docks on the window at once.
#[allow(clippy::too_many_arguments)]
pub fn europe_win_draw_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    view: &EuropeView,
    europe_screen: &ScreenPicture,
    screen: &Screen,
    is_shown_at_once: bool,
    fonts: PopupFonts,
) {
    set_europe(game, view.window.nation);
    europe_win_update_europe(
        host,
        europe_screen,
        DOCKS_LEFT,
        DOCKS_TOP,
        DOCKS_WIDTH,
        DOCKS_HEIGHT,
    );
    let europe_square = game.current.nation.wrapping_sub(EUROPE_SQUARE_BELOW_NATION);
    let mut unit_number = 0;
    let mut unit_index = top_unit_in_square(
        game,
        host,
        controls,
        report,
        europe_square,
        europe_square,
        fonts,
    );
    while unit_index >= 0 {
        if !is_ship(unit_record(game, unit_index).kind()) {
            let outline = dock_outline(game, unit_number);
            europe_win_draw_land_unit(
                game,
                host,
                view,
                unit_index,
                DOCKS_ROW_X,
                &mut unit_number,
                outline,
            );
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    if is_shown_at_once {
        let frame = view.frame;
        let docks = Rect {
            left: frame.left.wrapping_add(DOCKS_LEFT),
            top: frame.top.wrapping_add(DOCKS_TOP),
            right: frame.left.wrapping_add(DOCKS_LEFT + DOCKS_WIDTH),
            bottom: frame.top.wrapping_add(DOCKS_TOP + DOCKS_HEIGHT),
        };
        copy_rect_to_screen(host, view.port, screen, Some(&docks));
    }
}

/// The picked unit is outlined, more brightly while a unit is dragged from the docks. The
/// original also tests for brighter outlining a word that nothing in the game writes, so that
/// test never passes and is left out.
fn dock_outline(game: &Game, unit_number: i16) -> i16 {
    if unit_number != game.europe_land_picked {
        return NO_OUTLINE;
    }
    if game.europe_drag_mode == DRAGGING_DOCK_UNIT {
        DRAGGED_OUTLINE
    } else {
        PICKED_OUTLINE
    }
}
