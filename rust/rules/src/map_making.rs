//! Making a new map: the steps that shape land and water before the game starts.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::OCEAN;
use crate::opening_pages::{build_check, OpeningHost};
use crate::plane_buffer::{buffer_get, buffer_put};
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
