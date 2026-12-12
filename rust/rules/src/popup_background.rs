//! Filling a popup's window: its tiled background and its frame.

use crate::drawing::{port_height_1050_8ba9, port_width_1050_8b8a, Port, Sprite};
use crate::game::Game;
use crate::host::Drawing;
use crate::popup::Popup;
use crate::popup_portrait::popup_draw_dude;
use crate::screen_area::Rect;

/// How far apart the tiles of a framed popup's window are, across and down.
const WINDOW_TILE_SPACING: i16 = 0x20;
/// How far apart the tiles of the box's background are, across and down.
const BACKGROUND_TILE_WIDTH: i16 = 0x3e;
const BACKGROUND_TILE_HEIGHT: i16 = 0x2f;
/// The room between the frame's outer edge and the background inside it.
const FRAME_DEPTH: i16 = 3;
const UNFRAMED_FILL_COLOR: i16 = 0x24;
/// The frame is drawn as nested outlines: so many dark ones from the outside in, then
/// light ones.
const DARK_FRAME_COLOR: u8 = 0x21;
const LIGHT_FRAME_COLOR: u8 = 0x19;
const DARK_OUTLINES: usize = 4;
const LIGHT_OUTLINES: usize = 2;
/// The tribe whose portrait a framed popup draws as it fills its window.
pub const PORTRAIT_TRIBE: i16 = 5;

/// The original's `Popup_fill_area`: fills the popup's window. A framed popup tiles its
/// window, draws the portrait of [`PORTRAIT_TRIBE`] where that is the popup's tribe, and
/// frames its box; any other fills its window and frames all of it. Either way the
/// background tiles are clipped to inside the frame. The original's four further
/// arguments are not used.
pub fn popup_fill_area(game: &Game, popup: &Popup, host: &mut impl Drawing) {
    let port = &popup.window.port;
    let width = port_width_1050_8b8a(port);
    let height = port_height_1050_8ba9(port);
    if popup.framed != 0 {
        tile_window(host, &popup.tile, port, width, height);
        let frame = popup_box(popup);
        if game.popup_tribe == PORTRAIT_TRIBE {
            popup_draw_dude(game, popup, host);
        }
        host.set_clip(port, &frame);
        let first_tile = (
            popup.box_left.wrapping_add(FRAME_DEPTH),
            popup.box_top.wrapping_add(FRAME_DEPTH),
        );
        tile_background(host, &game.background_tile, port, first_tile, width, height);
        host.reset_clip(port);
        draw_frame(host, port, frame);
    } else {
        let whole_window = Rect {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        host.fill_area(port, &whole_window, UNFRAMED_FILL_COLOR);
        host.set_clip(port, &shrunk_by(whole_window, FRAME_DEPTH));
        let first_tile = (FRAME_DEPTH, FRAME_DEPTH);
        tile_background(host, &game.background_tile, port, first_tile, width, height);
        host.reset_clip(port);
        draw_frame(host, port, whole_window);
    }
}

fn popup_box(popup: &Popup) -> Rect {
    Rect {
        left: popup.box_left,
        top: popup.box_top,
        right: popup.box_left.wrapping_add(popup.box_width),
        bottom: popup.box_top.wrapping_add(popup.box_height),
    }
}

/// Tiles the whole window, a row at a time from the top.
fn tile_window(host: &mut impl Drawing, tile: &Sprite, port: &Port, width: i16, height: i16) {
    let mut y = 0;
    while y < height {
        let mut x = 0;
        while x < width {
            host.draw_sprite(tile, port, x, y);
            x = x.wrapping_add(WINDOW_TILE_SPACING);
        }
        y = y.wrapping_add(WINDOW_TILE_SPACING);
    }
}

/// Tiles from `first_tile` on, a row at a time, up to the frame's depth short of the
/// window's right and bottom.
fn tile_background(
    host: &mut impl Drawing,
    tile: &Sprite,
    port: &Port,
    (first_x, first_y): (i16, i16),
    width: i16,
    height: i16,
) {
    let last_x = width.wrapping_sub(FRAME_DEPTH);
    let last_y = height.wrapping_sub(FRAME_DEPTH);
    let mut y = first_y;
    while last_y > y {
        let mut x = first_x;
        while last_x > x {
            host.draw_sprite(tile, port, x, y);
            x = x.wrapping_add(BACKGROUND_TILE_WIDTH);
        }
        y = y.wrapping_add(BACKGROUND_TILE_HEIGHT);
    }
}

fn draw_frame(host: &mut impl Drawing, port: &Port, outside: Rect) {
    let mut outline = outside;
    host.set_text_color(DARK_FRAME_COLOR);
    for _ in 0..DARK_OUTLINES {
        host.draw_rect(port, &outline);
        outline = shrunk_by(outline, 1);
    }
    host.set_text_color(LIGHT_FRAME_COLOR);
    for _ in 0..LIGHT_OUTLINES {
        host.draw_rect(port, &outline);
        outline = shrunk_by(outline, 1);
    }
}

fn shrunk_by(area: Rect, depth: i16) -> Rect {
    Rect {
        left: area.left.wrapping_add(depth),
        top: area.top.wrapping_add(depth),
        right: area.right.wrapping_sub(depth),
        bottom: area.bottom.wrapping_sub(depth),
    }
}
