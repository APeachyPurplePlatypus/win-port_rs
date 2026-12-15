//! The short-range route: which way a unit steps from a square toward a target close by.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::{map_dist, on_map};
use crate::map_planes::{
    continent_at, feature_get, is_anything, is_city, is_colony, is_hostile, lost_city_at, map_get,
    terrain_at, OCEAN, ROAD_FEATURE, SEA_LANE, SETTLEMENT_FEATURE,
};
use crate::map_redraw::draw_map;
use crate::map_searches::top_unit_in_square;
use crate::nation::is_played_by_a_person;
use crate::path_search::NEAR_WINDOW_SIDE;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::terrain::{TerrainFacts, MOVEMENT_OFFSET};
use crate::unit_type::{UnitType, MOVES_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "close_move";

const DIRECTION_COUNT: usize = 8;
/// How many squares the window reaches from the target on each side.
const WINDOW_REACH: i16 = 8;
const FIRST_SHIP: i16 = 13;
/// The kind of unit a search over land is made for.
const LAND_SEARCHER: i16 = 1;
/// The moving nation of a search that ignores who holds the squares.
const ANY_NATION: i16 = -1;
const LAST_SHIP: i16 = 18;
/// The first kind of unit the route keeps off the rumours of lost cities.
const FIRST_RUMOUR_SHY_KIND: i16 = 0x13;
const MOST_MOVES_OF_A_SLOW_KIND: u8 = 3;
/// How many squares the search takes off its queue at most.
const MOST_SQUARES_TAKEN: i16 = 0xe1;
const QUEUE_MASK: i16 = 0xff;
const TARGET_COST: u8 = 1;
const NO_DIRECTION: i16 = -1;
/// The cost and the distance a step must beat to be the first one chosen.
const NOTHING_CHEAPER: i16 = 0x63;
const HOSTILE_SQUARE_COST: i16 = 8;
const EASY_STEP_COST: i16 = 1;
const SLOW_STEP_COST: i16 = 3;
const TERRAIN_STEP_FACTOR: i16 = 3;
const RIVER: u8 = 0x40;
const OPEN_SEA_REGION: u8 = 1;
/// The debugging display that shows the short-range routes.
const CLOSE_MOVES_DISPLAY: i16 = 0x10;

/// A square of the map, by column and row.
type Square = (i16, i16);

/// The original's `close_move`: the direction in which to step from (`x`, `y`) toward the
/// route search's target, or -1. The cost of each square within eight of the target is
/// worked out outward from the target, unless the target and (`x`, `y`) were costed last
/// time; the result is the cost of (`x`, `y`), or `limit` when it was not reached. Under
/// the limit, the neighbour that makes (`x`, `y`) cheapest is chosen, ties going to the one
/// nearer the target. With none chosen, the target goes back to the one last costed.
#[allow(clippy::too_many_arguments)]
pub fn close_move(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    limit: i16,
    fonts: PopupFonts,
) -> i16 {
    let is_shown = is_route_shown(game);
    let search = Search::of(game, (x, y));
    game.path_search.result = 0;
    if !is_start_costed(game, &search) {
        cost_the_window(game, host, controls, report, &search, limit, fonts);
    }
    let direction = if game.path_search.result < limit {
        cheapest_step(game, host, controls, report, &search, fonts)
    } else {
        NO_DIRECTION
    };
    if direction < 0 {
        let path = &mut game.path_search;
        path.target_column = path.near_target_column;
        path.target_row = path.near_target_row;
    }
    if is_shown {
        show_route(game, host, controls, report, (x, y), fonts);
    }
    direction
}

/// The original's `move_dist`: what a route from (`start_x`, `start_y`) to (`x`, `y`)
/// costs, searched by [`close_move`] for a ship when `is_by_sea` is not nought and for a
/// land unit otherwise, ignoring who holds the squares. The same square costs nought; a
/// target eight or more squares away on either axis, or one not reached under `limit`, -1.
#[allow(clippy::too_many_arguments)]
pub fn move_dist(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    (start_x, start_y): Square,
    (x, y): Square,
    is_by_sea: i16,
    limit: i16,
    fonts: PopupFonts,
) -> i16 {
    let column_distance = start_x.wrapping_sub(x).wrapping_abs();
    let row_distance = start_y.wrapping_sub(y).wrapping_abs();
    if column_distance == 0 && row_distance == 0 {
        return 0;
    }
    if column_distance >= WINDOW_REACH || row_distance >= WINDOW_REACH {
        return NO_DIRECTION;
    }
    let path = &mut game.path_search;
    path.unit_type = if is_by_sea != 0 {
        FIRST_SHIP
    } else {
        LAND_SEARCHER
    };
    (path.target_column, path.target_row) = (x, y);
    let moving_nation = path.moving_nation;
    path.moving_nation = ANY_NATION;
    let direction = close_move(game, host, controls, report, start_x, start_y, limit, fonts);
    game.path_search.moving_nation = moving_nation;
    if direction < 0 {
        return direction;
    }
    game.path_search.result
}

fn is_route_shown(game: &Game) -> bool {
    let path = &game.path_search;
    let is_mover_seen =
        game.header.is_whole_map_shown() || game.header.view_nation() == path.moving_nation;
    path.is_shown || (game.debug_flags & CLOSE_MOVES_DISPLAY != 0 && is_mover_seen)
}

/// What one call searches: the target it was given, the square stepped from, and the kind
/// of unit stepping.
struct Search {
    target: Square,
    start: Square,
    is_ship: bool,
    is_slow: bool,
}

impl Search {
    fn of(game: &Game, start: Square) -> Search {
        let path = &game.path_search;
        let moves_position = field_position::<UnitType>(path.unit_type, MOVES_OFFSET);
        let moves = table_byte(&game.unit_types, moves_position, ROUTINE);
        Search {
            target: (path.target_column, path.target_row),
            start,
            is_ship: (FIRST_SHIP..=LAST_SHIP).contains(&path.unit_type),
            is_slow: moves <= MOST_MOVES_OF_A_SLOW_KIND,
        }
    }

    /// Where a square's cost is kept among the window's, column by column. A square outside
    /// the window lands elsewhere in the grid, as in the original, or stops with a message
    /// when it would land outside it.
    fn cost_position(&self, (column, row): Square) -> usize {
        let first_column = self.target.0.wrapping_sub(WINDOW_REACH);
        let first_row = self.target.1.wrapping_sub(WINDOW_REACH);
        let position = i32::from(column.wrapping_sub(first_column)) * NEAR_WINDOW_SIDE as i32
            + i32::from(row.wrapping_sub(first_row));
        usize::try_from(position)
            .ok()
            .filter(|&position| position < NEAR_WINDOW_SIDE * NEAR_WINDOW_SIDE)
            .unwrap_or_else(|| {
                panic!("{ROUTINE} reads the cost of square ({column}, {row}), outside its grid")
            })
    }
}

fn cost_of(game: &Game, search: &Search, square: Square) -> i16 {
    i16::from(game.path_search.near_costs[search.cost_position(square)])
}

fn is_start_costed(game: &Game, search: &Search) -> bool {
    let path = &game.path_search;
    let is_same_target = (path.near_target_column, path.near_target_row) == search.target;
    is_same_target && cost_of(game, search, search.start) != 0
}

fn cost_the_window(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    search: &Search,
    limit: i16,
    fonts: PopupFonts,
) {
    let path = &mut game.path_search;
    (path.near_target_column, path.near_target_row) = search.target;
    path.near_costs.fill(0);
    path.queue_head = 0;
    path.queue_tail = 0;
    queue_square(game, search.target);
    game.path_search.near_costs[search.cost_position(search.target)] = TARGET_COST;
    game.path_search.result = limit;
    loop {
        visit_next_square(game, host, controls, report, search, fonts);
        let path = &game.path_search;
        if path.queue_head == path.queue_tail || path.queue_head >= MOST_SQUARES_TAKEN {
            break;
        }
    }
}

fn queue_square(game: &mut Game, (column, row): Square) {
    let path = &mut game.path_search;
    let tail = path.queue_tail as usize;
    path.queue_columns[tail] = column as u8;
    path.queue_rows[tail] = row as u8;
    path.queue_tail = path.queue_tail.wrapping_add(1) & QUEUE_MASK;
}

fn take_next_square(game: &mut Game) -> Square {
    let path = &mut game.path_search;
    let head = path.queue_head as usize;
    let square = (
        i16::from(path.queue_columns[head]),
        i16::from(path.queue_rows[head]),
    );
    path.queue_head = path.queue_head.wrapping_add(1);
    square
}

/// Costs the neighbours of the next square in the queue that are cheaper to reach through
/// it, and queues them. Reaching the start square, records its cost instead.
fn visit_next_square(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    search: &Search,
    fonts: PopupFonts,
) {
    let square = take_next_square(game);
    let cost_here = cost_of(game, search, square);
    if cost_here > game.path_search.result {
        return;
    }
    if square == search.start {
        game.path_search.result = cost_here;
        return;
    }
    let from = StepFrom::at(game, square);
    for direction in 0..DIRECTION_COUNT {
        let neighbour = neighbour_of(game, square, direction);
        let Some(terrain) = enterable_terrain(game, search, neighbour) else {
            continue;
        };
        let mut cost = cost_here;
        let moving_nation = game.path_search.moving_nation;
        if moving_nation >= 0 {
            let Some((extra_cost, owner)) = entry_by_nation(game, neighbour) else {
                continue;
            };
            cost += extra_cost;
            let is_held_by_mover_as_computer = owner == moving_nation
                && !is_played_by_a_person(&game.nation_texts, owner, ROUTINE);
            if is_held_by_mover_as_computer && is_city(game, neighbour.0, neighbour.1) < 0 {
                top_unit_in_square(
                    game,
                    host,
                    controls,
                    report,
                    neighbour.0,
                    neighbour.1,
                    fonts,
                );
            }
        }
        let is_every_step_flat = game.path_search.is_every_step_flat;
        cost += step_cost(game, search, &from, neighbour, terrain, is_every_step_flat);
        let cost_before = cost_of(game, search, neighbour);
        if cost_before == 0 || cost_before > cost {
            game.path_search.near_costs[search.cost_position(neighbour)] = cost as u8;
            queue_square(game, neighbour);
        }
    }
}

/// The neighbour of `square` toward which the step from it is cheapest, ties going to the
/// one nearer the target, or -1 when no neighbour is cheaper than `square` itself.
fn cheapest_step(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    search: &Search,
    fonts: PopupFonts,
) -> i16 {
    let mut best_cost = NOTHING_CHEAPER;
    let mut best_distance = NOTHING_CHEAPER;
    let mut best_direction = NO_DIRECTION;
    let from = StepFrom::at(game, search.start);
    let cost_here = cost_of(game, search, search.start);
    for direction in 0..DIRECTION_COUNT {
        let neighbour = neighbour_of(game, search.start, direction);
        let Some(terrain) = enterable_terrain(game, search, neighbour) else {
            continue;
        };
        let mut cost = cost_of(game, search, neighbour);
        if game.path_search.moving_nation >= 0 {
            let Some((extra_cost, _)) = entry_by_nation(game, neighbour) else {
                continue;
            };
            cost += extra_cost;
        }
        if cost == 0 || cost >= cost_here {
            continue;
        }
        cost += step_cost(game, search, &from, neighbour, terrain, false);
        if cost > best_cost {
            continue;
        }
        top_unit_in_square(
            game,
            host,
            controls,
            report,
            neighbour.0,
            neighbour.1,
            fonts,
        );
        let distance = map_dist(search.target.0, search.target.1, neighbour.0, neighbour.1);
        // BUG(1995) B15: the tie-break compares the best cost with itself, so every step as
        // cheap as the best is weighed by its distance.
        if cost < best_cost || distance < best_distance {
            best_cost = cost;
            best_direction = direction as i16;
            best_distance = distance;
        }
    }
    best_direction
}

fn neighbour_of(game: &Game, (column, row): Square, direction: usize) -> Square {
    let steps = &game.steps;
    (
        i16::from(steps.column_steps[direction]).wrapping_add(column),
        i16::from(steps.row_steps[direction]).wrapping_add(row),
    )
}

/// The terrain of a square the unit may step onto: inside the window and on the map, of
/// the unit's element, ships keeping to the open sea, unless it holds a European colony
/// that is the target or the start; and, for some kinds, without rumours of a lost city.
fn enterable_terrain(game: &Game, search: &Search, square: Square) -> Option<i16> {
    let (column, row) = square;
    let is_in_window = column.wrapping_sub(search.target.0).wrapping_abs() < WINDOW_REACH
        && row.wrapping_sub(search.target.1).wrapping_abs() < WINDOW_REACH;
    if !is_in_window || !on_map(game.map_size, column, row) {
        return None;
    }
    let terrain = terrain_at(game, column, row);
    let is_water = terrain == i16::from(OCEAN) || terrain == i16::from(SEA_LANE);
    let is_of_element = is_water == search.is_ship
        && (!search.is_ship || continent_at(game, column, row) == OPEN_SEA_REGION);
    let path = &game.path_search;
    let is_end_of_route =
        square == search.start || square == (path.near_target_column, path.near_target_row);
    let is_colony_at_end = is_colony(game, column, row) >= 0 && is_end_of_route;
    if !is_of_element && !is_colony_at_end {
        return None;
    }
    if path.unit_type >= FIRST_RUMOUR_SHY_KIND && lost_city_at(game, column, row) {
        return None;
    }
    Some(terrain)
}

/// What a square held by others costs the moving nation to enter, and who holds it: closed
/// when another nation's settlement or units stand on it, dearer for a person and closed to
/// the computer when a hostile power improved it.
fn entry_by_nation(game: &Game, (column, row): Square) -> Option<(i16, i16)> {
    let moving_nation = game.path_search.moving_nation;
    let owner = is_anything(game, column, row);
    if owner >= 0 && owner != moving_nation {
        return None;
    }
    if is_hostile(game, column, row, moving_nation) < 0 {
        return Some((0, owner));
    }
    if is_played_by_a_person(&game.nation_texts, moving_nation, ROUTINE) {
        Some((HOSTILE_SQUARE_COST, owner))
    } else {
        None
    }
}

/// The square a step starts from, with what makes steps from it easy.
struct StepFrom {
    square: Square,
    is_on_road: bool,
    is_on_river: bool,
}

impl StepFrom {
    fn at(game: &Game, square: Square) -> StepFrom {
        StepFrom {
            square,
            is_on_road: is_road(game, square),
            is_on_river: map_get(game, square.0, square.1) & RIVER != 0,
        }
    }
}

fn is_road(game: &Game, (column, row): Square) -> bool {
    feature_get(game, column, row) & (SETTLEMENT_FEATURE | ROAD_FEATURE) != 0
}

/// What a step costs: little from road to road, or along a river in a straight line, or
/// for every step when steps are flat; more for a slow kind; otherwise three times the
/// terrain's movement cost.
fn step_cost(
    game: &Game,
    search: &Search,
    from: &StepFrom,
    to: Square,
    terrain: i16,
    is_every_step_flat: bool,
) -> i16 {
    let (column, row) = to;
    let is_along_road = from.is_on_road && is_road(game, to);
    let is_straight = from.square.0 == column || from.square.1 == row;
    let is_along_river = from.is_on_river && map_get(game, column, row) & RIVER != 0 && is_straight;
    if is_along_road || is_every_step_flat || is_along_river {
        return EASY_STEP_COST;
    }
    if search.is_slow {
        return SLOW_STEP_COST;
    }
    let movement_position = field_position::<TerrainFacts>(terrain, MOVEMENT_OFFSET);
    let movement = table_byte(&game.terrain_facts, movement_position, ROUTINE);
    i16::from(movement).wrapping_mul(TERRAIN_STEP_FACTOR)
}

pub(crate) fn show_route(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    (column, row): Square,
    fonts: PopupFonts,
) {
    game.view.center_column = column;
    game.view.center_row = row;
    draw_map(game, host, controls, report, true, fonts);
    // BUG(1995) B125: the zoom keys are read from a local the original never sets; no key
    // is taken, so the map is drawn once more and the zoom is left alone.
    draw_map(game, host, controls, report, true, fonts);
}
