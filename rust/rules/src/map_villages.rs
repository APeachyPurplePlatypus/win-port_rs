//! The native villages drawn over a picture of the map, each at its square.

use crate::arithmetic::shift_left_in_sixteen_bits;
use crate::child_window::{map_win_get_zoom, EIGHTHS_AT_NO_ZOOM};
use crate::control_chain::Controls;
use crate::drawing::Port;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_colonies::place_on_port;
use crate::map_planes::site_get;
use crate::map_view::{conform_to_view, on_screen, MapView};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::settlement::{Settlement, X_OFFSET, Y_OFFSET};
use crate::village_icon::teepee_draw;
use crate::window_classes::ReportWindowParts;

/// The villages' size on the colony window's map, in eighths: twice as large as it is.
const VILLAGE_MAP_EIGHTHS: i16 = 0x10;
/// A site byte's bit for the first nation that has seen the square; the next nations' follow.
const SEEN_BY_FIRST_NATION: u16 = 0x10;

/// The original's `DrawVillages`: draws every native village on the squares the main window
/// shows onto a port, at twice its size.
#[allow(clippy::too_many_arguments)]
pub fn draw_villages(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    port: &Port,
    fonts: PopupFonts,
) {
    let mut settlement: i16 = 0;
    while settlement < game.header.settlement_count() {
        let (column, row) = settlement_square(game, settlement, "DrawVillages");
        if on_screen(&game.view, column, row) {
            let (across, down) = place_on_port(&game.view, column, row);
            teepee_draw(
                game,
                host,
                controls,
                report,
                port,
                settlement,
                across,
                down,
                VILLAGE_MAP_EIGHTHS,
                fonts,
            );
        }
        settlement = settlement.wrapping_add(1);
    }
}

/// The original's `DrawVillagesRegion`: draws, on the map's port, every native village in a
/// part of the map the main window shows that the viewing nation has seen, at the map
/// window's zoom. With the whole map shown, a village on a square not yet seen is drawn as
/// well.
#[allow(clippy::too_many_arguments)]
pub fn draw_villages_region(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    first_column: i16,
    first_row: i16,
    columns: i16,
    rows: i16,
    fonts: PopupFonts,
) {
    let viewer = i16::from(game.header.view_nation() as u8);
    let seen_by_viewer = shift_left_in_sixteen_bits(SEEN_BY_FIRST_NATION, viewer) as u8;
    let mut region = MapView {
        first_column,
        first_row,
        last_column: first_column.wrapping_add(columns).wrapping_sub(1),
        last_row: first_row.wrapping_add(rows).wrapping_sub(1),
        ..MapView::BLANK
    };
    conform_to_view(
        &game.view,
        &mut region.first_column,
        &mut region.first_row,
        &mut region.last_column,
        &mut region.last_row,
    );
    let mut settlement: i16 = 0;
    while game.header.settlement_count() > settlement {
        let (column, row) = settlement_square(game, settlement, "DrawVillagesRegion");
        let is_drawn = on_screen(&region, column, row)
            && (site_get(game, column, row) & seen_by_viewer != 0
                || game.header.is_whole_map_shown());
        if is_drawn {
            let (across, down) = place_on_port(&game.view, column, row);
            let map_port = game.map_drawing.port;
            let eighths = map_win_get_zoom(&game.map_window.map).wrapping_add(EIGHTHS_AT_NO_ZOOM);
            teepee_draw(
                game, host, controls, report, &map_port, settlement, across, down, eighths, fonts,
            );
        }
        settlement = settlement.wrapping_add(1);
    }
}

/// The original's `draw_settlements_view`: draws the native villages in all of the part of
/// the map the main window shows, as `draw_villages_region` does.
pub fn draw_settlements_view(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let view = game.view;
    draw_villages_region(
        game,
        host,
        controls,
        report,
        view.first_column,
        view.first_row,
        view.columns,
        view.rows,
        fonts,
    );
}

fn settlement_square(game: &Game, settlement: i16, routine: &str) -> (i16, i16) {
    let byte = |offset| {
        let position = field_position::<Settlement>(settlement, offset);
        i16::from(table_byte(&game.settlements, position, routine))
    };
    (byte(X_OFFSET), byte(Y_OFFSET))
}
