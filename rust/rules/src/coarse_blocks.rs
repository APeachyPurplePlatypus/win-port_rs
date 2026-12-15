//! Which block of the map's coarse grid a unit heads for.

use crate::arithmetic::xy_dist;
use crate::close_route::move_dist;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::{CoarseGrid, COARSE_GRID_COLUMNS, COARSE_GRID_ROWS};
use crate::map_planes::get_valid_square;
use crate::popup_text::PopupFonts;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "find_4";

/// A block of the coarse grid is four squares by four.
const BLOCK_SHIFT: i16 = 2;
/// The squares looked at in a block are the two by two from here.
const BLOCK_CENTRE_OFFSET: i16 = 1;
/// The direction whose step goes nowhere: the unit's own block.
const OWN_BLOCK: usize = 8;
const NEIGHBOUR_DIRECTIONS: usize = 8;
/// Farther than any block whose centre is looked at.
const FARTHEST_DISTANCE: i16 = 0x63;
/// The longest route to a block's square that counts.
const ROUTE_LIMIT: i16 = 0x12;

type Square = (i16, i16);

/// The original's `find_4`: the block of the coarse grid that a unit at (`x`, `y`) heads for,
/// of sea blocks when `wants_sea` is not nought and of land blocks otherwise. It is the
/// unit's own block when that is marked and has a square of the kind the unit can reach,
/// and otherwise the neighbouring block of that kind whose centre is nearest. The block
/// chosen becomes the route's target; gives whether there was one.
///
/// Panics when the unit's own block is outside the grid: the original would read whatever
/// lies past it.
#[allow(clippy::too_many_arguments)]
pub fn find_4(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    wants_sea: i16,
    fonts: PopupFonts,
) -> bool {
    let unit_square = (x, y);
    let own_block = (x >> BLOCK_SHIFT, y >> BLOCK_SHIFT);
    let is_own_block_taken = is_marked(game, wants_sea, own_block)
        && has_reachable_square(
            game,
            host,
            controls,
            report,
            block_centre(own_block),
            unit_square,
            wants_sea,
            fonts,
        );
    let heading = if is_own_block_taken {
        Some(OWN_BLOCK)
    } else {
        nearest_neighbouring_block(game, host, controls, report, unit_square, wants_sea, fonts)
    };
    let Some(direction) = heading else {
        return false;
    };
    let (column, row) = block_in_direction(game, own_block, direction);
    game.path_search.target_column = column;
    game.path_search.target_row = row;
    true
}

/// The neighbouring block of the kind wanted, inside the grid, whose centre is nearest the
/// unit and has a square the unit can reach; the first in the order of directions on a tie.
fn nearest_neighbouring_block(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_square: Square,
    wants_sea: i16,
    fonts: PopupFonts,
) -> Option<usize> {
    let own_block = (unit_square.0 >> BLOCK_SHIFT, unit_square.1 >> BLOCK_SHIFT);
    let mut nearest_distance = FARTHEST_DISTANCE;
    let mut nearest = None;
    for direction in 0..NEIGHBOUR_DIRECTIONS {
        let block = block_in_direction(game, own_block, direction);
        if !is_inside_grid(block) || !is_marked(game, wants_sea, block) {
            continue;
        }
        let centre = block_centre(block);
        let distance = xy_dist(
            unit_square.0.wrapping_sub(centre.0),
            unit_square.1.wrapping_sub(centre.1),
        );
        if distance >= nearest_distance {
            continue;
        }
        if has_reachable_square(
            game,
            host,
            controls,
            report,
            centre,
            unit_square,
            wants_sea,
            fonts,
        ) {
            nearest_distance = distance;
            nearest = Some(direction);
        }
    }
    nearest
}

/// Whether the unit has a route to the first square of the kind wanted among the two by two
/// from `centre`.
#[allow(clippy::too_many_arguments)]
fn has_reachable_square(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    centre: Square,
    unit_square: Square,
    wants_sea: i16,
    fonts: PopupFonts,
) -> bool {
    let Some(square) = get_valid_square(game, centre.0, centre.1, wants_sea) else {
        return false;
    };
    let distance = move_dist(
        game,
        host,
        controls,
        report,
        square,
        unit_square,
        wants_sea,
        ROUTE_LIMIT,
        fonts,
    );
    distance >= 0
}

fn block_in_direction(game: &Game, (column, row): Square, direction: usize) -> Square {
    let steps = &game.steps;
    (
        i16::from(steps.column_steps[direction]).wrapping_add(column),
        i16::from(steps.row_steps[direction]).wrapping_add(row),
    )
}

fn block_centre((column, row): Square) -> Square {
    (
        (column << BLOCK_SHIFT).wrapping_add(BLOCK_CENTRE_OFFSET),
        (row << BLOCK_SHIFT).wrapping_add(BLOCK_CENTRE_OFFSET),
    )
}

fn is_inside_grid((column, row): Square) -> bool {
    (0..COARSE_GRID_COLUMNS as i16).contains(&column) && (0..COARSE_GRID_ROWS as i16).contains(&row)
}

/// Whether the grid of the kind wanted marks a block. The grid is read by the block's byte
/// position, as the original's indexing does.
fn is_marked(game: &Game, wants_sea: i16, (column, row): Square) -> bool {
    let grid = if wants_sea != 0 {
        &game.coarse_sea
    } else {
        &game.coarse_land
    };
    grid_byte(grid, column, row) != 0
}

fn grid_byte(grid: &CoarseGrid, column: i16, row: i16) -> u8 {
    let position = i32::from(column) * COARSE_GRID_ROWS as i32 + i32::from(row);
    let bytes = grid.as_flattened();
    assert!(
        (0..bytes.len() as i32).contains(&position),
        "{ROUTINE} reads block ({column}, {row}) at byte {position} of a grid of {}",
        bytes.len()
    );
    bytes[position as usize]
}
