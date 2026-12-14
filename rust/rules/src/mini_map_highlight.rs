//! Showing the active unit on the small map, by filling its square with a colour that blinks.

use crate::arithmetic::{max_int_1060_63f4, min_int_1060_641a, shift_left_in_sixteen_bits};
use crate::control_chain::Controls;
use crate::drawing::Port;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::position_of_square;
use crate::map_searches::top_unit_in_square;
use crate::mini_window::MiniMapLayout;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::screen_area::{rect_height_1060_63d4, rect_width_1060_63b5, Rect};
use crate::tribe::TRIBE_COUNT;
use crate::unit::{Unit, OWNER_AND_FLAGS_OFFSET, X_OFFSET, Y_OFFSET};
use crate::window_classes::ReportWindowParts;
use crate::window_object::{get_window_rect_1060_61dd, ChildWindow};
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen_1060_631c;

const ROUTINE: &str = "MiniWin_HighlightActiveUnit_cell";

/// A site byte's bit for the first nation that has seen the square; the next nations' follow.
pub(crate) const SEEN_BY_FIRST_NATION: u16 = 0x10;
/// The same bits in a unit's owner byte, for the first nation that has seen the unit.
const UNIT_SEEN_BY_FIRST_NATION: u16 = 0x10;
pub(crate) const UNIT_FEATURE: u8 = 0x01;
pub(crate) const SETTLEMENT_FEATURE: u8 = 0x02;
/// The holder of a square is in the high four bits of its continent byte.
pub(crate) const HOLDER_SHIFT: u8 = 4;
const SPAIN: i16 = 2;
/// The colours the active unit's square blinks in: Spain's, whose map colour is the usual
/// one, and everyone else's.
const BLINK_COLOUR_FOR_SPAIN: i16 = 0xf9;
const BLINK_COLOUR: i16 = 0xff;
/// The holder taken where the original reads a register it never set.
const HOLDER_NEVER_NAMED: u8 = 0;
/// The viewer that sees every square, when the whole map is shown.
const EVERY_SQUARE_SEEN: i16 = -1;

/// The parts of the mini window that drawing on its small map needs.
pub struct MiniMapPicture<'a> {
    pub port: &'a Port,
    pub screen: &'a Screen,
    /// The window's own rectangle, whose size sets the size of the small map's squares.
    pub frame: &'a Rect,
    /// The area of the window the small map is drawn in.
    pub map_area: &'a Rect,
}

/// The original's `MiniWin_HighlightActiveUnit`: makes the small map's area the whole mini
/// window and shows the active unit on it, sweeping the whole map as the viewing nation
/// sees it, or as no one does when the whole map is shown.
#[allow(clippy::too_many_arguments)]
pub fn mini_win_highlight_active_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    port: &Port,
    screen: &Screen,
    window: &ChildWindow,
    map_area: &mut Rect,
    is_blink_on: bool,
    fonts: PopupFonts,
) {
    *map_area = get_window_rect_1060_61dd(window);
    host.set_clip(port, map_area);
    let viewer = mini_map_viewer(game);
    let map_size = game.map_size;
    let picture = MiniMapPicture {
        port,
        screen,
        frame: &window.rect,
        map_area,
    };
    mini_win_highlight_active_unit_cell(
        game,
        host,
        controls,
        report,
        &picture,
        0,
        0,
        map_size.width,
        map_size.height,
        viewer,
        false,
        is_blink_on,
        fonts,
    );
    host.reset_clip(port);
}

/// The nation the small map is drawn as seen by, or -1 for every square seen while the
/// whole map is shown.
pub(crate) fn mini_map_viewer(game: &Game) -> i16 {
    if game.header.is_whole_map_shown() {
        EVERY_SQUARE_SEEN
    } else {
        game.header.view_nation()
    }
}

/// The original's `MiniWin_HighlightActiveUnit_cell`: sweeps a part of the small map, from
/// `x` and `y` for `columns` by `rows` squares, row by row, looking at each square's holder
/// as the small map's colours would; at the square whose place in the sweep is the active
/// unit's column and row, fills that square with the blink colour, or with the colour of the
/// holder last seen, copies it to the screen and stops. Nothing is done while the turn is
/// to end. Searching a square that shows units for its top unit can tell the player of
/// units the map shows and the unit table lacks.
#[allow(clippy::too_many_arguments)]
pub fn mini_win_highlight_active_unit_cell(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    picture: &MiniMapPicture,
    x: i16,
    y: i16,
    columns: i16,
    rows: i16,
    viewer: i16,
    is_drawn_white: bool,
    is_blink_on: bool,
    fonts: PopupFonts,
) {
    if game.header.is_end_of_turn_pending() {
        return;
    }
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
    // BUG(1995) B124: the holder starts as a register the original never sets.
    let mut holder = HOLDER_NEVER_NAMED;
    for row in 0..rows {
        for column in 0..columns {
            let position = first_square
                .wrapping_add(row.wrapping_mul(map_width) as u16)
                .wrapping_add(column as u16);
            let features = plane_byte(&game.map.features, position, ROUTINE);
            let square_holder = plane_byte(&game.map.continents, position, ROUTINE) >> HOLDER_SHIFT;
            let sites = plane_byte(&game.map.sites, position, ROUTINE);
            let is_hidden = seen_by_viewer != 0 && seen_by_viewer & u16::from(sites) == 0;
            if !is_drawn_white && !is_hidden {
                let is_holder_shown = features & SETTLEMENT_FEATURE != 0
                    || features & UNIT_FEATURE != 0
                        && is_top_unit_seen(
                            game,
                            host,
                            controls,
                            report,
                            x.wrapping_add(column),
                            y.wrapping_add(row),
                            viewer,
                            fonts,
                        );
                if is_holder_shown {
                    holder = square_holder;
                }
            }
            if is_the_active_units_square(game, column, row) {
                let colour = if !is_blink_on {
                    holder_colour(game, holder, ROUTINE)
                } else if game.header.turn_nation() == SPAIN {
                    BLINK_COLOUR_FOR_SPAIN
                } else {
                    BLINK_COLOUR
                };
                host.fill_area(picture.port, &square, colour);
                copy_rect_to_screen_1060_631c(host, picture.port, picture.screen, Some(&square));
                return;
            }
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
}

/// The size of the small map's squares, as many whole pixels as fit the window for each
/// square of the map and at least one, and where the small map starts so that it is
/// centred in the window.
pub(crate) fn small_map_layout(game: &Game, frame: &Rect, routine: &str) -> MiniMapLayout {
    let width = rect_width_1060_63b5(frame);
    let height = rect_height_1060_63d4(frame);
    let map_size = game.map_size;
    let square_width = max_int_1060_63f4(divided(width, map_size.width, routine), 1);
    let square_height = max_int_1060_63f4(divided(height, map_size.height, routine), 1);
    let columns_shown = min_int_1060_641a(width.wrapping_div(square_width), map_size.width);
    let rows_shown = min_int_1060_641a(height.wrapping_div(square_height), map_size.height);
    let width_left = width.wrapping_sub(columns_shown.wrapping_mul(square_width));
    let height_left = height.wrapping_sub(rows_shown.wrapping_mul(square_height));
    MiniMapLayout {
        origin_x: width_left >> 1,
        origin_y: height_left >> 1,
        square_width,
        square_height,
    }
}

/// Panics for a map of no width or height, which the original divides by.
fn divided(size: i16, squares: i16, routine: &str) -> i16 {
    assert!(squares != 0, "{routine} divides by a map size of 0");
    size.wrapping_div(squares)
}

pub(crate) fn plane_byte(plane: &[u8], position: u16, routine: &str) -> u8 {
    let position = usize::from(position);
    assert!(
        position < plane.len(),
        "{routine} reads byte {position} of a map plane that holds {}",
        plane.len()
    );
    plane[position]
}

/// Whether the square has a top unit that the viewer has seen, or the whole map is shown.
#[allow(clippy::too_many_arguments)]
fn is_top_unit_seen(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    x: i16,
    y: i16,
    viewer: i16,
    fonts: PopupFonts,
) -> bool {
    let top_unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    if top_unit < 0 {
        return false;
    }
    is_unit_seen(game, top_unit, viewer, ROUTINE)
}

/// Whether the viewer has seen the unit, or the whole map is shown.
pub(crate) fn is_unit_seen(game: &Game, unit: i16, viewer: i16, routine: &str) -> bool {
    let owner_and_flags = unit_byte(game, unit, OWNER_AND_FLAGS_OFFSET, routine);
    let seen_by_viewer = shift_left_in_sixteen_bits(UNIT_SEEN_BY_FIRST_NATION, viewer);
    seen_by_viewer & u16::from(owner_and_flags) != 0 || game.header.is_whole_map_shown()
}

/// Whether the active unit's column and row are the sweep's own count of columns and rows.
fn is_the_active_units_square(game: &Game, column: i16, row: i16) -> bool {
    let active_unit = game.header.selected_unit();
    i16::from(unit_byte(game, active_unit, X_OFFSET, ROUTINE)) == column
        && i16::from(unit_byte(game, active_unit, Y_OFFSET, ROUTINE)) == row
}

pub(crate) fn unit_byte(game: &Game, unit: i16, offset: usize, routine: &str) -> u8 {
    let position = field_position::<Unit>(unit, offset);
    table_byte(&game.units.records, position, routine)
}

/// A power's map colour, or a tribe's.
///
/// Panics for a holder past the tribes, whose colour the original reads past their table.
pub(crate) fn holder_colour(game: &Game, holder: u8, routine: &str) -> i16 {
    let powers = usize::from(EUROPEAN_NATION_COUNT);
    let holder = usize::from(holder);
    if holder < powers {
        return i16::from(game.nation_colours[holder]);
    }
    let tribe = holder - powers;
    assert!(
        tribe < TRIBE_COUNT,
        "{routine} reads the colour of holder {holder}, past the tribes' colours"
    );
    i16::from(game.data_tables.tribe_colours[tribe])
}
