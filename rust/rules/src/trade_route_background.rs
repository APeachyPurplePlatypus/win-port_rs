//! The trade-route report's background, and the button that closes the report.

use crate::button_setup::ButtonSetup;
use crate::control_chain::Controls;
use crate::drawing::{sprite_height_1058_c24c, sprite_width_1058_c203, Port};
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::report_buttons::make_report_button;
use crate::report_closing::TRADE_ROUTE_EXTRA_CLICK;
use crate::screen_area::{rect_height_1058_bd4c, rect_width_1058_bd2d, Rect};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::REPORT_WINDOW_DIALOG;
use crate::window_system::msshow_control_1058_c26f;

const ROUTINE: &str = "ReportWin_TradeRoute2";

const CLOSE_BUTTON_ID: i16 = 0xca;
const CLOSE_BUTTON_TITLE: &[u8] = b"Close";
const CLOSE_BUTTON_WIDTH: i16 = 200;
const CLOSE_BUTTON_HEIGHT: i16 = 50;
/// How far the close button's left edge is from the report's right edge.
const CLOSE_BUTTON_FROM_RIGHT: i16 = 210;
const CLOSE_BUTTON_DOWN: i16 = 10;

/// The original's `ReportWin_TradeRoute2`: covers the report with as many whole copies of
/// the background tile as fit, column by column, and makes the button that closes the
/// report and shows it, unless the report has made it already.
pub fn report_win_trade_route2(
    game: &Game,
    host: &mut (impl Drawing + SystemControls + WindowSystem),
    controls: &mut Controls,
    window: &mut ReportWindowParts,
) {
    let inside = window.child.frame.rect;
    tile_report(host, game, &window.child.window.port, &inside);
    if window.report.made_buttons.extra != FarPointer::NONE {
        return;
    }
    let left = inside.right.wrapping_sub(CLOSE_BUTTON_FROM_RIGHT);
    let top = inside.top.wrapping_add(CLOSE_BUTTON_DOWN);
    let setup = ButtonSetup {
        window: REPORT_WINDOW_DIALOG,
        id: CLOSE_BUTTON_ID,
        area: Rect {
            left,
            top,
            right: left.wrapping_add(CLOSE_BUTTON_WIDTH),
            bottom: top.wrapping_add(CLOSE_BUTTON_HEIGHT),
        },
        title: CLOSE_BUTTON_TITLE,
    };
    let dialog = &mut window.child.window.dialog;
    let close_button = make_report_button(controls, host, dialog, &setup, TRADE_ROUTE_EXTRA_CLICK);
    window.report.made_buttons.extra = close_button;
    let control = controls
        .get(close_button)
        .expect("the close button was made just now");
    msshow_control_1058_c26f(host, control);
}

fn tile_report(host: &mut impl Drawing, game: &Game, port: &Port, inside: &Rect) {
    let tile = &game.background_tile;
    let tile_width = sprite_width_1058_c203(tile);
    let tile_height = sprite_height_1058_c24c(tile);
    let columns = whole_tiles(rect_width_1058_bd2d(inside), tile_width);
    for column in 0..columns {
        let x = inside.left.wrapping_add(tile_width.wrapping_mul(column));
        let rows = whole_tiles(rect_height_1058_bd4c(inside), tile_height);
        for row in 0..rows {
            let y = inside.top.wrapping_add(tile_height.wrapping_mul(row));
            host.draw_sprite(tile, port, x, y);
        }
    }
}

/// How many whole tiles `tile` long fit in `length`, as the original's 16-bit division
/// counts them.
///
/// Panics where that division would fault: by nought, or of the most negative length by
/// minus one.
fn whole_tiles(length: i16, tile: i16) -> i16 {
    length
        .checked_div(tile)
        .unwrap_or_else(|| panic!("{ROUTINE} divides {length} by a tile {tile} long"))
}
