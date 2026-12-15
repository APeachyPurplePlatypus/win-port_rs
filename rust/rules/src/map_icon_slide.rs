//! Slides a unit's picture from one square of the map window to a neighbouring one.

use crate::arithmetic::{min_int_1038_e446, min_int_1040_4483};
use crate::child_window::map_win_tile_size;
use crate::control_chain::Controls;
use crate::drawing::Port;
use crate::game::Game;
use crate::host::{Drawing, Handlers, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_redraw::{possibly_center, update_terrain_region};
use crate::map_unit_picture::generate_units_region;
use crate::map_window::show_map_region;
use crate::mini_map_highlight::MiniMapPicture;
use crate::popup_text::PopupFonts;
use crate::port_making::grport_ctor;
use crate::screen_area::Rect;
use crate::unit_piece::piece_draw_noport;
use crate::window_classes::ReportWindowParts;
use crate::window_system::copy_rect_to_screen_1038_e38f;

/// The game flag that makes pictures slide in steps twice as long.
const FAST_PIECE_SLIDE: i16 = 0x1000;
/// How far a picture moves in a step, in dots, as the slide is fast or not.
const FAST_STEP: i16 = 4;
const SLOW_STEP: i16 = 2;

/// The original's `MapWin_SlideIcon`: slides the unit's picture, drawn with `flags`, from
/// the square at `from` to the square at `to` on the map window. The map is first centred
/// on `from` when that square is near an edge of the view; the squares both stand on are
/// drawn afresh, terrain and units, and the picture is drawn over them at each step and the
/// squares copied to the screen.
///
/// The original also takes another unit, and does nothing with it.
#[allow(clippy::too_many_arguments)]
pub fn map_win_slide_icon(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    unit_index: i16,
    flags: i16,
    from: (i16, i16),
    to: (i16, i16),
    fonts: PopupFonts,
) {
    let square_size = map_win_tile_size(&game.map_window.map);
    let mut keeper = Port::default();
    grport_ctor(&mut keeper);
    host.do_all_tasks();
    possibly_center(game, host, controls, report, from, from, true, fonts);

    let first_column = min_int_1038_e446(from.0, to.0);
    let first_row = min_int_1038_e446(from.1, to.1);
    let columns = squares_spanned(from.0, to.0);
    let rows = squares_spanned(from.1, to.1);
    update_terrain_region(
        game,
        host,
        controls,
        report,
        mini_map,
        first_column,
        first_row,
        columns,
        rows,
        fonts,
    );
    generate_units_region(
        game,
        host,
        controls,
        report,
        first_column,
        first_row,
        columns,
        rows,
        fonts,
    );

    let frame = game.map_window.child.rect;
    let left = frame.left.wrapping_add(squares_into_view(
        first_column,
        game.view.first_column,
        square_size,
    ));
    let top = frame.top.wrapping_add(squares_into_view(
        first_row,
        game.view.first_row,
        square_size,
    ));
    let width = columns.wrapping_mul(square_size);
    let height = rows.wrapping_mul(square_size);
    let (step, steps) = if game.header.game_flags() & FAST_PIECE_SLIDE != 0 {
        (FAST_STEP, square_size >> 2)
    } else {
        (SLOW_STEP, square_size >> 1)
    };
    let step_across = direction(from.0, to.0).wrapping_mul(step);
    let step_down = direction(from.1, to.1).wrapping_mul(step);
    let mut picture_x = squares_into_view(from.0, game.view.first_column, square_size);
    let mut picture_y = squares_into_view(from.1, game.view.first_row, square_size);
    let half_square = square_size >> 1;

    let kept_area = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    let slid_area = Rect {
        left,
        top,
        right: left.wrapping_add(width),
        bottom: top.wrapping_add(height),
    };
    host.init_port(&mut keeper, Some(&kept_area));
    host.copy_to_port(&game.map_window.port, &keeper, &slid_area, &kept_area);
    for _ in 0..steps.wrapping_add(1) {
        host.copy_to_port(&keeper, &game.map_window.port, &kept_area, &slid_area);
        piece_draw_noport(
            game,
            host,
            unit_index,
            flags,
            picture_x.wrapping_add(half_square),
            picture_y,
        );
        let map_window = &game.map_window;
        copy_rect_to_screen_1038_e38f(host, &map_window.port, &map_window.screen, Some(&slid_area));
        picture_x = picture_x.wrapping_add(step_across);
        picture_y = picture_y.wrapping_add(step_down);
    }
    host.dispose_port(&mut keeper);
}

/// How many steps `animate_unit_move` slides a picture in, one dot each.
const ANIMATION_STEPS: i16 = 8;
/// Where `animate_unit_move` takes the map's first square to be in the window, in dots: a
/// fixed place, where `MapWin_SlideIcon` asks the map window's frame.
const ANIMATION_ORIGIN: (i16, i16) = (10, 0x20);
/// Squares `animate_unit_move` adds to a square's place in the view before it draws a unit
/// there. Nothing in the game writes the two words the original keeps them in, and they lie
/// in the part of the data segment that starts zeroed.
const DRAWN_UNIT_SHIFT_IN_SQUARES: (i16, i16) = (0, 0);
/// How far below the top of its square `animate_unit_move` draws a unit standing there.
const DRAWN_UNIT_DROP: i16 = 8;
/// The flag of `animate_unit_move` that has the other unit drawn again afterwards.
const OTHER_UNIT_REDRAWN: i16 = 0x10;
/// The flags the other unit is drawn with.
const OTHER_UNIT_FLAGS: i16 = 0;
const ANIMATION_ROUTINE: &str = "animate_unit_move";

/// The original's `animate_unit_move`: slides the unit's picture, drawn with `flags`, from
/// the square at `from` to the square at `to`, one dot a step for eight steps. The map is
/// first centred on `from` when that square is near an edge of the view, and the squares
/// both stand on are drawn afresh, terrain and units. The slide is drawn on the map's own
/// picture, placed as though the map began at a fixed point of the window, and copied to the
/// screen as though the place in dots were squares of the map.
///
/// With `other_unit` given (not negative), that unit is drawn on its square first; after the
/// slide its square and `from` are drawn afresh, the other unit drawn there again when
/// `flags` asks, and the sliding unit drawn back on `from`.
///
/// Nothing in the original calls it.
#[allow(clippy::too_many_arguments)]
pub fn animate_unit_move(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    unit_index: i16,
    flags: i16,
    other_unit: i16,
    from: (i16, i16),
    to: (i16, i16),
    fonts: PopupFonts,
) {
    let mut keeper = Port::default();
    grport_ctor(&mut keeper);
    let square_size = map_win_tile_size(&game.map_window.map);
    host.do_all_tasks();
    possibly_center(game, host, controls, report, from, from, true, fonts);

    let first_column = min_int_1040_4483(from.0, to.0);
    let first_row = min_int_1040_4483(from.1, to.1);
    let columns = squares_spanned(from.0, to.0);
    let rows = squares_spanned(from.1, to.1);
    update_terrain_region(
        game,
        host,
        controls,
        report,
        mini_map,
        first_column,
        first_row,
        columns,
        rows,
        fonts,
    );
    generate_units_region(
        game,
        host,
        controls,
        report,
        first_column,
        first_row,
        columns,
        rows,
        fonts,
    );
    let other_square = (other_unit >= 0).then(|| unit_square(game, other_unit));
    if let Some(square) = other_square {
        update_terrain_region(
            game, host, controls, report, mini_map, square.0, square.1, 1, 1, fonts,
        );
        draw_unit_on_square(game, host, other_unit, OTHER_UNIT_FLAGS, square);
    }

    let left = squares_into_view(first_column, game.view.first_column, square_size)
        .wrapping_add(ANIMATION_ORIGIN.0);
    let top = squares_into_view(first_row, game.view.first_row, square_size)
        .wrapping_add(ANIMATION_ORIGIN.1);
    let width = columns.wrapping_mul(square_size);
    let height = rows.wrapping_mul(square_size);
    let kept_area = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    let slid_area = Rect {
        left,
        top,
        right: left.wrapping_add(width),
        bottom: top.wrapping_add(height),
    };
    host.init_port(&mut keeper, Some(&kept_area));
    host.copy_to_port(&game.map_drawing.port, &keeper, &slid_area, &kept_area);

    let step_across = direction(from.0, to.0);
    let step_down = direction(from.1, to.1);
    let mut picture_x = left.wrapping_add(square_if_backwards(step_across, square_size));
    let mut picture_y = top.wrapping_add(square_if_backwards(step_down, square_size));
    for _ in 0..ANIMATION_STEPS {
        host.copy_to_port(&keeper, &game.map_drawing.port, &kept_area, &slid_area);
        piece_draw_noport(game, host, unit_index, flags, picture_x, picture_y);
        show_map_region(
            game,
            host,
            left.wrapping_sub(1),
            top.wrapping_sub(1),
            width.wrapping_add(1),
            height.wrapping_add(1),
        );
        picture_x = picture_x.wrapping_add(step_across);
        picture_y = picture_y.wrapping_add(step_down);
    }

    if let Some(square) = other_square {
        update_terrain_region(
            game, host, controls, report, mini_map, square.0, square.1, 1, 1, fonts,
        );
        if flags & OTHER_UNIT_REDRAWN != 0 {
            draw_unit_on_square(game, host, other_unit, OTHER_UNIT_FLAGS, square);
        }
        update_terrain_region(
            game, host, controls, report, mini_map, from.0, from.1, 1, 1, fonts,
        );
        draw_unit_on_square(game, host, unit_index, flags, from);
        show_map_region(game, host, left, top, width, height);
    }
    host.dispose_port(&mut keeper);
}

/// The square a unit stands on.
fn unit_square(game: &Game, unit_index: i16) -> (i16, i16) {
    let unit = usize::try_from(unit_index)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| {
            panic!("{ANIMATION_ROUTINE} reads unit {unit_index}, outside the unit table")
        });
    (i16::from(unit.x()), i16::from(unit.y()))
}

/// Draws a unit's picture on a square of the map, as `animate_unit_move` places it.
fn draw_unit_on_square(
    game: &mut Game,
    drawing: &mut impl Drawing,
    unit_index: i16,
    flags: i16,
    (column, row): (i16, i16),
) {
    let view = &game.view;
    let x = column
        .wrapping_sub(view.first_column)
        .wrapping_add(DRAWN_UNIT_SHIFT_IN_SQUARES.0)
        .wrapping_mul(view.square_width);
    let y = row
        .wrapping_sub(view.first_row)
        .wrapping_add(DRAWN_UNIT_SHIFT_IN_SQUARES.1)
        .wrapping_mul(view.square_height)
        .wrapping_add(DRAWN_UNIT_DROP);
    piece_draw_noport(game, drawing, unit_index, flags, x, y);
}

/// A slide that goes backwards along an axis starts a whole square along it.
fn square_if_backwards(direction: i16, square_size: i16) -> i16 {
    if direction < 0 {
        square_size
    } else {
        0
    }
}

/// How many squares across (or down) the two squares take: two where they differ, one
/// where they are the same.
fn squares_spanned(from: i16, to: i16) -> i16 {
    if from == to {
        1
    } else {
        2
    }
}

/// Where a square is from the first square of the view, in dots.
fn squares_into_view(square: i16, first_in_view: i16, square_size: i16) -> i16 {
    square.wrapping_sub(first_in_view).wrapping_mul(square_size)
}

/// Which way the slide goes along one axis: 1, -1 or 0.
fn direction(from: i16, to: i16) -> i16 {
    to.wrapping_sub(from).signum()
}
