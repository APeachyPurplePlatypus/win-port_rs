//! A child window's own frame: the tiled border, its bevels, and the title bar across the top.

use crate::drawing::{port_height_1048_d7c5, port_width_1048_d4f6, Port};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::Rect;
use crate::text::terminated_text;
use crate::window_object::ChildWindow;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen;

const TITLE_BAR_ROUTINE: &str = "ColChild_DrawTitleBar";
const FRAME_ROUTINE: &str = "ColChild_DrawNonClient";

/// How far inside the window's edges the bar starts, and where it ends going down.
const BAR_INSET: i16 = 2;
const BAR_BOTTOM: i16 = 0x1e;
const BAR_TILE_ROWS: i16 = 2;
const WHOLE_SIZE: (i16, i16) = (1, 1);

const TITLE_DOWN: i16 = 0x12;
const TITLE_COLOR: u8 = 0xc;
const TITLE_ALIGNMENT: i16 = 0x10;
/// The colour text and outlines are drawn in after the title, and the outline's own.
const PLAIN_TEXT_COLOR: u8 = 0;

/// A bevel: how deep it is, raised when positive and sunken when negative, and its light
/// and dark colours.
struct Bevel {
    depth: i16,
    light: i16,
    dark: i16,
}

const WINDOW_BEVEL: Bevel = Bevel {
    depth: 2,
    light: 0x16,
    dark: 0x12,
};
const CLIENT_BEVEL: Bevel = Bevel {
    depth: -2,
    light: 0xff,
    dark: 0xf8,
};
/// How far outside the client area its bevel starts, and its outline one further.
const CLIENT_BEVEL_REACH: i16 = 2;
const CLIENT_OUTLINE_REACH: i16 = 1;

/// The original's `ColChild_DrawTitleBar`: tiles a strip across the top of a child window
/// with the game's background picture, writes the window's title centred on it, and copies
/// the strip to the screen. A window without width or height gets no bar. `title` is the
/// window's title, ended by a zero byte.
pub fn col_child_draw_title_bar(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    child: &ChildWindow,
    title: &[u8],
) {
    let width = port_width_1048_d4f6(port);
    if port_height_1048_d7c5(port) == 0 || width == 0 {
        return;
    }
    let clip_before = host.clip(port);
    let bar = Rect {
        left: BAR_INSET,
        top: BAR_INSET,
        right: width.wrapping_sub(BAR_INSET),
        bottom: BAR_BOTTOM,
    };
    host.set_clip(port, &bar);
    let scale_before = host.sprite_scale();
    host.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
    tile_bar(game, host, port, child, width);
    write_title(game, host, port, title, width, TITLE_BAR_ROUTINE);
    host.reset_clip(port);
    host.set_clip(port, &clip_before);
    copy_rect_to_screen(host, port, screen, Some(&bar));
    host.set_sprite_scale(scale_before.0, scale_before.1);
}

/// The original's `ColChild_DrawNonClient`: paints a child window's own frame. The game's
/// background picture is tiled down both sides and along the top and bottom, the whole
/// port gets a raised bevel and the client area a sunken one with an outline, and the
/// title is written across the top. Pictures are left drawn whole. `title` is the
/// window's title, ended by a zero byte.
pub fn col_child_draw_non_client(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    child: &ChildWindow,
    title: &[u8],
) {
    let clip_before = drawing.clip(port);
    drawing.reset_clip(port);
    let width = port_width_1048_d4f6(port);
    let height = port_height_1048_d7c5(port);
    drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
    tile_border(game, drawing, port, child, width, height);

    let whole_port = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    draw_bevel(drawing, port, &whole_port, &WINDOW_BEVEL);
    let client_bevel = child.rect.grown_by(CLIENT_BEVEL_REACH);
    draw_bevel(drawing, port, &client_bevel, &CLIENT_BEVEL);
    drawing.set_text_color(PLAIN_TEXT_COLOR);
    drawing.draw_rect(port, &client_bevel.grown_by(CLIENT_OUTLINE_REACH));
    write_title(game, drawing, port, title, width, FRAME_ROUTINE);
    drawing.set_clip(port, &clip_before);
}

/// Lays the background picture in rows across the bar, one more across than fit whole.
fn tile_bar(game: &Game, drawing: &mut impl Drawing, port: &Port, child: &ChildWindow, width: i16) {
    let tiles_across = whole_tiles(width, child.tile_width, TITLE_BAR_ROUTINE).wrapping_add(1);
    for row in 0..BAR_TILE_ROWS {
        for column in 0..tiles_across {
            let x = column.wrapping_mul(child.tile_width);
            let y = row.wrapping_mul(child.tile_height);
            drawing.draw_sprite(&game.background_tile, port, x, y);
        }
    }
}

/// Lays the background picture down the left and right of the port, then along its top and
/// bottom. The far side gets two tiles, at the last place a whole tile fits and one tile
/// back from it, so it closes however wide the port is.
fn tile_border(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    child: &ChildWindow,
    width: i16,
    height: i16,
) {
    let (tile_width, tile_height) = (child.tile_width, child.tile_height);
    let tiles_across = whole_tiles(width, tile_width, FRAME_ROUTINE);
    let tiles_down = whole_tiles(height, tile_height, FRAME_ROUTINE);
    let last_x = tiles_across.wrapping_mul(tile_width);
    let last_y = tiles_down.wrapping_mul(tile_height);
    let tile = &game.background_tile;
    for row in 0..tiles_down.wrapping_add(1) {
        let y = tile_height.wrapping_mul(row);
        drawing.draw_sprite(tile, port, 0, y);
        drawing.draw_sprite(tile, port, last_x, y);
        drawing.draw_sprite(tile, port, last_x.wrapping_sub(tile_width), y);
    }
    for column in 0..tiles_across.wrapping_add(1) {
        let x = tile_width.wrapping_mul(column);
        drawing.draw_sprite(tile, port, x, 0);
        drawing.draw_sprite(tile, port, x, last_y);
        drawing.draw_sprite(tile, port, x, last_y.wrapping_sub(tile_height));
    }
}

/// How many whole tiles fit in a length.
fn whole_tiles(length: i16, tile: i16, routine: &str) -> i16 {
    length
        .checked_div(tile)
        .unwrap_or_else(|| panic!("{routine} divides a length of {length} by a tile of {tile}"))
}

fn draw_bevel(drawing: &mut impl Drawing, port: &Port, area: &Rect, bevel: &Bevel) {
    drawing.frame_info_rect(port, area, bevel.depth, bevel.light, bevel.dark);
}

/// Writes the window's title centred across the top of the port.
fn write_title(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    title: &[u8],
    width: i16,
    routine: &str,
) {
    drawing.set_text_color(TITLE_COLOR);
    let title = terminated_text(title, 0, routine);
    let center = width / 2;
    let font = &game.fonts.title;
    drawing.draw_text(port, font, title, center, TITLE_DOWN, TITLE_ALIGNMENT);
    drawing.set_text_color(PLAIN_TEXT_COLOR);
}
