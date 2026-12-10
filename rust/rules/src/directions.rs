//! What lies around a square: its eight neighbours and the ring of squares a colony works.

use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::{
    continent_at, is_city, is_colony, is_unit, map_plane1_test_bits, scan_for_one_terrain,
    terrain_is_ocean,
};

pub const DIRECTION_COUNT: usize = 8;
/// What [`which_move`] answers for a step in no direction.
pub const NO_DIRECTION: i16 = 8;
/// The four sides of a square: north, south, west and east, in the map drawing's order.
pub const SIDE_COUNT: usize = 4;
const FIELD_COUNT: usize = 20;
const NO_FIELD: i16 = -1;
const NOBODY: i16 = -1;

/// The steps the original keeps as tables: one column step and one row step for each
/// direction, and for each square of the ring around a colony. Each table has one entry
/// more than its routines look at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepTables {
    pub column_steps: [i8; DIRECTION_COUNT + 1],
    pub row_steps: [i8; DIRECTION_COUNT + 1],
    pub field_column_steps: [i8; FIELD_COUNT + 1],
    pub field_row_steps: [i8; FIELD_COUNT + 1],
    pub side_column_steps: [i8; SIDE_COUNT + 1],
    pub side_row_steps: [i8; SIDE_COUNT + 1],
}

impl StepTables {
    pub const BLANK: StepTables = StepTables {
        column_steps: [0; DIRECTION_COUNT + 1],
        row_steps: [0; DIRECTION_COUNT + 1],
        field_column_steps: [0; FIELD_COUNT + 1],
        field_row_steps: [0; FIELD_COUNT + 1],
        side_column_steps: [0; SIDE_COUNT + 1],
        side_row_steps: [0; SIDE_COUNT + 1],
    };

    /// The square one step from a square in a direction.
    pub fn neighbour(&self, x: i16, y: i16, direction: usize) -> (i16, i16) {
        (
            i16::from(self.column_steps[direction]).wrapping_add(x),
            i16::from(self.row_steps[direction]).wrapping_add(y),
        )
    }
}

/// The original's `which_move`: the direction that leads the way a difference of columns
/// and of rows points, or [`NO_DIRECTION`]. Of two directions with the same steps the later
/// one is given.
pub fn which_move(steps: &StepTables, column_difference: i16, row_difference: i16) -> i16 {
    let step = (column_difference.signum(), row_difference.signum());
    (0..DIRECTION_COUNT)
        .rev()
        .find(|direction| {
            let column_step = i16::from(steps.column_steps[*direction]);
            let row_step = i16::from(steps.row_steps[*direction]);
            (column_step, row_step) == step
        })
        .map_or(NO_DIRECTION, |direction| direction as i16)
}

/// The original's `field_index`: which square of the ring around a colony a place on the
/// colony screen's map of five squares by five is, or -1 for the middle and for places
/// outside the ring. Only the low byte of each coordinate counts.
pub fn field_index(steps: &StepTables, column: i16, row: i16) -> i16 {
    const MIDDLE: i16 = 2;

    let column_step = column.wrapping_sub(MIDDLE) as i8;
    let row_step = row.wrapping_sub(MIDDLE) as i8;
    (0..FIELD_COUNT)
        .find(|field| {
            steps.field_column_steps[*field] == column_step
                && steps.field_row_steps[*field] == row_step
        })
        .map_or(NO_FIELD, |field| field as i16)
}

/// The original's `in_view`: whether a square inside the map's border has a unit or a
/// colony of a nation beside it.
pub fn in_view(game: &Game, x: i16, y: i16, nation: i16) -> bool {
    if !on_map(game.map_size, x, y) {
        return false;
    }
    (0..DIRECTION_COUNT).any(|direction| {
        let (neighbour_x, neighbour_y) = game.steps.neighbour(x, y, direction);
        is_unit(game, neighbour_x, neighbour_y) == nation
            || is_colony(game, neighbour_x, neighbour_y) == nation
    })
}

/// How the open sea, whose region reads as none, ranks among the bodies of water.
const RANK_OF_REGION_NONE: i16 = 0x10;

/// The original's `water_access`: whether a square has ocean beside it inside the map's
/// border. The ocean square of the lowest-numbered body of water is noted in the game, the
/// first of them where several are of the same body.
pub fn water_access(game: &mut Game, x: i16, y: i16) -> bool {
    let mut lowest_rank = None;
    for direction in 0..DIRECTION_COUNT {
        let (neighbour_x, neighbour_y) = game.steps.neighbour(x, y, direction);
        let is_ocean_on_map = on_map(game.map_size, neighbour_x, neighbour_y)
            && terrain_is_ocean(game, neighbour_x, neighbour_y);
        if !is_ocean_on_map {
            continue;
        }
        let rank = match i16::from(continent_at(game, neighbour_x, neighbour_y)) {
            0 => RANK_OF_REGION_NONE,
            region => region,
        };
        if lowest_rank.is_none_or(|lowest| rank < lowest) {
            lowest_rank = Some(rank);
            game.ocean_x = neighbour_x;
            game.ocean_y = neighbour_y;
        }
    }
    lowest_rank.is_some()
}

/// The original's `zoc_4`: whether another nation's settlement or units stand beside a
/// square, in the element that counts. The nation found is noted in the game, -1 for none.
///
/// A neighbour with units counts when it is ocean or land as the square is; seen from a
/// settlement, every neighbour is taken to be as the settlement's square is. A neighbour
/// with a settlement always counts, and from then on its element stands in for the
/// square's own.
pub fn zoc_4(game: &mut Game, x: i16, y: i16, nation: i16) -> bool {
    let mut is_own_element_ocean = terrain_is_ocean(game, x, y);
    let is_seen_from_settlement = is_city(game, x, y) >= 0;
    game.foreign_owner = NOBODY;
    for direction in 0..DIRECTION_COUNT {
        let (neighbour_x, neighbour_y) = game.steps.neighbour(x, y, direction);
        let is_neighbour_ocean = if is_seen_from_settlement {
            is_own_element_ocean
        } else {
            terrain_is_ocean(game, neighbour_x, neighbour_y)
        };
        let mut holder = is_city(game, neighbour_x, neighbour_y);
        if holder < 0 {
            holder = is_unit(game, neighbour_x, neighbour_y);
        } else {
            is_own_element_ocean = is_neighbour_ocean;
        }
        let is_foreign = holder >= 0 && holder != nation;
        if is_foreign && is_neighbour_ocean == is_own_element_ocean {
            game.foreign_owner = holder;
            break;
        }
    }
    game.foreign_owner >= 0
}

const DIRECTION_MASK: i16 = 7;

/// The original's `bearing_adjacent`: whether a direction is the next one round the
/// compass, either way, from another.
pub fn bearing_adjacent(direction: i16, other_direction: i16) -> bool {
    let next_clockwise = other_direction.wrapping_add(1) & DIRECTION_MASK;
    let next_anticlockwise = other_direction.wrapping_sub(1) & DIRECTION_MASK;
    next_clockwise == direction || next_anticlockwise == direction
}

/// The original's `count_plane1_around`: how many of a square's neighbours inside the map's
/// border have any of the given features.
pub fn count_plane1_around(game: &Game, x: i16, y: i16, features: u8) -> i16 {
    let neighbours_with_feature = (0..DIRECTION_COUNT).filter(|direction| {
        let (neighbour_x, neighbour_y) = game.steps.neighbour(x, y, *direction);
        map_plane1_test_bits(game, neighbour_x, neighbour_y, features)
    });
    neighbours_with_feature.count() as i16
}

/// The original's `scan_for_terrain`: how many of a square's neighbours inside the map's
/// border have a terrain byte from `lowest` to `highest`.
pub fn scan_for_terrain(game: &Game, x: i16, y: i16, lowest: u8, highest: u8) -> i16 {
    let neighbours_with_terrain = (0..DIRECTION_COUNT).filter(|direction| {
        let (neighbour_x, neighbour_y) = game.steps.neighbour(x, y, *direction);
        scan_for_one_terrain(game, neighbour_x, neighbour_y, lowest, highest)
    });
    neighbours_with_terrain.count() as i16
}

/// The original's `adjacent_foreign_owner`: whether another nation's units stand beside a
/// square. The nation found is noted in the game, -1 for none.
pub fn adjacent_foreign_owner(game: &mut Game, x: i16, y: i16, nation: i16) -> bool {
    game.foreign_owner = NOBODY;
    for direction in 0..DIRECTION_COUNT {
        let (neighbour_x, neighbour_y) = game.steps.neighbour(x, y, direction);
        let holder = is_unit(game, neighbour_x, neighbour_y);
        if holder >= 0 && holder != nation {
            game.foreign_owner = holder;
            break;
        }
    }
    game.foreign_owner >= 0
}

/// The original's `zoc_2`: whether another nation's units or settlement stand beside a
/// square on a neighbour that is ocean or land as the square is. The nation found is noted
/// in the game, -1 for none; a settlement's nation is noted over that of units on the same
/// neighbour.
pub fn zoc_2(game: &mut Game, x: i16, y: i16, nation: i16) -> bool {
    let is_own_element_ocean = terrain_is_ocean(game, x, y);
    game.foreign_owner = NOBODY;
    for direction in 0..DIRECTION_COUNT {
        let (neighbour_x, neighbour_y) = game.steps.neighbour(x, y, direction);
        let holders = [
            is_unit(game, neighbour_x, neighbour_y),
            is_city(game, neighbour_x, neighbour_y),
        ];
        for holder in holders {
            let is_foreign = holder >= 0 && holder != nation;
            if is_foreign
                && terrain_is_ocean(game, neighbour_x, neighbour_y) == is_own_element_ocean
            {
                game.foreign_owner = holder;
            }
        }
        if game.foreign_owner >= 0 {
            break;
        }
    }
    game.foreign_owner >= 0
}

/// The original's `zoc`: [`zoc_2`] for a square with no colony or village on it; a square
/// with one is never in a foreign nation's zone of control.
pub fn zoc(game: &mut Game, x: i16, y: i16, nation: i16) -> bool {
    is_city(game, x, y) < 0 && zoc_2(game, x, y, nation)
}
