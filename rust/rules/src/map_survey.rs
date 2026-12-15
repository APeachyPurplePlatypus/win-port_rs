//! What the computer players' plans need to know of a map once it is made: which blocks of
//! the coarse grids a unit can travel between, and how large each body of land is and how
//! much of it is fit to farm.

use std::ops::RangeInclusive;

use crate::close_route::move_dist;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::{on_map, CoarseGrid, COARSE_GRID_COLUMNS, COARSE_GRID_ROWS};
use crate::map_planes::{get_valid_square_2, land_region_at, terrain_at};
use crate::opening_pages::build_check;
use crate::popup_text::PopupFonts;
use crate::regions::REGION_COUNT;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "compute_moves";

type Square = (i16, i16);

const LAND: i16 = 0;
const SEA: i16 = 1;

/// A block of the coarse grid is four squares by four.
const BLOCK_SIDE: i16 = 4;
/// The squares searched in a block are the two by two from here.
const BLOCK_CENTRE_OFFSET: i16 = 1;
/// A block is joined to its neighbours to the north, north-east, east and south-east. Each
/// join also marks the way back, so the other four directions are covered too.
const DIRECTIONS_JOINED: usize = 4;
const HALF_TURN: usize = 4;
const DIRECTION_MASK: usize = 7;

/// How far `move_dist` looks for a route between two blocks.
const ROUTE_LIMIT: i16 = 9;
/// The costs of a route that joins two blocks.
const JOINING_ROUTE_COSTS: RangeInclusive<i16> = 1..=7;

/// `build_check` is not to end the opening's pages because the player sent them away.
const DISMISSAL_IGNORED: i16 = 0;

/// Kinds of terrain below this are open land and forest.
const FIRST_KIND_NOT_FARMLAND: i16 = 24;
const KIND_WITHIN_BAND_MASK: i16 = 7;
/// Plains, prairie, grassland and savannah, and the forests that grow on them.
const FARMLAND_KINDS_IN_BAND: RangeInclusive<i16> = 2..=5;

/// The original's `compute_moves`: fills the coarse grids of land and of sea, marking in
/// each block's byte the directions in which a unit can reach the neighbouring block of the
/// same body of land or water by a short route; then counts the squares of each body of
/// land and those fit to farm. Steps cost the same everywhere while the grids are filled.
/// The opening's pages are turned, if one is due, after each column of blocks and each row
/// of squares.
///
/// Panics when a route would start from a square no search has taken yet: the original
/// would take one from whatever its stack held.
pub fn compute_moves(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    game.path_search.is_every_step_flat = true;
    let mut last_taken = SquaresTaken::default();
    game.coarse_land = joined_blocks(game, host, controls, report, LAND, &mut last_taken, fonts);
    game.coarse_sea = joined_blocks(game, host, controls, report, SEA, &mut last_taken, fonts);
    game.path_search.is_every_step_flat = false;
    count_regions(game, host, controls);
}

/// The squares the last searches took, of a block and of a neighbour. A search that names a
/// body of water but takes no square leaves them as they were, so they are kept from block
/// to block and from the land grid to the sea grid.
#[derive(Default)]
struct SquaresTaken {
    block: Option<Square>,
    neighbour: Option<Square>,
}

impl SquaresTaken {
    fn route_ends(&self) -> (Square, Square) {
        // BUG(1995) B126: a route starts or ends on a square left by an earlier search.
        let taken = |square: Option<Square>, which: &str| {
            square.unwrap_or_else(|| {
                panic!("{ROUTINE} routes from a {which} square that no search has taken yet")
            })
        };
        (
            taken(self.block, "block's"),
            taken(self.neighbour, "neighbour's"),
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn joined_blocks(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    wants_sea: i16,
    last_taken: &mut SquaresTaken,
    fonts: PopupFonts,
) -> CoarseGrid {
    let mut grid = [[0; COARSE_GRID_ROWS]; COARSE_GRID_COLUMNS];
    for column in 0..COARSE_GRID_COLUMNS {
        for row in 0..COARSE_GRID_ROWS {
            let block = Block {
                column,
                row,
                wants_sea,
            };
            let joins = block.joins(game, host, controls, report, last_taken, fonts);
            mark_joins(game, &mut grid, (column, row), &joins);
        }
        build_check(game, host, controls, DISMISSAL_IGNORED);
    }
    grid
}

/// A block of a coarse grid, and whether it is the grid of sea blocks.
struct Block {
    column: usize,
    row: usize,
    wants_sea: i16,
}

impl Block {
    fn corner(&self) -> Square {
        (
            (self.column as i16 * BLOCK_SIDE).wrapping_add(BLOCK_CENTRE_OFFSET),
            (self.row as i16 * BLOCK_SIDE).wrapping_add(BLOCK_CENTRE_OFFSET),
        )
    }

    /// Which of the directions joined lead, by a short route, to a neighbouring block whose
    /// search names the same body of land or water as this block's.
    fn joins(
        &self,
        game: &mut Game,
        host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
        controls: &mut Controls,
        report: &mut ReportWindowParts,
        last_taken: &mut SquaresTaken,
        fonts: PopupFonts,
    ) -> [bool; DIRECTIONS_JOINED] {
        let mut joins = [false; DIRECTIONS_JOINED];
        let (x, y) = self.corner();
        let search = get_valid_square_2(game, x, y, self.wants_sea);
        last_taken.block = search.square.or(last_taken.block);
        if search.region < 0 {
            return joins;
        }
        for (direction, is_joined) in joins.iter_mut().enumerate() {
            let (neighbour_x, neighbour_y) = neighbour_corner(game, (x, y), direction);
            if !on_map(game.map_size, neighbour_x, neighbour_y) {
                continue;
            }
            let neighbour_search =
                get_valid_square_2(game, neighbour_x, neighbour_y, self.wants_sea);
            last_taken.neighbour = neighbour_search.square.or(last_taken.neighbour);
            if neighbour_search.region != search.region {
                continue;
            }
            let (start, end) = last_taken.route_ends();
            let cost = move_dist(
                game,
                host,
                controls,
                report,
                start,
                end,
                self.wants_sea,
                ROUTE_LIMIT,
                fonts,
            );
            *is_joined = JOINING_ROUTE_COSTS.contains(&cost);
        }
        joins
    }
}

fn neighbour_corner(game: &Game, (x, y): Square, direction: usize) -> Square {
    let (column_step, row_step) = step_of(game, direction);
    (
        (column_step * BLOCK_SIDE).wrapping_add(x),
        (row_step * BLOCK_SIDE).wrapping_add(y),
    )
}

fn step_of(game: &Game, direction: usize) -> (i16, i16) {
    let steps = &game.steps;
    (
        i16::from(steps.column_steps[direction]),
        i16::from(steps.row_steps[direction]),
    )
}

/// Marks each join in the block's byte, and the way back in the neighbouring block's byte
/// when that block is inside the grid.
fn mark_joins(
    game: &Game,
    grid: &mut CoarseGrid,
    (column, row): (usize, usize),
    joins: &[bool; DIRECTIONS_JOINED],
) {
    for (direction, _) in joins.iter().enumerate().filter(|(_, &is_joined)| is_joined) {
        grid[column][row] |= 1 << direction;
        let (column_step, row_step) = step_of(game, direction);
        let neighbour_column = (column as i16).wrapping_add(column_step);
        let neighbour_row = (row as i16).wrapping_add(row_step);
        let is_inside_grid = (0..COARSE_GRID_COLUMNS as i16).contains(&neighbour_column)
            && (0..COARSE_GRID_ROWS as i16).contains(&neighbour_row);
        if is_inside_grid {
            let way_back = (direction + HALF_TURN) & DIRECTION_MASK;
            grid[neighbour_column as usize][neighbour_row as usize] |= 1 << way_back;
        }
    }
}

/// Counts the squares of each body of land and those fit to farm, a row at a time from the
/// top, each row from its last column back. The rows run one past the map's last.
fn count_regions(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + TickClock + Resources),
    controls: &Controls,
) {
    game.regions.sizes = [0; REGION_COUNT];
    game.regions.farmland = [0; REGION_COUNT];
    let map_size = game.map_size;
    for y in 0..=map_size.height {
        for x in (0..map_size.width).rev() {
            count_square(game, x, y);
        }
        build_check(game, host, controls, DISMISSAL_IGNORED);
    }
}

fn count_square(game: &mut Game, x: i16, y: i16) {
    if !on_map(game.map_size, x, y) {
        return;
    }
    let terrain = terrain_at(game, x, y);
    let Ok(region) = usize::try_from(land_region_at(game, x, y)) else {
        return;
    };
    let regions = &mut game.regions;
    if is_farmland(terrain) {
        regions.farmland[region] = regions.farmland[region].wrapping_add(1);
    }
    regions.sizes[region] = regions.sizes[region].wrapping_add(1);
}

fn is_farmland(terrain: i16) -> bool {
    terrain < FIRST_KIND_NOT_FARMLAND
        && FARMLAND_KINDS_IN_BAND.contains(&(terrain & KIND_WITHIN_BAND_MASK))
}
