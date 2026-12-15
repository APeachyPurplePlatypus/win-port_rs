//! The long-range route: across the coarse grid's blocks, the square a unit heads for next.

use crate::close_route::show_route;
use crate::coarse_blocks::find_4;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::{map_dist, CoarseGrid, COARSE_GRID_COLUMNS, COARSE_GRID_ROWS};
use crate::map_planes::get_valid_square;
use crate::path_search::QUEUE_CAPACITY;
use crate::popup_text::PopupFonts;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "far_move";

type Square = (i16, i16);
type Block = (i16, i16);

const FIRST_SHIP: i16 = 13;
const LAST_SHIP: i16 = 18;
const FAR_MOVES_DISPLAY: i16 = 0x20;

const DIRECTION_COUNT: usize = 8;
/// The depth of the block the search starts from, the target's; nought is a block not
/// reached.
const TARGET_DEPTH: u8 = 1;
const UNREACHED: u8 = 0;
/// Deeper than any block the search is expected to reach.
const DEEPEST: i16 = 0x63;
const QUEUE_MASK: i16 = QUEUE_CAPACITY as i16 - 1;

/// A block of the coarse grid is four squares by four.
const BLOCK_SHIFT: i16 = 2;
/// The squares looked at in a block are the two by two from here.
const BLOCK_CENTRE_OFFSET: i16 = 1;

/// The original's `far_move`: whether the block of the coarse grid holding (`start_x`,
/// `start_y`) is joined to the block holding (`target_x`, `target_y`), each first moved by
/// [`find_4`] onto a block of the kind the route's unit travels. The route's target becomes
/// the square to head for: in the neighbouring block nearest the target along the joins, or
/// the target itself when there is none. The start's block is kept for the next search.
#[allow(clippy::too_many_arguments)]
pub fn far_move(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    (start_x, start_y): Square,
    target: Square,
    fonts: PopupFonts,
) -> bool {
    let is_shown = is_route_shown(game);
    set_target(game, target);
    let wants_sea = i16::from((FIRST_SHIP..=LAST_SHIP).contains(&game.path_search.unit_type));
    let is_found = if find_4(
        game, host, controls, report, start_x, start_y, wants_sea, fonts,
    ) {
        let start_block = route_target(game);
        (
            game.path_search.far_start_column,
            game.path_search.far_start_row,
        ) = start_block;
        find_4(
            game, host, controls, report, target.0, target.1, wants_sea, fonts,
        );
        let target_block = route_target(game);
        let is_target_block_inside =
            target_block.0 < COARSE_GRID_COLUMNS as i16 && target_block.1 < COARSE_GRID_ROWS as i16;
        is_target_block_inside
            && head_across_blocks(
                game,
                host,
                controls,
                report,
                FarSearch {
                    start_block,
                    target_block,
                    target,
                    wants_sea,
                },
                is_shown,
                fonts,
            )
    } else {
        set_target(game, target);
        false
    };
    if is_shown {
        game.path_search.is_shown = true;
    }
    is_found
}

fn is_route_shown(game: &Game) -> bool {
    let path = &game.path_search;
    let is_mover_seen =
        game.header.is_whole_map_shown() || game.header.view_nation() == path.moving_nation;
    path.is_far_route_shown || (game.debug_flags & FAR_MOVES_DISPLAY != 0 && is_mover_seen)
}

fn route_target(game: &Game) -> Square {
    (game.path_search.target_column, game.path_search.target_row)
}

fn set_target(game: &mut Game, (column, row): Square) {
    game.path_search.target_column = column;
    game.path_search.target_row = row;
}

/// The blocks a far search runs between, the target square, and which grid it reads.
struct FarSearch {
    start_block: Block,
    target_block: Block,
    target: Square,
    wants_sea: i16,
}

/// Searches the blocks and sets the route's target to the square to head for; gives
/// whether the start's block was reached.
#[allow(clippy::too_many_arguments)]
fn head_across_blocks(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    search: FarSearch,
    is_shown: bool,
    fonts: PopupFonts,
) -> bool {
    let reach = search_from_the_target(game, &search);
    let heading = if reach.is_start_reached {
        nearest_step_square(game, &search, reach.last_depth_read)
    } else {
        None
    };
    set_target(game, heading.unwrap_or(search.target));
    if is_shown {
        show_route(game, host, controls, report, search.start_block, fonts);
    }
    reach.is_start_reached
}

/// What the breadth-first search from the target's block found.
struct Reach {
    is_start_reached: bool,
    /// The depth of the last block taken from the queue before the start's, which the
    /// choice of a step goes on to compare distances against.
    last_depth_read: Option<i16>,
}

/// Gives each block reached from the target's block along the joins its depth, the
/// target's being one, until the start's block comes off the queue or the queue runs dry.
fn search_from_the_target(game: &mut Game, search: &FarSearch) -> Reach {
    let path = &mut game.path_search;
    path.block_depths = [[UNREACHED; COARSE_GRID_ROWS]; COARSE_GRID_COLUMNS];
    path.queue_tail = 0;
    path.queue_head = 0;
    enqueue_block(game, search.target_block);
    game.path_search.queue_tail = 1;
    set_depth(game, search.target_block, TARGET_DEPTH);
    let mut last_depth_read = None;
    loop {
        let block = dequeue_block(game);
        if block == search.start_block {
            return Reach {
                is_start_reached: true,
                last_depth_read,
            };
        }
        let depth = depth_at(game, block);
        last_depth_read = Some(i16::from(depth));
        let joins = joins_at(game, search.wants_sea, block);
        for direction in joined_directions(joins) {
            let neighbour = step_block(game, block, direction);
            if depth_at(game, neighbour) == UNREACHED {
                set_depth(game, neighbour, depth.wrapping_add(1));
                enqueue_block(game, neighbour);
                let path = &mut game.path_search;
                path.queue_tail = path.queue_tail.wrapping_add(1) & QUEUE_MASK;
            }
        }
        let path = &game.path_search;
        if path.queue_tail == path.queue_head {
            return Reach {
                is_start_reached: false,
                last_depth_read,
            };
        }
    }
}

/// Puts a block at the queue's tail, its column and row held as bytes.
fn enqueue_block(game: &mut Game, (column, row): Block) {
    let path = &mut game.path_search;
    let tail = path.queue_tail as usize;
    path.queue_columns[tail] = column as u8;
    path.queue_rows[tail] = row as u8;
}

fn dequeue_block(game: &mut Game) -> Block {
    let path = &mut game.path_search;
    let head = path.queue_head as usize;
    let block = (
        i16::from(path.queue_columns[head]),
        i16::from(path.queue_rows[head]),
    );
    path.queue_head = path.queue_head.wrapping_add(1) & QUEUE_MASK;
    block
}

/// Of the start block's joined neighbours the search reached, the least deep, on a tie the
/// one whose centre is nearest the target; gives the square of its kind among the two by
/// two at its centre, or the centre's corner when it has none.
///
/// Until a neighbour is chosen, a tie of depths compares the distance with the depth the
/// search read last, as the original reuses one variable for both.
fn nearest_step_square(
    game: &Game,
    search: &FarSearch,
    last_depth_read: Option<i16>,
) -> Option<Square> {
    let mut nearest_depth = DEEPEST;
    let mut distance_to_beat = last_depth_read;
    let mut nearest = None;
    let joins = joins_at(game, search.wants_sea, search.start_block);
    for direction in joined_directions(joins) {
        let neighbour = step_block(game, search.start_block, direction);
        let depth = i16::from(depth_at(game, neighbour));
        if depth == i16::from(UNREACHED) || depth > nearest_depth {
            continue;
        }
        let (target_x, target_y) = search.target;
        let (centre_x, centre_y) = block_centre(neighbour);
        let distance = map_dist(target_x, target_y, centre_x, centre_y);
        if depth < nearest_depth || distance < known(distance_to_beat) {
            nearest_depth = depth;
            distance_to_beat = Some(distance);
            nearest = Some(direction);
        }
    }
    let (corner_x, corner_y) = block_centre(step_block(game, search.start_block, nearest?));
    let square = get_valid_square(game, corner_x, corner_y, search.wants_sea);
    Some(square.unwrap_or((corner_x, corner_y)))
}

fn known(distance_to_beat: Option<i16>) -> i16 {
    distance_to_beat.unwrap_or_else(|| {
        panic!(
            "{ROUTINE} compares a distance with a depth its search never read: the original \
             would take whatever its stack held"
        )
    })
}

fn joined_directions(joins: u8) -> impl Iterator<Item = usize> {
    (0..DIRECTION_COUNT).filter(move |&direction| joins & (1 << direction) != 0)
}

fn step_block(game: &Game, (column, row): Block, direction: usize) -> Block {
    let steps = &game.steps;
    (
        i16::from(steps.column_steps[direction]).wrapping_add(column),
        i16::from(steps.row_steps[direction]).wrapping_add(row),
    )
}

fn block_centre((column, row): Block) -> Square {
    (
        (column << BLOCK_SHIFT).wrapping_add(BLOCK_CENTRE_OFFSET),
        (row << BLOCK_SHIFT).wrapping_add(BLOCK_CENTRE_OFFSET),
    )
}

fn joins_at(game: &Game, wants_sea: i16, block: Block) -> u8 {
    let grid = if wants_sea != 0 {
        &game.coarse_sea
    } else {
        &game.coarse_land
    };
    grid_byte(grid, block, "joins")
}

fn depth_at(game: &Game, block: Block) -> u8 {
    grid_byte(&game.path_search.block_depths, block, "depths")
}

fn set_depth(game: &mut Game, block: Block, depth: u8) {
    let position = grid_position(block, "depths");
    game.path_search.block_depths.as_flattened_mut()[position] = depth;
}

/// A block's byte, read by its position in the grid as the original's indexing does: a row
/// past either end is the next or the last column's.
fn grid_byte(grid: &CoarseGrid, block: Block, grid_name: &str) -> u8 {
    grid.as_flattened()[grid_position(block, grid_name)]
}

fn grid_position((column, row): Block, grid_name: &str) -> usize {
    let position = i32::from(column) * COARSE_GRID_ROWS as i32 + i32::from(row);
    let byte_count = (COARSE_GRID_COLUMNS * COARSE_GRID_ROWS) as i32;
    assert!(
        (0..byte_count).contains(&position),
        "{ROUTINE} reaches block ({column}, {row}) at byte {position} of the grid of {grid_name} \
         of {byte_count}"
    );
    position as usize
}
