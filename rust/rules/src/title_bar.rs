//! The title bar across the top of a child window.

use crate::drawing::{port_height_1048_d7c5, port_width_1048_d4f6, Port};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::Rect;
use crate::text::terminated_text;
use crate::window_object::ChildWindow;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen;

const ROUTINE: &str = "ColChild_DrawTitleBar";

/// How far inside the window's edges the bar starts, and where it ends going down.
const BAR_INSET: i16 = 2;
const BAR_BOTTOM: i16 = 0x1e;
const BAR_TILE_ROWS: i16 = 2;
const WHOLE_SIZE: (i16, i16) = (1, 1);

const TITLE_DOWN: i16 = 0x12;
const TITLE_COLOR: u8 = 0xc;
const TITLE_ALIGNMENT: i16 = 0x10;
/// The colour text is left in after the title is written.
const TEXT_COLOR_AFTER: u8 = 0;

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
    host.set_text_color(TITLE_COLOR);
    let title = terminated_text(title, 0, ROUTINE);
    host.draw_text(
        port,
        &game.fonts.title,
        title,
        width / 2,
        TITLE_DOWN,
        TITLE_ALIGNMENT,
    );
    host.set_text_color(TEXT_COLOR_AFTER);
    host.reset_clip(port);
    host.set_clip(port, &clip_before);
    copy_rect_to_screen(host, port, screen, Some(&bar));
    host.set_sprite_scale(scale_before.0, scale_before.1);
}

/// Lays the background picture in rows across the bar, one more across than fit whole.
fn tile_bar(game: &Game, drawing: &mut impl Drawing, port: &Port, child: &ChildWindow, width: i16) {
    let whole_tiles = width.checked_div(child.tile_width).unwrap_or_else(|| {
        panic!(
            "{ROUTINE} divides the bar's width {width} by a tile width of {}",
            child.tile_width
        )
    });
    let tiles_across = whole_tiles.wrapping_add(1);
    for row in 0..BAR_TILE_ROWS {
        for column in 0..tiles_across {
            let x = column.wrapping_mul(child.tile_width);
            let y = row.wrapping_mul(child.tile_height);
            drawing.draw_sprite(&game.background_tile, port, x, y);
        }
    }
}
