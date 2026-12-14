//! Drawing the whole map window afresh: its terrain, settlements, colonies and units.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_colonies::draw_colonies_view;
use crate::map_region::generate_terrain_map;
use crate::map_unit_picture::generate_units;
use crate::map_villages::draw_settlements_view;
use crate::map_window::{show_map, update_terrain};
use crate::popup_text::PopupFonts;
use crate::window_classes::ReportWindowParts;

/// The nation whose view of the terrain shows every square, when the whole map is shown.
const EVERY_SQUARE_SEEN: i16 = -1;

/// The original's `DrawMap`: draws the terrain the viewing nation has seen, or all of it when
/// the whole map is shown, then the settlements, the colonies and the units over it, into the
/// map window's port; copies it to the screen only when `is_shown` is set.
pub fn draw_map(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    is_shown: bool,
    fonts: PopupFonts,
) {
    let viewer = if game.header.is_whole_map_shown() {
        EVERY_SQUARE_SEEN
    } else {
        game.header.view_nation()
    };
    generate_terrain_map(game, host, viewer);
    draw_settlements_view(game, host, controls, report, fonts);
    draw_colonies_view(game, host);
    update_terrain(game, host);
    generate_units(game, host, controls, report, fonts);
    if is_shown {
        show_map(game, host);
    }
}
