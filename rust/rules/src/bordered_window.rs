//! The plain window, a tiled background inside a border, that the analysis of a battle is
//! shown in, sent away by a click or a key.

use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{Port, Sprite};
use crate::event_table::{
    set_on_keydown_1020_ab92, set_on_lbutton_down_1020_ab20, set_on_rbutton_down_1020_ab59, Handler,
};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::{Rect, ScreenBox};
use crate::window_making::{game_win_init, GameWindowParts};
use crate::window_object::WindowMaking;
use crate::window_ref::WindowRef;
use crate::window_system::win_center_1020_abcb;

/// Where the original keeps [`crate::window_marks::bordered_win_dismiss_1020_667c`], as a
/// window names its handlers.
pub const BORDERED_WIN_DISMISS_1020_667C: Handler = Handler(0x1020_667c);
/// Where the original keeps [`crate::window_marks::bordered_win_dismiss_1020_665a`].
pub const BORDERED_WIN_DISMISS_1020_665A: Handler = Handler(0x1020_665a);

const STYLE: i16 = 0x801;
const BACKGROUND_COLOR: i16 = 0x24;
/// How far inside the window's edge the tiles start and stop.
const TILE_MARGIN: i16 = 3;
const TILE_STEP_ACROSS: i16 = 0x3e;
const TILE_STEP_DOWN: i16 = 0x2f;
/// The border's outlines from the outside in: so many in one colour, then so many in another.
const OUTER_BORDER_COLOR: u8 = 0x21;
const OUTER_BORDER_LINES: i16 = 4;
const INNER_BORDER_COLOR: u8 = 0x19;
const INNER_BORDER_LINES: i16 = 2;

/// The original's `PopupBoxDraw`: makes the window object kept at `object` a window with
/// no title at `x`, `y`, `width` across and `height` down inside the main window, fills
/// it, tiles the background picture inside its margin and draws its border, has a click of
/// either button or a key send it away, and centres it. The bordered window is not yet
/// sent away.
#[allow(clippy::too_many_arguments)]
pub fn popup_box_draw(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
    object: WindowRef,
    x: i16,
    y: i16,
    width: i16,
    height: i16,
) {
    game.is_bordered_window_dismissed = false;
    let making = WindowMaking {
        title: b"",
        style: STYLE,
        place: ScreenBox {
            x,
            y,
            width,
            height,
        },
    };
    let colors = game.game_palette;
    game_win_init(
        host,
        window,
        object,
        &making,
        GAME_PALETTE_AT,
        &colors,
        &game.main_window,
    );
    let port = window.port;
    // BUG(1995) B88: the background is filled over a square as wide as the window.
    let square = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: width,
    };
    host.fill_area(&port, &square, BACKGROUND_COLOR);
    tile_inside_the_margin(host, &port, &game.background_tile, width, height);
    draw_the_border(host, &port, width, height);
    set_on_lbutton_down_1020_ab20(&mut window.table, BORDERED_WIN_DISMISS_1020_667C);
    set_on_rbutton_down_1020_ab59(&mut window.table, BORDERED_WIN_DISMISS_1020_667C);
    set_on_keydown_1020_ab92(&mut window.table, BORDERED_WIN_DISMISS_1020_665A);
    win_center_1020_abcb(host, &window.screen);
}

fn tile_inside_the_margin(
    host: &mut impl Drawing,
    port: &Port,
    tile: &Sprite,
    width: i16,
    height: i16,
) {
    let inside = Rect {
        left: TILE_MARGIN,
        top: TILE_MARGIN,
        right: width.wrapping_sub(TILE_MARGIN),
        bottom: height.wrapping_sub(TILE_MARGIN),
    };
    host.set_clip(port, &inside);
    let columns = tile_places(inside.right, TILE_STEP_ACROSS);
    for y in tile_places(inside.bottom, TILE_STEP_DOWN) {
        for &x in &columns {
            host.draw_sprite(tile, port, x, y);
        }
    }
    host.reset_clip(port);
}

/// The places from the margin on, a step apart, that are before `end`.
fn tile_places(end: i16, step: i16) -> Vec<i16> {
    let mut places = Vec::new();
    let mut place = TILE_MARGIN;
    while place < end {
        places.push(place);
        // BUG(1995) B88: a step past the largest 16-bit place wraps, and the loop never ends.
        place = place.checked_add(step).unwrap_or_else(|| {
            panic!("PopupBoxDraw tiles up to {end}, and a step from {place} wraps for ever")
        });
    }
    places
}

fn draw_the_border(host: &mut impl Drawing, port: &Port, width: i16, height: i16) {
    let mut outline = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    for (color, lines) in [
        (OUTER_BORDER_COLOR, OUTER_BORDER_LINES),
        (INNER_BORDER_COLOR, INNER_BORDER_LINES),
    ] {
        host.set_text_color(color);
        for _ in 0..lines {
            host.draw_rect(port, &outline);
            outline = one_pixel_inside(&outline);
        }
    }
}

fn one_pixel_inside(area: &Rect) -> Rect {
    Rect {
        left: area.left.wrapping_add(1),
        top: area.top.wrapping_add(1),
        right: area.right.wrapping_sub(1),
        bottom: area.bottom.wrapping_sub(1),
    }
}
