//! The land around a colony, drawn as the colony screen shows it behind its work squares.

use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::drawing::Port;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_colonies::{colony_square, draw_colonies};
use crate::map_view::MapView;
use crate::map_villages::draw_villages;
use crate::popup_text::PopupFonts;
use crate::screen_windows::ColonyWindow;
use crate::terrain_square::generate_terrain;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "ColonyWin_GenerateColonyBaseMap";

/// The squares drawn on each side of the colony's own.
const SQUARES_AROUND: i16 = 1;
const SQUARES_ACROSS: i16 = 2 * SQUARES_AROUND + 1;
const SQUARE_SIDE: i16 = 0x40;
const PICTURE_SIDE: i16 = SQUARES_ACROSS * SQUARE_SIDE;

/// The land is drawn at twice its size on the map, and then the scale is put back.
const DOUBLED_SCALE: (i16, i16) = (2, 1);
const PLAIN_SCALE: (i16, i16) = (1, 1);

/// The original's `ColonyWin_GenerateColonyBaseMap`: makes `terrain` the picture of the
/// three by three squares around the colony the screen shows, with the colonies and the
/// villages on them, by borrowing the main window's view for the drawing and putting it
/// back afterwards.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_generate_colony_base_map(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    window: &ColonyWindow,
    terrain: &mut Port,
    fonts: PopupFonts,
) {
    set_colony(game, window.colony);
    host.init_port_sized(terrain, PICTURE_SIDE, PICTURE_SIDE);
    let (column, row) = colony_square(game, window.colony, ROUTINE);
    let (first_column, first_row) = (column - SQUARES_AROUND, row - SQUARES_AROUND);
    host.set_sprite_scale(DOUBLED_SCALE.0, DOUBLED_SCALE.1);
    let main_view = game.view;
    game.view = MapView {
        first_column,
        last_column: column + SQUARES_AROUND,
        first_row,
        last_row: row + SQUARES_AROUND,
        square_width: SQUARE_SIDE,
        square_height: SQUARE_SIDE,
        ..main_view
    };
    for down in 0..SQUARES_ACROSS {
        for across in 0..SQUARES_ACROSS {
            generate_terrain(
                game,
                host,
                terrain,
                first_column + across,
                first_row + down,
                across * SQUARE_SIDE,
                down * SQUARE_SIDE,
                SQUARE_SIDE,
            );
        }
    }
    draw_colonies(game, host, terrain);
    draw_villages(game, host, controls, report, terrain, fonts);
    host.set_sprite_scale(PLAIN_SCALE.0, PLAIN_SCALE.1);
    put_back_the_view(&mut game.view, &main_view);
}

/// Puts back the parts of the main window's view that were borrowed.
fn put_back_the_view(view: &mut MapView, main_view: &MapView) {
    view.first_column = main_view.first_column;
    view.first_row = main_view.first_row;
    view.last_row = main_view.last_row;
    view.last_column = main_view.last_column;
    view.square_width = main_view.square_width;
    // BUG(1995) B128: the squares' height is put back from their width.
    view.square_height = main_view.square_width;
}
