//! Building a whole new world: its land, climate, hills and forests, the seas around it, and
//! the square each European power starts from.

use crate::arithmetic::{max_int_1020_a887, min_int_1020_a8ad};
use crate::control_chain::Controls;
use crate::directions::water_access;
use crate::game::Game;
use crate::map::{on_map, MapSize};
use crate::map_making::{do_rivers, elevate, ocean, BrushBounds, CLIMATE, LAND_MASS, LAND_SPREAD};
use crate::map_planes::{
    feature_set, map_loc, terrain_at, terrain_is_ocean, ARCTIC, FIRST_FOREST, OCEAN, SEA_LANE,
};
use crate::nation::{START_COLUMN_OFFSET, START_ROW_OFFSET};
use crate::opening_pages::{build_check, OpeningHost};
use crate::plane_buffer::{buffer_draw_box, buffer_fill, buffer_get, buffer_put, buffer_rect_fill};
use crate::random::rand_range;
use crate::region_numbering::map_find_continents;
use crate::resources::resource_at;

const ROUTINE: &str = "build_map";
/// What the map's steps give [`build_check`]: the player cannot send the pages away.
const PAGES_GO_ON: i16 = 0;
const SCENERY_SEED_HIGHEST: i16 = 0x7fff;

/// The world option for how warm the world is.
const TEMPERATURE: usize = 2;

const TUNDRA: u8 = 0;
const DESERT: u8 = 1;
const PLAINS: u8 = 2;
const PRAIRIE: u8 = 3;
const GRASSLAND: u8 = 4;
const SAVANNAH: u8 = 5;
const MARSH: u8 = 6;
const SWAMP: u8 = 7;
/// While the map is built, open land is raised to its forest by this many, or to a second
/// band of forest by twice this many, folded back onto the first at the end.
const SECOND_FOREST_BAND: u8 = 2 * FIRST_FOREST;
const OPEN_LAND_MASK: u8 = 7;
const TERRAIN_KIND_MASK: u8 = 0x1f;
const RELIEF_AND_RIVER_MASK: u8 = 0xe0;
const HILLS: u8 = 0x20;
const MOUNTAINS: u8 = 0x80;

/// The feature bit given to the ocean that runs from the map's west edge to the first land.
const OCEAN_WEST_OF_THE_LAND: i16 = 0x20;
const DEPLETED: i16 = 0x04;
const NO_RESOURCE: i16 = -1;

/// The brush starts this many columns in from the west and stops this many from the east,
/// and keeps this many rows off the pole that is left as open sea.
const BRUSH_WEST_EDGE: i16 = 3;
const BRUSH_EAST_MARGIN: i16 = 6;
const BRUSH_KEEPS_OFF_THE_OPEN_POLE: i16 = 5;
const BRUSH_STOPS_SHORT_OF_THE_OTHER_POLE: i16 = 6;
/// Squares of land raised for each step of the land mass and of the land's spread.
const LAND_PER_OPTION_STEP: i16 = 8 * 40;
/// The game keeps sixteen regions of land; strokes of islands fill the ones a world's land
/// leaves free but one.
const REGION_SLOTS: i16 = 0x10;

/// The feature plane, which counted the strokes on each square, later says which land is
/// sure to be forest.
const STROKES_FOR_LAND: u8 = 1;
const STROKES_FOR_HILLS: u8 = 2;
const SURE_FOREST: u8 = 1;
const NOT_SURE_FOREST: u8 = 2;

/// The latitude jitters by a roll of up to this many rows.
const LATITUDE_JITTER: i16 = 0x10;
const LATITUDE_SHIFT: i16 = 8;
const ROWS_PER_LATITUDE_BAND: u32 = 2;
/// The land of each band from the equator outwards; past the last, tundra.
const LAND_OF_EACH_BAND: [u8; 6] = [SAVANNAH, GRASSLAND, DESERT, PRAIRIE, PLAINS, PLAINS];

const MOUNTAIN_COST: i16 = 3;
const RARE_LAND_COST: i16 = 2;
/// The climate step's largest slice of the budget, less two for each step of the climate.
const LARGEST_SPEND: i16 = 7;

const SCATTER_POINTS: i16 = 0x320;
const STEP_DIRECTIONS: i16 = 9;

const ARCTIC_SQUARES_PER_POLE: i16 = 0x28;
const POLE_ROWS_OF_OPEN_SEA: i16 = 4;
/// The open sea is kept this many columns off the coast.
const SEA_OFF_THE_COAST: i16 = 3;
/// The squares around a colony, which the fish of the ocean must be within to be kept.
const RING_SQUARES: usize = 20;
/// A loaded map gets hills and mountains on these squares.
const RAISED_SQUARES_OF_A_LOADED_MAP: [(i16, i16); 2] = [(0x15, 1), (0x2b, 0x44)];
/// On a loaded map, the ocean west of the land is marked to this many columns off the east
/// edge; on a new one, to half the map.
const LOADED_MAP_WEST_OCEAN_MARGIN: i16 = 0x10;

const START_SLOTS: usize = 4;
const EMPTY_SLOT: i8 = -1;
/// On a new map the player's power starts in one of the two middle slots.
const PLAYERS_FIRST_SLOT: i16 = 1;
const PLAYERS_LAST_SLOT: i16 = 2;
const MAP_FIFTHS: i16 = 5;
/// The column a start is pulled back from by one: the east column of a map of the usual
/// width, where a start lands when its row has no sea lane.
const PULLED_BACK_COLUMN: i16 = 0x39;

/// The original's `build_map`: makes the map of a new game, then finishes it, as it does
/// for a map that was `loaded`: frames it, numbers its regions, marks its western ocean and
/// its fish out of reach, and deals each European power its starting square.
pub fn build_map(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls, loaded: i16) {
    game.scenery_seed = rand_range(&mut game.random, 1, SCENERY_SEED_HIGHEST);
    let is_loaded = loaded != 0;
    if !is_loaded {
        make_a_new_world(game, host, controls);
    }
    frame_the_map(game);
    fold_the_forests(game, host, controls);
    map_find_continents(game, host, controls);
    buffer_fill(&mut game.map.features, 0);
    buffer_fill(&mut game.map.sites, 0);
    mark_the_ocean_west_of_the_land(game, host, controls, is_loaded);
    deplete_the_fish_out_of_reach(game, host, controls);
    if is_loaded {
        for (x, y) in RAISED_SQUARES_OF_A_LOADED_MAP {
            *map_loc(game, x, y) |= HILLS | MOUNTAINS;
        }
    }
    let slots = deal_the_starting_slots(game, host, controls, is_loaded);
    place_the_starts(game, slots);
}

fn make_a_new_world(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    let is_the_north_open_sea = raise_the_land(game, host, controls);
    raise_islands(game, host, controls);
    fill_the_corner_gaps(game);
    build_check(game, host, controls, PAGES_GO_ON);
    give_each_square_its_latitude(game, host, controls);
    sweep_the_climate(game, host, controls);
    scatter_hills_and_mountains(game);
    build_check(game, host, controls, PAGES_GO_ON);
    grow_the_forests(game, host, controls);
    do_rivers(game, host, controls);
    close_in_the_edges(game, is_the_north_open_sea);
    lay_the_sea_lane(game, host, controls);
    open_the_sea_off_the_coast(game, host, controls);
    open_the_sea_west_of_the_lane(game, host, controls);
    thin_the_pole_rows(game);
    build_check(game, host, controls, PAGES_GO_ON);
}

/// Strokes of land until the world has as much as its options ask for. A coin decides
/// which pole is left as open sea, and the answer says whether it was the north.
fn raise_the_land(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) -> bool {
    let size = game.map_size;
    game.land_count = 0;
    buffer_fill(&mut game.map.terrain, OCEAN);
    buffer_fill(&mut game.map.features, 0);
    let mut bounds = BrushBounds {
        west: BRUSH_WEST_EDGE as i8,
        east: size.width.wrapping_sub(BRUSH_EAST_MARGIN) as i8,
        north: 0,
        south: size.height as i8,
    };
    let is_the_north_open_sea = rand_range(&mut game.random, 0, 1) != 0;
    if is_the_north_open_sea {
        bounds.north = BRUSH_KEEPS_OFF_THE_OPEN_POLE as i8;
    } else {
        bounds.south = size
            .height
            .wrapping_sub(BRUSH_STOPS_SHORT_OF_THE_OTHER_POLE) as i8;
    }
    game.brush_bounds = bounds;
    loop {
        elevate(game, host, controls, 0);
        let option_steps = game.world_options[LAND_MASS]
            .wrapping_add(game.world_options[LAND_SPREAD])
            .wrapping_add(1);
        if option_steps.wrapping_mul(LAND_PER_OPTION_STEP) <= game.land_count {
            return is_the_north_open_sea;
        }
    }
}

fn raise_islands(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    map_find_continents(game, host, controls);
    let regions_in_use = game.regions.sizes[..REGION_SLOTS as usize]
        .iter()
        .filter(|size| **size != 0)
        .count() as i16;
    let mut islands = REGION_SLOTS - (regions_in_use + 1);
    if islands <= 0 {
        return;
    }
    if game.world_options[LAND_SPREAD] > 0 {
        islands = islands.wrapping_sub(rand_range(&mut game.random, 0, islands));
    }
    for _ in 0..islands {
        elevate(game, host, controls, 1);
    }
}

/// Raises the rest of each block of two squares by two whose raised squares meet only at
/// a corner, and looks again from the square before, a row up, so that the filling spreads.
fn fill_the_corner_gaps(game: &mut Game) {
    let size = game.map_size;
    let mut y: i16 = 1;
    while y < size.height.wrapping_sub(1) {
        let mut x: i16 = 1;
        while x < size.width.wrapping_sub(1) {
            if meets_only_at_a_corner(&game.map.features, size, x, y) {
                for (east, south) in [(1, 0), (0, 1), (1, 1)] {
                    let (column, row) = (x.wrapping_add(east), y.wrapping_add(south));
                    buffer_put(&mut game.map.features, size, column, row, STROKES_FOR_LAND);
                }
                x -= 1;
                if y != 0 {
                    y -= 1;
                }
            }
            x = x.wrapping_add(1);
        }
        y = y.wrapping_add(1);
    }
}

fn meets_only_at_a_corner(features: &[u8], size: MapSize, x: i16, y: i16) -> bool {
    let is_raised = |east: i16, south: i16| {
        buffer_get(features, size, x.wrapping_add(east), y.wrapping_add(south)) != 0
    };
    let (here, east, south, south_east) = (
        is_raised(0, 0),
        is_raised(1, 0),
        is_raised(0, 1),
        is_raised(1, 1),
    );
    (here && south_east && !east && !south) || (east && south && !here && !south_east)
}

fn give_each_square_its_latitude(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
) {
    let size = game.map_size;
    for y in 0..size.height {
        for x in 0..size.width {
            let strokes = buffer_get(&game.map.features, size, x, y);
            let land = land_of_the_latitude(game, y);
            let terrain = match strokes {
                0 => OCEAN,
                STROKES_FOR_LAND => land,
                STROKES_FOR_HILLS => land | HILLS,
                _ => land | HILLS | MOUNTAINS,
            };
            buffer_put(&mut game.map.terrain, size, x, y, terrain);
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

fn land_of_the_latitude(game: &mut Game, y: i16) -> u8 {
    let equator = (game.map_size.height >> 1).wrapping_add(LATITUDE_SHIFT);
    let mut jittered_row = || {
        let jitter = rand_range(&mut game.random, 1, LATITUDE_JITTER);
        equator.wrapping_sub(jitter.wrapping_add(y))
    };
    // The original's absolute value spells its argument out again in each arm, so the row
    // is rolled twice: the first roll decides the sign, the second gives the distance.
    let is_north_of_the_equator = jittered_row() > 0;
    let second_roll = jittered_row();
    let rows_from_the_equator = if is_north_of_the_equator {
        second_roll
    } else {
        second_roll.wrapping_neg()
    };
    let warmth_shift = 1i16
        .wrapping_sub(game.world_options[TEMPERATURE])
        .wrapping_mul(2);
    let shifted = max_int_1020_a887(0, rows_from_the_equator.wrapping_add(warmth_shift));
    let band = shifted >> ROWS_PER_LATITUDE_BAND;
    LAND_OF_EACH_BAND
        .get(band as usize)
        .copied()
        .unwrap_or(TUNDRA)
}

/// Each row is swept east and then west with a budget of moisture that the sea fills and
/// the land spends, wetting or drying the land as it goes, so that climates run in bands.
fn sweep_the_climate(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    let height = game.map_size.height;
    for y in 0..height {
        let rows_from_the_equator = (height >> 1).wrapping_sub(y).wrapping_abs();
        let climate_steps = game.world_options[CLIMATE] << 2;
        let eastward_most = (height >> 2)
            .wrapping_sub(rows_from_the_equator)
            .wrapping_abs()
            .wrapping_add(climate_steps);
        let budget = rand_range(&mut game.random, 0, eastward_most);
        sweep_a_row_eastward(game, y, budget, eastward_most);
        let westward_most = (rows_from_the_equator >> 1).wrapping_add(game.world_options[CLIMATE]);
        sweep_a_row_westward(game, y, westward_most);
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

fn sweep_a_row_eastward(game: &mut Game, y: i16, mut budget: i16, most: i16) {
    let size = game.map_size;
    for x in 0..size.width {
        let mut terrain = buffer_get(&game.map.terrain, size, x, y);
        let mut land = terrain & TERRAIN_KIND_MASK;
        if terrain == OCEAN {
            if most > budget {
                budget = budget.wrapping_add(1);
            }
        } else {
            if terrain & MOUNTAINS != 0 {
                budget = budget.wrapping_sub(MOUNTAIN_COST);
            } else if terrain & HILLS != 0 {
                terrain &= !HILLS;
            } else if budget < 0 {
                land = drier_land(game, x, y, land, &mut budget);
            } else if budget > 0 {
                land = wetter_land_eastward(game, land, &mut budget);
            }
            budget = spend_the_budget(game, budget);
        }
        let swept = (terrain & RELIEF_AND_RIVER_MASK) | land;
        buffer_put(&mut game.map.terrain, size, x, y, swept);
    }
}

fn sweep_a_row_westward(game: &mut Game, y: i16, most: i16) {
    let size = game.map_size;
    let mut budget: i16 = 0;
    for x in (0..size.width).rev() {
        let mut terrain = buffer_get(&game.map.terrain, size, x, y);
        let mut land = terrain & TERRAIN_KIND_MASK;
        if land == OCEAN {
            if most > budget {
                budget = budget.wrapping_add(1);
            }
        } else {
            if terrain & MOUNTAINS != 0 {
                budget = budget.wrapping_sub(MOUNTAIN_COST);
            } else if terrain & HILLS != 0 {
                terrain &= !HILLS;
            } else if budget > 0 {
                land = wetter_land_westward(game, land, &mut budget);
            }
            budget = spend_the_budget(game, budget);
        }
        let swept = (terrain & RELIEF_AND_RIVER_MASK) | land;
        buffer_put(&mut game.map.terrain, size, x, y, swept);
    }
}

fn drier_land(game: &mut Game, x: i16, y: i16, land: u8, budget: &mut i16) -> u8 {
    match land {
        GRASSLAND => PRAIRIE,
        PRAIRIE => {
            if rand_range(&mut game.random, 0, budget.wrapping_abs()) != 0 {
                DESERT
            } else {
                *budget = budget.wrapping_sub(1);
                PLAINS
            }
        }
        PLAINS => TUNDRA,
        TUNDRA => {
            let size = game.map_size;
            buffer_put(&mut game.map.features, size, x, y, NOT_SURE_FOREST);
            TUNDRA
        }
        _ => land,
    }
}

fn wetter_land_eastward(game: &mut Game, land: u8, budget: &mut i16) -> u8 {
    match land {
        SAVANNAH | GRASSLAND => {
            *budget = budget.wrapping_sub(RARE_LAND_COST);
            let is_rare = rand_range(&mut game.random, 0, 3) == 0;
            match (is_rare, land) {
                (false, _) => land,
                (true, SAVANNAH) => SWAMP,
                (true, _) => MARSH,
            }
        }
        PRAIRIE => GRASSLAND,
        PLAINS => PRAIRIE,
        TUNDRA => PLAINS,
        _ => land,
    }
}

fn wetter_land_westward(game: &mut Game, land: u8, budget: &mut i16) -> u8 {
    match land {
        SAVANNAH => {
            *budget = budget.wrapping_sub(RARE_LAND_COST);
            SWAMP
        }
        GRASSLAND => {
            *budget = budget.wrapping_sub(RARE_LAND_COST);
            if rand_range(&mut game.random, 0, 1) == 0 {
                MARSH
            } else {
                GRASSLAND
            }
        }
        PRAIRIE => GRASSLAND,
        DESERT => PRAIRIE,
        PLAINS => PRAIRIE,
        TUNDRA => PLAINS,
        _ => land,
    }
}

fn spend_the_budget(game: &mut Game, budget: i16) -> i16 {
    if budget > 0 {
        let largest = LARGEST_SPEND.wrapping_sub(game.world_options[CLIMATE].wrapping_mul(2));
        budget.wrapping_sub(rand_range(&mut game.random, 1, largest))
    } else if budget < 0 {
        budget.wrapping_add(1)
    } else {
        budget
    }
}

/// The chances, one in one more than each, that a point grows hills and then mountains.
#[derive(Clone, Copy)]
struct ReliefChances {
    hills: i16,
    mountains: i16,
}

const NO_RELIEF: ReliefChances = ReliefChances {
    hills: 0,
    mountains: 0,
};

/// Points dropped at random, every other one a step from the last, raise hills and
/// mountains and move the land among its neighbouring kinds, so that the map looks drawn by
/// hand.
fn scatter_hills_and_mountains(game: &mut Game) {
    let size = game.map_size;
    let (mut x, mut y) = (0i16, 0i16);
    // BUG(1995) B95: a hill or a mountain keeps the chances of the point before it.
    let mut chances = NO_RELIEF;
    // BUG(1995) B94: the count of points is read past the world options, where it is nought.
    for point in 0..SCATTER_POINTS {
        (x, y) = if point % 2 != 0 {
            let direction = rand_range(&mut game.random, 0, STEP_DIRECTIONS - 1) as usize;
            game.steps.neighbour(x, y, direction)
        } else {
            (
                rand_range(&mut game.random, 1, size.width.wrapping_sub(2)),
                rand_range(&mut game.random, 1, size.height.wrapping_sub(2)),
            )
        };
        let mut terrain = buffer_get(&game.map.terrain, size, x, y);
        let mut land = terrain & TERRAIN_KIND_MASK;
        if terrain & MOUNTAINS != 0 {
            if ocean(game, x, y) != 0 {
                terrain &= !(HILLS | MOUNTAINS);
            }
        } else if terrain & HILLS != 0 {
            terrain |= MOUNTAINS;
            buffer_put(&mut game.map.features, size, x, y, SURE_FOREST);
        } else {
            (land, chances) = move_the_land(game, x, y, land);
        }
        if chances.hills != 0 && rand_range(&mut game.random, 0, chances.hills) == 0 {
            terrain |= HILLS;
            if chances.mountains != 0 && rand_range(&mut game.random, 0, chances.mountains) == 0 {
                terrain |= MOUNTAINS;
            }
        }
        let scattered = (terrain & RELIEF_AND_RIVER_MASK) | land;
        buffer_put(&mut game.map.terrain, size, x, y, scattered);
    }
}

/// The land a scattered point leaves on flat land, and its chances of hills and mountains.
/// Some kinds also decide here whether the square is sure to be forest.
fn move_the_land(game: &mut Game, x: i16, y: i16, land: u8) -> (u8, ReliefChances) {
    let either = |is_heads: bool, heads: u8, tails: u8| if is_heads { heads } else { tails };
    let (moved, chances, forest) = match land {
        TUNDRA => (either(is_heads(game), PLAINS, TUNDRA), chances(1, 0), None),
        DESERT => (either(is_heads(game), PRAIRIE, DESERT), chances(1, 1), None),
        PLAINS | PRAIRIE => {
            let is_drier = land == PRAIRIE && rand_range(&mut game.random, 0, 2) == 0;
            let moved = either(is_drier, PLAINS, land);
            (
                moved,
                chances(2, 2),
                is_heads(game).then_some(NOT_SURE_FOREST),
            )
        }
        GRASSLAND => {
            let moved = either(is_heads(game), MARSH, GRASSLAND);
            (moved, chances(3, 1), is_heads(game).then_some(SURE_FOREST))
        }
        SAVANNAH => {
            let moved = either(is_heads(game), SWAMP, SAVANNAH);
            (moved, chances(3, 2), is_heads(game).then_some(SURE_FOREST))
        }
        MARSH => {
            let moved = either(is_heads(game), GRASSLAND, MARSH);
            (
                moved,
                chances(5, 3),
                is_heads(game).then_some(NOT_SURE_FOREST),
            )
        }
        SWAMP => {
            let moved = either(is_heads(game), SWAMP, SAVANNAH);
            (
                moved,
                chances(5, 3),
                (!is_heads(game)).then_some(NOT_SURE_FOREST),
            )
        }
        _ => (land, NO_RELIEF, None),
    };
    if let Some(forest) = forest {
        let size = game.map_size;
        buffer_put(&mut game.map.features, size, x, y, forest);
    }
    (moved, chances)
}

fn chances(hills: i16, mountains: i16) -> ReliefChances {
    ReliefChances { hills, mountains }
}

fn is_heads(game: &mut Game) -> bool {
    rand_range(&mut game.random, 0, 1) == 0
}

fn grow_the_forests(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    let size = game.map_size;
    for y in 0..size.height {
        build_check(game, host, controls, PAGES_GO_ON);
        for x in 0..size.width {
            let terrain = buffer_get(&game.map.terrain, size, x, y);
            if terrain == OCEAN {
                continue;
            }
            let growth = if buffer_get(&game.map.features, size, x, y) == SURE_FOREST {
                if rand_range(&mut game.random, 0, 8) == 0 {
                    FIRST_FOREST
                } else {
                    SECOND_FOREST_BAND
                }
            } else if !water_access(game, x, y) {
                0
            } else if rand_range(&mut game.random, 0, 1) == 0 {
                FIRST_FOREST
            } else if rand_range(&mut game.random, 0, 4) != 0 {
                SECOND_FOREST_BAND
            } else {
                0
            };
            buffer_put(
                &mut game.map.terrain,
                size,
                x,
                y,
                terrain.wrapping_add(growth),
            );
        }
    }
}

/// Opens the sea at one pole and around the map, and scatters ice on the rows inside it.
fn close_in_the_edges(game: &mut Game, is_the_north_open_sea: bool) {
    let size = game.map_size;
    let first_open_row = if is_the_north_open_sea {
        0
    } else {
        size.height.wrapping_sub(POLE_ROWS_OF_OPEN_SEA)
    };
    let terrain = &mut game.map.terrain;
    let width = size.width as u16;
    buffer_rect_fill(
        terrain,
        size,
        0,
        first_open_row,
        width,
        POLE_ROWS_OF_OPEN_SEA,
        OCEAN,
    );
    let (box_columns, box_rows) = (size.width.wrapping_sub(3), size.height.wrapping_sub(1));
    buffer_draw_box(terrain, size, 2, 0, box_columns, box_rows, OCEAN);
    for _ in 0..ARCTIC_SQUARES_PER_POLE {
        for row in [1, size.height.wrapping_sub(2)] {
            let column = rand_range(&mut game.random, 1, size.width).wrapping_sub(1);
            buffer_put(&mut game.map.terrain, size, column, row, ARCTIC);
        }
    }
}

/// The open sea from the east edge, as far as half the map, becomes the sea lane.
fn lay_the_sea_lane(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    let size = game.map_size;
    for y in 1..size.height.wrapping_sub(1) {
        let mut x = size.width.wrapping_sub(1);
        while x >= size.width >> 1 && terrain_is_ocean(game, x, y) {
            let terrain = buffer_get(&game.map.terrain, size, x, y);
            let lane = (terrain & RELIEF_AND_RIVER_MASK).wrapping_add(SEA_LANE);
            buffer_put(&mut game.map.terrain, size, x, y, lane);
            x = x.wrapping_sub(1);
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

/// Turns the sea lane back to plain ocean a few columns east of each row's easternmost land,
/// on that row and the three either side of it.
fn open_the_sea_off_the_coast(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    let size = game.map_size;
    let last_open_column = size.width.wrapping_sub(2);
    for y in 1..size.height.wrapping_sub(1) {
        let easternmost_land = (1..size.width)
            .rev()
            .find(|x| !terrain_is_ocean(game, *x, y));
        if let Some(land_column) = easternmost_land {
            let mut x = min_int_1020_a8ad(
                land_column.wrapping_add(SEA_OFF_THE_COAST),
                last_open_column,
            );
            for row in y.wrapping_sub(SEA_OFF_THE_COAST)..=y.wrapping_add(SEA_OFF_THE_COAST) {
                if !on_map(size, x, row) {
                    continue;
                }
                while !terrain_is_ocean(game, x, row) && last_open_column > x {
                    x = x.wrapping_add(1);
                }
                if terrain_is_ocean(game, x, row) {
                    open_the_sea(game, x, row);
                }
            }
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

fn open_the_sea_west_of_the_lane(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
) {
    let size = game.map_size;
    for y in 1..size.height.wrapping_sub(1) {
        let mut is_in_the_lane = true;
        for x in (1..size.width).rev() {
            if is_in_the_lane {
                let kind = buffer_get(&game.map.terrain, size, x, y) & TERRAIN_KIND_MASK;
                is_in_the_lane = kind == SEA_LANE;
            } else if terrain_is_ocean(game, x, y) {
                open_the_sea(game, x, y);
            }
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

fn open_the_sea(game: &mut Game, x: i16, y: i16) {
    let size = game.map_size;
    let terrain = buffer_get(&game.map.terrain, size, x, y);
    let open_sea = (terrain & RELIEF_AND_RIVER_MASK) | OCEAN;
    buffer_put(&mut game.map.terrain, size, x, y, open_sea);
}

/// The land on the row inside each pole's edge row becomes ice; on the next, ice or tundra
/// at random; on the third, tundra one time in two.
fn thin_the_pole_rows(game: &mut Game) {
    let size = game.map_size;
    let height = size.height;
    for rows in [
        [
            height.wrapping_sub(2),
            height.wrapping_sub(3),
            height.wrapping_sub(4),
        ],
        [1, 2, 3],
    ] {
        let [ice_row, mixed_row, tundra_row] = rows;
        for x in 0..size.width {
            if !terrain_is_ocean(game, x, ice_row) {
                buffer_put(&mut game.map.terrain, size, x, ice_row, ARCTIC);
            }
            if !terrain_is_ocean(game, x, mixed_row) {
                // BUG(1995) B96: terrain_at gives a kind, whose relief and river bits are clear.
                let relief = terrain_at(game, x, mixed_row) as u8 & RELIEF_AND_RIVER_MASK;
                let is_ice = rand_range(&mut game.random, 0, 1) != 0;
                let land = if is_ice { ARCTIC } else { TUNDRA };
                buffer_put(&mut game.map.terrain, size, x, mixed_row, land | relief);
            }
            if rand_range(&mut game.random, 0, 1) != 0 && !terrain_is_ocean(game, x, tundra_row) {
                // BUG(1995) B96
                let relief = terrain_at(game, x, tundra_row) as u8 & RELIEF_AND_RIVER_MASK;
                buffer_put(&mut game.map.terrain, size, x, tundra_row, TUNDRA | relief);
            }
        }
    }
}

fn frame_the_map(game: &mut Game) {
    let size = game.map_size;
    let terrain = &mut game.map.terrain;
    let (last_column, last_row) = (size.width.wrapping_sub(1), size.height.wrapping_sub(1));
    buffer_draw_box(terrain, size, 0, 0, last_column, last_row, SEA_LANE);
    let inner_columns = size.width.wrapping_sub(2);
    buffer_draw_box(terrain, size, 1, 0, inner_columns, last_row, SEA_LANE);
    let width = size.width as u16;
    buffer_rect_fill(terrain, size, 0, 0, width, 1, ARCTIC);
    buffer_rect_fill(terrain, size, 0, last_row, width, 1, ARCTIC);
}

/// Hills lose their forest; the second band of forest becomes the first.
fn fold_the_forests(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    let size = game.map_size;
    for x in 0..size.width {
        for y in 0..size.height {
            let terrain = buffer_get(&game.map.terrain, size, x, y);
            let kind = terrain & TERRAIN_KIND_MASK;
            if kind >= ARCTIC {
                continue;
            }
            let folded = if terrain & HILLS != 0 {
                (kind & OPEN_LAND_MASK) | (terrain & RELIEF_AND_RIVER_MASK)
            } else if kind >= SECOND_FOREST_BAND {
                terrain
                    .wrapping_sub(SECOND_FOREST_BAND)
                    .wrapping_add(FIRST_FOREST)
            } else {
                continue;
            };
            buffer_put(&mut game.map.terrain, size, x, y, folded);
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

fn mark_the_ocean_west_of_the_land(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
    is_loaded: bool,
) {
    let size = game.map_size;
    let end_column = if is_loaded {
        size.width.wrapping_sub(LOADED_MAP_WEST_OCEAN_MARGIN)
    } else {
        size.width >> 1
    };
    for y in 1..size.height.wrapping_sub(1) {
        for x in 1..end_column {
            if !terrain_is_ocean(game, x, y) {
                break;
            }
            feature_set(game, x, y, OCEAN_WEST_OF_THE_LAND, true);
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

/// Fish that no colony could reach, with no land around them, are marked depleted.
fn deplete_the_fish_out_of_reach(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
) {
    let size = game.map_size;
    for y in 0..size.height {
        for x in 0..size.width {
            let has_fish = terrain_is_ocean(game, x, y) && resource_at(game, x, y) != NO_RESOURCE;
            if has_fish && !has_land_around(game, x, y) {
                feature_set(game, x, y, DEPLETED, true);
            }
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

fn has_land_around(game: &Game, x: i16, y: i16) -> bool {
    let steps = &game.steps;
    (0..RING_SQUARES).any(|square| {
        let column = i16::from(steps.field_column_steps[square]).wrapping_add(x);
        let row = i16::from(steps.field_row_steps[square]).wrapping_add(y);
        on_map(game.map_size, column, row) && !terrain_is_ocean(game, column, row)
    })
}

/// Deals the four European powers into four slots, the player's first.
fn deal_the_starting_slots(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
    is_loaded: bool,
) -> [i8; START_SLOTS] {
    let mut slots = [EMPTY_SLOT; START_SLOTS];
    let player = game.header.player_nation();
    for turn in 0..START_SLOTS as i16 {
        let nation = player.wrapping_add(turn) % START_SLOTS as i16;
        let may_take_any_slot = turn != 0 || is_loaded;
        loop {
            let slot = if may_take_any_slot {
                rand_range(&mut game.random, 0, START_SLOTS as i16 - 1)
            } else {
                rand_range(&mut game.random, PLAYERS_FIRST_SLOT, PLAYERS_LAST_SLOT)
            };
            let slot = &mut slots[slot as usize];
            if *slot < 0 {
                *slot = nation as i8;
                break;
            }
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
    slots
}

/// Each slot's power starts on its own fifth of the map's rows, at the westernmost square of
/// the sea lane that runs in from the east edge.
fn place_the_starts(game: &mut Game, slots: [i8; START_SLOTS]) {
    let size = game.map_size;
    for (slot, nation) in (1i16..).zip(slots) {
        let y = (size.height / MAP_FIFTHS).wrapping_mul(slot);
        let mut x = size.width.wrapping_sub(2);
        while x > 2 && terrain_at(game, x, y) == i16::from(SEA_LANE) {
            x -= 1;
        }
        x += 1;
        if x == PULLED_BACK_COLUMN {
            x -= 1;
        }
        let record = usize::try_from(nation)
            .ok()
            .and_then(|nation| game.nations.get_mut(nation))
            .unwrap_or_else(|| panic!("{ROUTINE} places a start for nation {nation}"));
        record.0[START_COLUMN_OFFSET] = x as u8;
        record.0[START_ROW_OFFSET] = y as u8;
    }
}
