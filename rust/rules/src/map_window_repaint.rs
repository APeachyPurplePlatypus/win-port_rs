//! The map window painted afresh after its zoom has changed.

use crate::child_window::{EIGHTHS_AT_NO_ZOOM, EIGHTHS_IN_A_WHOLE};
use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::game::Game;
use crate::game_window::{game_win_redraw, grport_resize_port};
use crate::host::{Drawing, Handlers, Resources, SystemControls, TickClock, WindowSystem};
use crate::main_screen_layout::MainScreenWindow;
use crate::map_redraw::draw_map;
use crate::map_window::MAP_WINDOW_OBJECT;
use crate::popup_text::PopupFonts;
use crate::screen_area::{rect_height_1038_dfdc, rect_width_1038_dfbd, Rect};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::get_event_window;

const ROUTINE: &str = "MapWin_RedrawMap";

const WHOLE_SIZE: (i16, i16) = (1, 1);

/// The original's `MapWin_RedrawMap`, the map window's repaint handler: makes the picture
/// of the map anew at the window's size with the game's colours, draws the whole map into
/// it at the window's zoom, and draws the small map's window afresh.
pub fn map_win_redraw_map(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    small_map: &MainScreenWindow,
    fonts: PopupFonts,
) {
    let event_window = get_event_window(game);
    assert!(
        event_window == MAP_WINDOW_OBJECT,
        "{ROUTINE} reads the window whose event is handled, {event_window:?}, as the map window"
    );
    let window_area = game.map_window.child.rect;
    let eighths = game.map_window.map.zoom.wrapping_add(EIGHTHS_AT_NO_ZOOM);
    let picture_area = Rect {
        left: 0,
        top: 0,
        right: rect_width_1038_dfbd(&window_area),
        bottom: rect_height_1038_dfdc(&window_area),
    };
    let mut picture = game.map_drawing.port;
    grport_resize_port(host, &mut picture, Some(&picture_area));
    host.sync_port_colors(&mut picture, GAME_PALETTE_AT);
    game.map_drawing.port = picture;
    host.set_sprite_scale(eighths, EIGHTHS_IN_A_WHOLE);
    draw_map(game, host, controls, report, true, fonts);
    let parts = small_map.parts;
    game_win_redraw(
        game,
        host,
        small_map.object,
        &parts.game,
        &parts.port,
        &parts.screen,
    );
    host.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
}
