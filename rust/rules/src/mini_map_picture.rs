//! Drawing the whole map small in the mini window, a square of colour for each square of
//! the map, with the part the main window shows outlined.

use crate::arithmetic::shift_left_in_sixteen_bits;
use crate::control_chain::Controls;
use crate::drawing::Port;
use crate::game::{Game, TERRAIN_COLOUR_COUNT};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::position_of_square;
use crate::map_redraw::viewing_nation;
use crate::map_searches::top_unit_in_square;
use crate::mini_map_highlight::{
    holder_colour, is_unit_seen, plane_byte, small_map_layout, MiniMapPicture, HOLDER_SHIFT,
    SEEN_BY_FIRST_NATION, SETTLEMENT_FEATURE, UNIT_FEATURE,
};
use crate::popup_text::PopupFonts;
use crate::screen_area::Rect;
use crate::terrain::terrain_type;
use crate::unit::UnitKind;
use crate::window_classes::ReportWindowParts;
use crate::window_object::{get_window_rect_1060_61dd, ChildWindow};
use crate::window_ref::{get_event_window, Screen, MINI_WINDOW_DIALOG};
use crate::window_system::copy_rect_to_screen_1060_631c;

const ROUTINE: &str = "MiniWin_BlastMiniRegion";

const WHITE: u8 = 15;
const UNSEEN: u8 = 0;
/// The colour a privateer shows in to everyone but its owner, unless it is aboard a ship.
const PRIVATEER_GREY: u8 = 8;
/// A colour of nought is taken as no colour given, and the terrain's is drawn instead.
const NO_COLOUR: u8 = 0;
/// The unit below a privateer that is aboard nothing.
const FIRST_UNIT: i16 = 0;

/// The original's `MiniWin_BlastMiniRegion`: fills the mini window with the colour windows
/// are filled with and draws `columns` by `rows` squares of the map from `x` and `y` on it,
/// each in one colour: white where asked; black where the viewer has not seen it; else the
/// colour of the power or tribe that holds a settlement there or a top unit the viewer has
/// seen, grey for another power's privateer aboard nothing; else, or where that colour is
/// nought, the terrain's colour. Then the part of the map the main window shows is outlined
/// in the colour of the game's text. A viewer of -1 has seen every square.
#[allow(clippy::too_many_arguments)]
pub fn mini_win_blast_mini_region(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    picture: &MiniMapPicture,
    x: i16,
    y: i16,
    columns: i16,
    rows: i16,
    viewer: i16,
    is_drawn_white: bool,
    fonts: PopupFonts,
) {
    host.fill_area(picture.port, picture.frame, i16::from(game.draw_color));
    game.mini_map = small_map_layout(game, picture.frame, ROUTINE);
    let layout = game.mini_map;
    let seen_by_viewer = if viewer >= 0 {
        shift_left_in_sixteen_bits(SEEN_BY_FIRST_NATION, viewer)
    } else {
        0
    };
    let first_square = position_of_square(game.map_size, x, y);
    let map_width = game.map_size.width;
    let mut square = Rect {
        left: layout.origin_x,
        top: layout.origin_y,
        right: layout.origin_x.wrapping_add(layout.square_width),
        bottom: layout.origin_y.wrapping_add(layout.square_height),
    }
    .offset_by(picture.map_area.left, picture.map_area.top);
    for row in 0..rows {
        for column in 0..columns {
            let position = first_square
                .wrapping_add(row.wrapping_mul(map_width) as u16)
                .wrapping_add(column as u16);
            let colour = if is_drawn_white {
                WHITE
            } else if seen_by_viewer != 0
                && seen_by_viewer & u16::from(plane_byte(&game.map.sites, position, ROUTINE)) == 0
            {
                UNSEEN
            } else {
                let place = (x.wrapping_add(column), y.wrapping_add(row));
                let shown =
                    shown_colour(game, host, controls, report, position, place, viewer, fonts);
                if shown == NO_COLOUR {
                    terrain_colour(game, position)
                } else {
                    shown
                }
            };
            host.fill_area(picture.port, &square, i16::from(colour));
            square = square.offset_by(layout.square_width, 0);
        }
        square = square.offset_by(0, layout.square_height);
        square.left = picture.map_area.left.wrapping_add(layout.origin_x);
        square.right = picture
            .map_area
            .left
            .wrapping_add(layout.square_width)
            .wrapping_add(layout.origin_x);
    }
    outline_the_main_view(game, host, picture);
}

/// The colour of the power or tribe holding a settlement on the square, or a top unit the
/// viewer has seen there, or nought.
#[allow(clippy::too_many_arguments)]
fn shown_colour(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    position: u16,
    (x, y): (i16, i16),
    viewer: i16,
    fonts: PopupFonts,
) -> u8 {
    let features = plane_byte(&game.map.features, position, ROUTINE);
    let holder = plane_byte(&game.map.continents, position, ROUTINE) >> HOLDER_SHIFT;
    if features & SETTLEMENT_FEATURE != 0 {
        return holder_colour(game, holder, ROUTINE) as u8;
    }
    if features & UNIT_FEATURE == 0 {
        return NO_COLOUR;
    }
    let top_unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    if top_unit < 0 || !is_unit_seen(game, top_unit, viewer, ROUTINE) {
        return NO_COLOUR;
    }
    if is_privateer_hidden_from(game, top_unit, viewer) {
        return PRIVATEER_GREY;
    }
    holder_colour(game, holder, ROUTINE) as u8
}

/// Whether the unit is another power's privateer, aboard nothing, while the whole map is
/// not shown.
fn is_privateer_hidden_from(game: &Game, unit: i16, viewer: i16) -> bool {
    let record = game
        .units
        .records
        .get(unit as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, past the unit table"));
    record.kind() == UnitKind::PRIVATEER
        && record.owner_nation() as i8 != viewer as i8
        && !game.header.is_whole_map_shown()
        && record.unit_below() < FIRST_UNIT
}

/// Panics for a kind of terrain past the table of terrain colours, which the original reads
/// past.
fn terrain_colour(game: &Game, position: u16) -> u8 {
    let terrain = terrain_type(i16::from(plane_byte(&game.map.terrain, position, ROUTINE)));
    let kind = usize::from(terrain as u8);
    assert!(
        kind < TERRAIN_COLOUR_COUNT,
        "{ROUTINE} reads the colour of terrain {kind}, past the {TERRAIN_COLOUR_COUNT} terrain colours"
    );
    game.terrain_colours[kind]
}

/// Draws a box around the squares of the small map that the main window shows.
fn outline_the_main_view(game: &Game, host: &mut impl Drawing, picture: &MiniMapPicture) {
    let layout = game.mini_map;
    let view = &game.view;
    let left = picture
        .map_area
        .left
        .wrapping_add(layout.origin_x)
        .wrapping_add(view.first_column.wrapping_mul(layout.square_width));
    let top = picture
        .map_area
        .top
        .wrapping_add(layout.origin_y)
        .wrapping_add(view.first_row.wrapping_mul(layout.square_height));
    let right = left.wrapping_add(view.columns.wrapping_mul(layout.square_width));
    let bottom = top.wrapping_add(view.rows.wrapping_mul(layout.square_height));
    host.set_text_color(game.text_color);
    for [from_x, from_y, to_x, to_y] in [
        [left, top, right, top],
        [right, top, right, bottom],
        [right, bottom, left, bottom],
        [left, bottom, left, top],
    ] {
        let ends = Rect {
            left: from_x,
            top: from_y,
            right: to_x,
            bottom: to_y,
        };
        host.draw_line(picture.port, &ends);
    }
}

/// The original's `MiniWin_Draw`: makes the small map's area the whole mini window and draws
/// the whole map in it, kept inside that area.
#[allow(clippy::too_many_arguments)]
pub fn mini_win_draw(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    port: &Port,
    screen: &Screen,
    window: &ChildWindow,
    map_area: &mut Rect,
    fonts: PopupFonts,
) {
    *map_area = get_window_rect_1060_61dd(window);
    host.set_clip(port, map_area);
    let picture = MiniMapPicture {
        port,
        screen,
        frame: &window.rect,
        map_area,
    };
    blast_the_whole_map(game, host, controls, report, &picture, fonts);
    host.reset_clip(port);
}

/// The original's `MiniWin_MiniUpdate`, the mini window's repaint handler: draws the whole
/// small map in the window whose event is handled.
///
/// Panics unless that window is the mini window, the only one whose parts are given: the
/// original would draw into whatever window object the event names.
#[allow(clippy::too_many_arguments)]
pub fn mini_win_mini_update(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    port: &Port,
    screen: &Screen,
    window: &ChildWindow,
    map_area: &mut Rect,
    fonts: PopupFonts,
) {
    let event_window = get_event_window(game);
    assert!(
        event_window == MINI_WINDOW_DIALOG,
        "MiniWin_MiniUpdate reads the window whose event is handled, {event_window:?}, as the \
         mini window"
    );
    mini_win_draw(
        game, host, controls, report, port, screen, window, map_area, fonts,
    );
}

/// The original's `MiniWin_UpdateTerrain`: draws the whole small map again, then copies to
/// the screen the part of the window that `columns` by `rows` squares from `x` and `y` took
/// up in the small map as it was laid out before.
#[allow(clippy::too_many_arguments)]
pub fn mini_win_update_terrain(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    picture: &MiniMapPicture,
    x: i16,
    y: i16,
    columns: i16,
    rows: i16,
    fonts: PopupFonts,
) {
    let layout = game.mini_map;
    let left = x
        .wrapping_mul(layout.square_width)
        .wrapping_add(layout.origin_x)
        .wrapping_add(picture.frame.left);
    let top = y
        .wrapping_mul(layout.square_height)
        .wrapping_add(layout.origin_y)
        .wrapping_add(picture.frame.top);
    let area = Rect {
        left,
        top,
        right: left.wrapping_add(columns.wrapping_mul(layout.square_width)),
        bottom: top.wrapping_add(rows.wrapping_mul(layout.square_height)),
    };
    blast_the_whole_map(game, host, controls, report, picture, fonts);
    copy_rect_to_screen_1060_631c(host, picture.port, picture.screen, Some(&area));
}

fn blast_the_whole_map(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    picture: &MiniMapPicture,
    fonts: PopupFonts,
) {
    let map_size = game.map_size;
    let viewer = viewing_nation(game);
    mini_win_blast_mini_region(
        game,
        host,
        controls,
        report,
        picture,
        0,
        0,
        map_size.width,
        map_size.height,
        viewer,
        false,
        fonts,
    );
}
