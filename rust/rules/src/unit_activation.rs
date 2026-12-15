//! Making a unit the one the player moves: put back on its square, looking around it, and
//! brought into view.

use crate::control_chain::Controls;
use crate::exploration::explore_square;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_redraw::{draw_map_region, possibly_center};
use crate::mini_map_highlight::MiniMapPicture;
use crate::popup_text::PopupFonts;
use crate::stack_placing::{relocate_unit, Square};
use crate::window_classes::ReportWindowParts;

/// How many squares of the map around the unit are drawn afresh when the view stays put, on
/// each side.
const SQUARES_AROUND_REDRAWN: i16 = 3;
const SIDE_REDRAWN: i16 = 2 * SQUARES_AROUND_REDRAWN + 1;
const CURSOR_LEFT_IN_PLACE: bool = false;

/// The original's `unit_activate`: makes `unit` the selected unit. A unit, unlike no unit
/// (below nought), is first put back on top of the stack on its square, explores around it,
/// and is brought into view; when the view did not move for it, the squares around it are
/// drawn afresh.
#[allow(clippy::too_many_arguments)]
pub fn unit_activate(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    unit: i16,
    fonts: PopupFonts,
) {
    if unit >= 0 {
        let record = &game.units.records[unit as usize];
        let square = Square {
            x: i16::from(record.x()),
            y: i16::from(record.y()),
        };
        relocate_unit(game, host, controls, report, unit, square, fonts);
        explore_square(game, host, clock, controls, report, unit, fonts);
        let corner = (square.x, square.y);
        let is_view_moved = possibly_center(
            game,
            host,
            controls,
            report,
            corner,
            corner,
            CURSOR_LEFT_IN_PLACE,
            fonts,
        );
        if !is_view_moved {
            draw_map_region(
                game,
                host,
                controls,
                report,
                mini_map,
                square.x.wrapping_sub(SQUARES_AROUND_REDRAWN),
                square.y.wrapping_sub(SQUARES_AROUND_REDRAWN),
                SIDE_REDRAWN,
                SIDE_REDRAWN,
                true,
                fonts,
            );
        }
    }
    game.header.set_selected_unit(unit);
}
