//! Showing the map window's terrain as it lies beneath what the map's pictures hide.

use crate::drawing::grport_get_win_1038_e355;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::map_region::generate_terrain_map;
use crate::screen_area::{rect_height_1038_dfdc, rect_width_1038_dfbd, Rect};
use crate::window_ref::get_win_1038_e372;
use crate::window_system::copy_rect_to_screen_1038_e38f;

/// The map mode in which the map's squares are drawn as bare terrain.
const HIDDEN_TERRAIN_MAP_MODE: i16 = 1;
const ORDINARY_MAP_MODE: i16 = 0;
/// The viewing nation that sees every square.
const EVERY_SQUARE_SEEN: i16 = -1;
/// How many pixels each side of the curtain opens by at a time.
const CURTAIN_STEP: i16 = 8;

/// The original's `MapWin_RevealHiddenTerrain`: draws the game's map window afresh as bare
/// terrain, opens it onto the window like a curtain from the middle, and leaves the map mode
/// ordinary again.
pub fn map_win_reveal_hidden_terrain(game: &mut Game, host: &mut (impl Drawing + WindowSystem)) {
    let window = game.map_window;
    let frame = window.child.rect;
    game.map_mode = HIDDEN_TERRAIN_MAP_MODE;
    host.set_clip(&window.port, &frame);
    let within_frame = Rect {
        left: 0,
        top: 0,
        right: rect_width_1038_dfbd(&frame),
        bottom: rect_height_1038_dfdc(&frame),
    };
    generate_terrain_map(game, host, viewing_nation(game));
    let map_port = game.map_drawing.port;
    host.open_curtain(
        grport_get_win_1038_e355(&window.port),
        grport_get_win_1038_e355(&map_port),
        get_win_1038_e372(&window.screen),
        &within_frame,
        (frame.left, frame.top),
        CURTAIN_STEP,
    );
    host.copy_to_port(&map_port, &window.port, &within_frame, &frame);
    copy_rect_to_screen_1038_e38f(host, &window.port, &window.screen, Some(&frame));
    host.reset_clip(&window.port);
    game.map_mode = ORDINARY_MAP_MODE;
}

fn viewing_nation(game: &Game) -> i16 {
    if game.header.is_whole_map_shown() {
        EVERY_SQUARE_SEEN
    } else {
        game.header.view_nation()
    }
}
