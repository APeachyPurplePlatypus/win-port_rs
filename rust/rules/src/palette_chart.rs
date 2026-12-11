//! A test chart of the palette: every colour as a block of its own, sixteen to a row.

use crate::drawing::Port;
use crate::host::{Drawing, WindowSystem};
use crate::window_ref::Screen;
use crate::window_system::copy_all_to_screen_1050_843b;

const CHART_SIZE: i16 = 0x100;
const BLOCK_SIZE: i16 = 16;
const BLOCKS_IN_A_ROW: i16 = 16;

/// The original's `draw_palette_chart`: sets each dot of a square of 256 by 256 at the top
/// left of a game window's drawing port, a column of dots at a time, to the colour of the
/// block of 16 by 16 it is in, the blocks numbered across then down; then shows the port on
/// the window.
pub fn draw_palette_chart(host: &mut (impl Drawing + WindowSystem), port: &Port, screen: &Screen) {
    for x in 0..CHART_SIZE {
        for y in 0..CHART_SIZE {
            host.set_pixel(port, x, y, color_of_block_at(x, y));
        }
    }
    copy_all_to_screen_1050_843b(host, port, screen);
}

fn color_of_block_at(x: i16, y: i16) -> i16 {
    y / BLOCK_SIZE * BLOCKS_IN_A_ROW + x / BLOCK_SIZE
}
