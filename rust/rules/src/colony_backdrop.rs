//! Painting the colony screen's backdrop, which every panel of the screen is drawn from.

use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{port_height_1010_ebed, port_width_1010_ebd4, Port, Sprite};
use crate::game::Game;
use crate::host::Drawing;
use crate::port_making::grport_ctor;
use crate::screen_area::Rect;

const BACKDROP_WIDTH: i16 = 0x280;
const BACKDROP_HEIGHT: i16 = 0x1b8;

/// The two halves of the screen above its bottom picture, each tiled with its own picture
/// and framed.
const LEFT_HALF: Rect = Rect {
    left: 0,
    top: 0,
    right: 0x190,
    bottom: 0x109,
};
const RIGHT_HALF: Rect = Rect {
    left: 0x190,
    top: 0,
    right: 0x280,
    bottom: 0x109,
};
/// The tiles are laid from the top of each half down to where they stop being laid,
/// which the bottom picture then covers.
const LEFT_TILES_BOTTOM: i16 = 0x138;
const RIGHT_TILES_BOTTOM: i16 = 0x149;
const LEFT_TILE_STEP: (i16, i16) = (0x20, 0x20);
const RIGHT_TILE_STEP: (i16, i16) = (0x3e, 0x2f);
const FRAME_COLOR: u8 = 0;

const BOTTOM_PICTURE: i16 = 0xfa;
const BOTTOM_PICTURE_FIRST_COLOR: i16 = 0x28;
const BOTTOM_PICTURE_COLOR_COUNT: i16 = 0x60;

/// The original's `ColonyWin_LoadColony`: makes the colony screen's backdrop port the
/// screen's size and paints it: the left half tiled with the trade routes' panel and the
/// right with the popups' tile, each framed two pixels thick, and the bottom picture loaded
/// and copied in under them.
pub fn colony_win_load_colony(game: &Game, host: &mut impl Drawing, backdrop: &mut Port) {
    let mut bottom_picture = Port::default();
    grport_ctor(&mut bottom_picture);
    host.init_port_sized(backdrop, BACKDROP_WIDTH, BACKDROP_HEIGHT);
    let left_tiles = Rect {
        bottom: LEFT_TILES_BOTTOM,
        ..LEFT_HALF
    };
    let right_tiles = Rect {
        bottom: RIGHT_TILES_BOTTOM,
        ..RIGHT_HALF
    };
    tile(
        host,
        backdrop,
        &game.route_panel_sprite,
        &left_tiles,
        LEFT_TILE_STEP,
    );
    tile(
        host,
        backdrop,
        &game.background_tile,
        &right_tiles,
        RIGHT_TILE_STEP,
    );
    host.set_text_color(FRAME_COLOR);
    frame_twice(host, backdrop, &LEFT_HALF);
    frame_twice(host, backdrop, &RIGHT_HALF);
    copy_in_the_bottom_picture(host, backdrop, &mut bottom_picture);
    host.dispose_port(&mut bottom_picture);
}

/// Draws the picture at every step across and down that starts inside the area.
fn tile(host: &mut impl Drawing, port: &Port, picture: &Sprite, area: &Rect, step: (i16, i16)) {
    let (across, down) = step;
    for y in (area.top..area.bottom).step_by(down as usize) {
        for x in (area.left..area.right).step_by(across as usize) {
            host.draw_sprite(picture, port, x, y);
        }
    }
}

/// Draws the outline of the area and of the area one pixel inside it.
fn frame_twice(host: &mut impl Drawing, port: &Port, area: &Rect) {
    host.draw_rect(port, area);
    let inside = Rect {
        left: area.left + 1,
        top: area.top + 1,
        right: area.right - 1,
        bottom: area.bottom - 1,
    };
    host.draw_rect(port, &inside);
}

fn copy_in_the_bottom_picture(host: &mut impl Drawing, backdrop: &Port, picture: &mut Port) {
    host.load_picture(
        picture,
        BOTTOM_PICTURE,
        BOTTOM_PICTURE_FIRST_COLOR,
        BOTTOM_PICTURE_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
    let whole_picture = Rect {
        left: 0,
        top: 0,
        right: port_width_1010_ebd4(picture),
        bottom: port_height_1010_ebed(picture),
    };
    let under_the_halves = Rect {
        left: whole_picture.left,
        top: whole_picture.top.wrapping_add(LEFT_HALF.bottom),
        right: whole_picture.right,
        bottom: whole_picture.bottom.wrapping_add(LEFT_HALF.bottom),
    };
    host.copy_to_port(picture, backdrop, &whole_picture, &under_the_halves);
}
