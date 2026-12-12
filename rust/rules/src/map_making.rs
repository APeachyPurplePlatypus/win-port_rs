//! Making a new map: the steps that shape land and water before the game starts.

use crate::control_chain::Controls;
use crate::directions::SIDE_COUNT;
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::{terrain_is_ocean, FIRST_FOREST, OCEAN};
use crate::opening_pages::{build_check, OpeningHost};
use crate::plane_buffer::{buffer_fill, buffer_get, buffer_put};
use crate::random::{rand_range, RandomGenerator};

/// What the map's steps give [`build_check`]: the player cannot send the pages away.
const PAGES_GO_ON: i16 = 0;
const MARKED: u8 = 1;

const NORTH: i16 = 0;
const NORTH_EAST: i16 = 1;
/// Sides and corners.
const DIRECTION_KINDS: i16 = 2;
const DIRECTIONS_OF_A_KIND: i16 = 4;

/// A brush marks at least this many squares more than the one its walk's length is drawn
/// from.
const FEWEST_EXTRA_MARKS: i16 = 2;
const ISLAND_MOST_MARKS: i16 = 0x10;
const BLOB_MOST_MARKS: i16 = 0x40;
const BLOB2_MOST_MARKS: i16 = 0x30;
/// Where `blob2` splashes around a square, in the order it draws for them.
const SPLASH_CORNERS: [(i16, i16); 4] = [(1, 1), (-1, 1), (1, -1), (-1, -1)];
/// Each corner is splashed one time in this many.
const SPLASH_CHANCE: i16 = 4;

pub const WORLD_OPTION_COUNT: usize = 4;
/// The world option for how much land there is.
pub(crate) const LAND_MASS: usize = 0;
/// The world option for how far the land spreads: from this choice on, land is raised with
/// the brush that splashes.
pub(crate) const LAND_SPREAD: usize = 1;
const SPLASHING_LAND_SPREAD: i16 = 2;
/// The world option for how wet the land is.
pub(crate) const CLIMATE: usize = 3;

const MOST_RIVER_TRIES: i16 = 0x200;
/// Rivers a world gets whatever its options.
const RIVERS_FOR_ANY_WORLD: i16 = 16;
/// Rivers a world gets for each step of its land mass and of its climate.
const RIVERS_PER_OPTION_STEP: i16 = 8;
const SHORTEST_RIVER: i16 = 3;
const RIVER_DIRECTIONS: i16 = 4;
const COMPASS_POINTS: i16 = 8;
const QUARTER_TURN_RIGHT: i16 = 2;
const QUARTER_TURN_LEFT: i16 = 6;
const ROLL_HIGHEST: i16 = 99;
/// A roll below this keeps a river going straight on.
const STRAIGHT_ON_BELOW: i16 = 60;
/// A roll above this turns a river the other way from the one it turns next.
const TURN_THE_OTHER_WAY_ABOVE: i16 = 95;
/// A roll for a major river above this makes one.
const MAJOR_RIVER_ABOVE: i16 = 6;
const MAJOR_RIVER_LEAST_CHANCE_SIDES: i16 = 12;
const MAJOR_RIVER_LEAST_LENGTH: i16 = 3;
/// The squares around a river's source that may grow wetter: the ring around a colony.
const SOURCE_RING_SQUARES: usize = 20;
const TERRAIN_KIND_MASK: u8 = 0x1f;
/// Kinds from this one on do not grow wetter.
const FIRST_KIND_THAT_STAYS: u8 = 0x10;
/// Each kind that grows wetter becomes the kind this many on: open land its forest, a
/// forest its wetter forest.
const WETTER_KIND_STEP: u8 = FIRST_FOREST;
const HIGH_GROUND: u8 = 0x20;
const RIVER: u8 = 0x40;
const MAJOR_RIVER: u8 = 0x80;

/// A stroke starts in a column from 8 to the map's width less 9, and a row from 4 to its
/// height less 5.
const STROKE_WEST_MARGIN: i16 = 7;
const STROKE_COLUMNS_LEFT_OUT: i16 = 0x10;
const STROKE_NORTH_MARGIN: i16 = 3;
const STROKE_ROWS_LEFT_OUT: i16 = 8;
const STROKE_ROLL_SIDES: i16 = 10;
/// A roll of this or more paints the island a second time, and of one more a third.
const SECOND_ISLAND_ROLL: i16 = 7;
const THIRD_ISLAND_ROLL: i16 = 8;

const WATER_WAS_MADE: i16 = 1;
const NOTHING_CHANGED: i16 = 0;

/// The original's `ocean`: makes a square inside the map's border water and says that it
/// did, unless one of the four squares at its corners is water already. New water so
/// never meets old water only at a corner.
pub fn ocean(game: &mut Game, x: i16, y: i16) -> i16 {
    if !on_map(game.map_size, x, y) {
        return NOTHING_CHANGED;
    }
    let west = x.wrapping_sub(1);
    let east = x.wrapping_add(1);
    let north = y.wrapping_sub(1);
    let south = y.wrapping_add(1);
    let corners = [(west, north), (west, south), (east, north), (east, south)];
    let terrain = &mut game.map.terrain;
    for (corner_x, corner_y) in corners {
        if buffer_get(terrain, game.map_size, corner_x, corner_y) == OCEAN {
            return NOTHING_CHANGED;
        }
    }
    buffer_put(terrain, game.map_size, x, y, OCEAN);
    WATER_WAS_MADE
}

/// The original's `bloop`: marks a square of the sites plane, and the squares east and
/// south of it where the map goes on that far, an L of three; a square in the first column
/// or row, or past the map, is left unmarked. The opening's pages then turn as they are due.
pub fn bloop(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls, x: i16, y: i16) {
    let size = game.map_size;
    let is_on_the_map = x != 0 && y != 0 && size.width > x && size.height > y;
    if is_on_the_map {
        let sites = &mut game.map.sites;
        buffer_put(sites, size, x, y, MARKED);
        if size.width.wrapping_sub(1) > x {
            buffer_put(sites, size, x.wrapping_add(1), y, MARKED);
        }
        if size.height.wrapping_sub(1) > y {
            buffer_put(sites, size, x, y.wrapping_add(1), MARKED);
        }
    }
    build_check(game, host, controls, PAGES_GO_ON);
}

/// The rectangle the map's brushes walk inside; a brush stops on reaching one of its edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BrushBounds {
    pub west: i8,
    pub east: i8,
    pub north: i8,
    pub south: i8,
}

impl BrushBounds {
    fn holds(&self, x: i16, y: i16) -> bool {
        i16::from(self.west) < x
            && i16::from(self.east) > x
            && i16::from(self.north) < y
            && i16::from(self.south) > y
    }
}

/// The directions a brush steps in: the four sides of a square, or its four corners.
#[derive(Clone, Copy)]
enum Steps {
    ToSides,
    ToCorners,
}

impl Steps {
    /// One of the four directions, at random. The compass alternates sides and corners,
    /// starting with the north side.
    fn random_direction(self, random: &mut RandomGenerator) -> usize {
        let first_direction = match self {
            Steps::ToSides => NORTH,
            Steps::ToCorners => NORTH_EAST,
        };
        let choice = rand_range(random, 1, DIRECTIONS_OF_A_KIND) - 1;
        (choice * DIRECTION_KINDS + first_direction) as usize
    }
}

/// Walks at random from a square, marking each square it stands on, for between 3 and
/// `most_marks + 2` squares, stopping early on reaching the brush bounds; then the
/// opening's pages turn as they are due.
fn walk_the_brush<H: OpeningHost>(
    game: &mut Game,
    host: &mut H,
    controls: &Controls,
    start: (i16, i16),
    most_marks: i16,
    steps: Steps,
    mut mark_square: impl FnMut(&mut Game, &mut H, &Controls, i16, i16),
) {
    let mark_count = rand_range(&mut game.random, 1, most_marks).wrapping_add(FEWEST_EXTRA_MARKS);
    let (mut x, mut y) = start;
    for _ in 0..mark_count {
        if !game.brush_bounds.holds(x, y) {
            break;
        }
        mark_square(game, host, controls, x, y);
        let direction = steps.random_direction(&mut game.random);
        (x, y) = game.steps.neighbour(x, y, direction);
    }
    build_check(game, host, controls, PAGES_GO_ON);
}

/// The original's `island`: marks single squares of the sites plane along a short walk to
/// the sides.
pub fn island(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls, x: i16, y: i16) {
    walk_the_brush(
        game,
        host,
        controls,
        (x, y),
        ISLAND_MOST_MARKS,
        Steps::ToSides,
        mark_one_square,
    );
}

fn mark_one_square<H: OpeningHost>(game: &mut Game, _: &mut H, _: &Controls, x: i16, y: i16) {
    buffer_put(&mut game.map.sites, game.map_size, x, y, MARKED);
}

/// The original's `blob`: a [`bloop`] at each square of a long walk to the corners.
pub fn blob(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls, x: i16, y: i16) {
    walk_the_brush(
        game,
        host,
        controls,
        (x, y),
        BLOB_MOST_MARKS,
        Steps::ToCorners,
        bloop,
    );
}

/// The original's `blob2`: a [`bloop`] at each square of a walk to the corners, and at each
/// of the square's corners one time in four.
pub fn blob2(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls, x: i16, y: i16) {
    walk_the_brush(
        game,
        host,
        controls,
        (x, y),
        BLOB2_MOST_MARKS,
        Steps::ToCorners,
        bloop_with_splashes,
    );
}

fn bloop_with_splashes<H: OpeningHost>(
    game: &mut Game,
    host: &mut H,
    controls: &Controls,
    x: i16,
    y: i16,
) {
    bloop(game, host, controls, x, y);
    for (column_step, row_step) in SPLASH_CORNERS {
        if rand_range(&mut game.random, 1, SPLASH_CHANCE) == 1 {
            bloop(
                game,
                host,
                controls,
                x.wrapping_add(column_step),
                y.wrapping_add(row_step),
            );
        }
    }
}

/// A river as it was traced across the map.
struct River {
    source: (i16, i16),
    length: i16,
    /// The river's last square before the water or older river it joined, if it joined one.
    mouth: Option<(i16, i16)>,
    /// The byte, from before the river was traced, of the square it stopped at.
    stopped_on: u8,
}

impl River {
    fn is_kept(&self) -> bool {
        let reached_something = self.mouth.is_some() || self.stopped_on & RIVER != 0;
        reached_something && self.length >= SHORTEST_RIVER
    }
}

/// The original's `do_rivers`: traces rivers across the land until the world has as many as
/// its land mass and climate call for, or the tries run out. A river that is too short or
/// joins nothing is taken back; one that is kept may be major near its mouth, and makes the
/// land around its source wetter.
pub fn do_rivers(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls) {
    let mut rivers_kept: i16 = 0;
    let mut tries: i16 = 0;
    loop {
        copy_the_terrain_into_the_sites(game);
        tries += 1;
        let river = trace_a_river(game);
        if river.is_kept() {
            rivers_kept += 1;
            if let Some(mouth) = river.mouth {
                perhaps_make_a_major_river(game, mouth);
            }
            make_the_land_around_the_source_wetter(game, river.source);
        } else {
            copy_the_sites_into_the_terrain(game);
        }
        build_check(game, host, controls, PAGES_GO_ON);
        if tries >= MOST_RIVER_TRIES || rivers_wanted(&game.world_options) <= rivers_kept {
            return;
        }
    }
}

fn rivers_wanted(world_options: &[i16; WORLD_OPTION_COUNT]) -> i16 {
    let option_steps = world_options[LAND_MASS].wrapping_add(world_options[CLIMATE]);
    option_steps
        .wrapping_mul(RIVERS_PER_OPTION_STEP)
        .wrapping_add(RIVERS_FOR_ANY_WORLD)
}

/// The sites plane holds the terrain as it was before a river is traced, so that the river
/// can be taken back.
fn copy_the_terrain_into_the_sites(game: &mut Game) {
    let byte_count = plane_bytes_in_use(game);
    let planes = &mut game.map;
    planes.sites[..byte_count].copy_from_slice(&planes.terrain[..byte_count]);
}

fn copy_the_sites_into_the_terrain(game: &mut Game) {
    let byte_count = plane_bytes_in_use(game);
    let planes = &mut game.map;
    planes.terrain[..byte_count].copy_from_slice(&planes.sites[..byte_count]);
}

/// The original copies as many bytes as the low 16 bits of the map's byte count say.
fn plane_bytes_in_use(game: &Game) -> usize {
    let byte_count = usize::from(game.map_bytes as u16);
    let smallest_plane = game.map.terrain.len().min(game.map.sites.len());
    assert!(
        byte_count <= smallest_plane,
        "do_rivers copies {byte_count} bytes of a map plane that holds {smallest_plane}"
    );
    byte_count
}

fn trace_a_river(game: &mut Game) -> River {
    let (source, mut byte) = pick_a_source(game);
    let mut direction = rand_range(&mut game.random, 0, RIVER_DIRECTIONS - 1) * QUARTER_TURN_RIGHT;
    let mut turns_right_next = rand_range(&mut game.random, 0, 1) != 0;
    let (mut x, mut y) = source;
    let mut length: i16 = 0;
    loop {
        buffer_put(&mut game.map.terrain, game.map_size, x, y, byte | RIVER);
        length = length.wrapping_add(1);
        let mouth = join_a_neighbour(game, x, y);
        direction = next_direction(&mut game.random, direction, &mut turns_right_next);
        (x, y) = game.steps.neighbour(x, y, direction as usize);
        byte = buffer_get(&game.map.sites, game.map_size, x, y);
        let goes_on = mouth.is_none()
            && on_map(game.map_size, x, y)
            && byte & RIVER == 0
            && byte & HIGH_GROUND == 0;
        if !goes_on {
            return River {
                source,
                length,
                mouth,
                stopped_on: byte,
            };
        }
    }
}

/// A square of land off the high ground, at random, and its byte.
fn pick_a_source(game: &mut Game) -> ((i16, i16), u8) {
    let size = game.map_size;
    loop {
        let x = rand_range(&mut game.random, 1, size.width.wrapping_sub(2));
        let y = rand_range(&mut game.random, 1, size.height.wrapping_sub(2));
        let byte = buffer_get(&game.map.sites, size, x, y);
        if byte & HIGH_GROUND == 0 && !terrain_is_ocean(game, x, y) {
            return ((x, y), byte);
        }
    }
}

/// Where a side of the square meets water or a river from before this one, marks that
/// square as river too, and gives the square as the river's mouth.
fn join_a_neighbour(game: &mut Game, x: i16, y: i16) -> Option<(i16, i16)> {
    let size = game.map_size;
    for side in 0..SIDE_COUNT {
        let (side_x, side_y) = side_neighbour(game, x, y, side);
        let is_joined = terrain_is_ocean(game, side_x, side_y)
            || buffer_get(&game.map.sites, size, side_x, side_y) & RIVER != 0;
        if is_joined {
            let terrain = &mut game.map.terrain;
            let byte = buffer_get(terrain, size, side_x, side_y);
            buffer_put(terrain, size, side_x, side_y, byte | RIVER);
            return Some((x, y));
        }
    }
    None
}

fn side_neighbour(game: &Game, x: i16, y: i16, side: usize) -> (i16, i16) {
    let steps = &game.steps;
    (
        i16::from(steps.side_column_steps[side]).wrapping_add(x),
        i16::from(steps.side_row_steps[side]).wrapping_add(y),
    )
}

/// Straight on, or a quarter turn the way the river turns next. The way flips after each
/// turn, and on a high roll before one.
fn next_direction(
    random: &mut RandomGenerator,
    direction: i16,
    turns_right_next: &mut bool,
) -> i16 {
    let roll = rand_range(random, 0, ROLL_HIGHEST);
    if roll < STRAIGHT_ON_BELOW {
        return direction;
    }
    if roll > TURN_THE_OTHER_WAY_ABOVE {
        *turns_right_next = !*turns_right_next;
    }
    let quarter_turn = if *turns_right_next {
        QUARTER_TURN_RIGHT
    } else {
        QUARTER_TURN_LEFT
    };
    *turns_right_next = !*turns_right_next;
    (direction + quarter_turn) % COMPASS_POINTS
}

/// Sometimes, the more often the wetter the climate, makes the river major for some squares
/// back from its mouth.
fn perhaps_make_a_major_river(game: &mut Game, mouth: (i16, i16)) {
    let climate_steps = game.world_options[CLIMATE].wrapping_mul(2);
    let chance_sides = climate_steps.wrapping_add(MAJOR_RIVER_LEAST_CHANCE_SIDES);
    if rand_range(&mut game.random, 1, chance_sides) <= MAJOR_RIVER_ABOVE {
        return;
    }
    let longest = climate_steps.wrapping_add(MAJOR_RIVER_LEAST_LENGTH);
    let mut squares_left = rand_range(&mut game.random, 1, longest);
    let size = game.map_size;
    let (mut x, mut y) = mouth;
    loop {
        let byte = buffer_get(&game.map.terrain, size, x, y);
        buffer_put(&mut game.map.terrain, size, x, y, byte | MAJOR_RIVER);
        squares_left = squares_left.wrapping_sub(1);
        if squares_left <= 0 {
            return;
        }
        let Some(next_square) = next_square_upstream(game, x, y) else {
            return;
        };
        (x, y) = next_square;
    }
}

/// The first square at a side that is river but not yet major.
fn next_square_upstream(game: &Game, x: i16, y: i16) -> Option<(i16, i16)> {
    (0..SIDE_COUNT)
        .map(|side| side_neighbour(game, x, y, side))
        .find(|&(side_x, side_y)| {
            let byte = buffer_get(&game.map.terrain, game.map_size, side_x, side_y);
            byte & RIVER != 0 && byte & MAJOR_RIVER == 0
        })
}

/// Each open or forest square around the source becomes its wetter kind on a coin flip.
fn make_the_land_around_the_source_wetter(game: &mut Game, source: (i16, i16)) {
    let size = game.map_size;
    for ring_square in 0..SOURCE_RING_SQUARES {
        let x = i16::from(game.steps.field_column_steps[ring_square]).wrapping_add(source.0);
        let y = i16::from(game.steps.field_row_steps[ring_square]).wrapping_add(source.1);
        let byte = buffer_get(&game.map.terrain, size, x, y);
        let can_grow_wetter = byte & TERRAIN_KIND_MASK < FIRST_KIND_THAT_STAYS;
        if can_grow_wetter && rand_range(&mut game.random, 0, 1) != 0 {
            buffer_put(
                &mut game.map.terrain,
                size,
                x,
                y,
                byte.wrapping_add(WETTER_KIND_STEP),
            );
        }
    }
}

/// The original's `elevate`: one stroke that raises the map's land. A brush paints the site
/// plane, cleared first, from a random square inside the margins; then every square it
/// painted is raised by one in the feature plane, which so counts the strokes on each
/// square, and counted in the land count. Where `pick_land` is set, the stroke starts on a
/// square no stroke has raised and paints one to three islands; otherwise the land's spread
/// picks the brush.
pub fn elevate(game: &mut Game, host: &mut impl OpeningHost, controls: &Controls, pick_land: i16) {
    buffer_fill(&mut game.map.sites, 0);
    let (x, y) = pick_a_stroke_start(game, pick_land != 0);
    if pick_land != 0 {
        let roll = rand_range(&mut game.random, 1, STROKE_ROLL_SIDES);
        island(game, host, controls, x, y);
        if roll >= SECOND_ISLAND_ROLL {
            island(game, host, controls, x, y);
        }
        if roll >= THIRD_ISLAND_ROLL {
            island(game, host, controls, x, y);
        }
    } else if game.world_options[LAND_SPREAD] >= SPLASHING_LAND_SPREAD {
        blob2(game, host, controls, x, y);
    } else {
        blob(game, host, controls, x, y);
    }
    raise_what_the_stroke_painted(game);
    build_check(game, host, controls, PAGES_GO_ON);
}

fn pick_a_stroke_start(game: &mut Game, is_on_unraised_land: bool) -> (i16, i16) {
    let size = game.map_size;
    loop {
        let highest_column = size.width.wrapping_sub(STROKE_COLUMNS_LEFT_OUT);
        let highest_row = size.height.wrapping_sub(STROKE_ROWS_LEFT_OUT);
        let x = rand_range(&mut game.random, 1, highest_column).wrapping_add(STROKE_WEST_MARGIN);
        let y = rand_range(&mut game.random, 1, highest_row).wrapping_add(STROKE_NORTH_MARGIN);
        let is_raised = buffer_get(&game.map.features, size, x, y) != 0;
        if !is_on_unraised_land || !is_raised {
            return (x, y);
        }
    }
}

fn raise_what_the_stroke_painted(game: &mut Game) {
    let size = game.map_size;
    if size.width <= 0 || size.height <= 0 {
        return;
    }
    let square_count = usize::from(size.width as u16) * usize::from(size.height as u16);
    let planes = &mut game.map;
    assert!(
        square_count <= planes.sites.len() && square_count <= planes.features.len(),
        "elevate walks {square_count} squares of map planes of {} and {} bytes",
        planes.sites.len(),
        planes.features.len()
    );
    let painted = planes.sites[..square_count].iter();
    for (raised, painted) in planes.features[..square_count].iter_mut().zip(painted) {
        if *painted != 0 {
            *raised = raised.wrapping_add(1);
            game.land_count = game.land_count.wrapping_add(1);
        }
    }
}
