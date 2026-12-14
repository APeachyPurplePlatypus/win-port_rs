//! What the route searches are given, and what they keep from one call to the next.

use crate::map::{CoarseGrid, COARSE_GRID_COLUMNS, COARSE_GRID_ROWS};

/// The side, in squares, of the window the short-range route searches.
pub const NEAR_WINDOW_SIDE: usize = 16;

/// How many squares the queue of squares still to visit holds.
pub const QUEUE_CAPACITY: usize = 256;

/// The route searches' shared state: the target and the mover they are given, and the costs
/// and the queue they keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathSearch {
    /// The square the route leads to.
    pub target_column: i16,
    pub target_row: i16,
    /// The kind of unit the route is for; the kinds from 13 to 18 are ships.
    pub unit_type: i16,
    /// The nation whose unit moves, or a negative number for a route that ignores who holds
    /// the squares.
    pub moving_nation: i16,
    /// Whether every step costs as much as a step along a road.
    pub is_every_step_flat: bool,
    /// Whether the route is shown on the map, for debugging.
    pub is_shown: bool,
    /// The cost of the route found, or the limit it was given when none was.
    pub result: i16,
    /// What reaching each square of the short-range window costs, nought for a square not
    /// reached. Held column by column, as the original's grid is.
    pub near_costs: [u8; NEAR_WINDOW_SIDE * NEAR_WINDOW_SIDE],
    /// The target the short-range costs were worked out for.
    pub near_target_column: i16,
    pub near_target_row: i16,
    /// The squares still to visit, as a ring.
    pub queue_columns: [u8; QUEUE_CAPACITY],
    pub queue_rows: [u8; QUEUE_CAPACITY],
    pub queue_head: i16,
    pub queue_tail: i16,
    /// Whether the long-range route is shown on the map, for debugging.
    pub is_far_route_shown: bool,
    /// The block of the coarse grid the last long-range route started from.
    pub far_start_column: i16,
    pub far_start_row: i16,
    /// How many joins from the target each block of the coarse grid lies, counting the
    /// target's as one; nought for a block the long-range search did not reach.
    pub block_depths: CoarseGrid,
}

impl PathSearch {
    pub const BLANK: PathSearch = PathSearch {
        target_column: 0,
        target_row: 0,
        unit_type: 0,
        moving_nation: 0,
        is_every_step_flat: false,
        is_shown: false,
        result: 0,
        near_costs: [0; NEAR_WINDOW_SIDE * NEAR_WINDOW_SIDE],
        near_target_column: 0,
        near_target_row: 0,
        queue_columns: [0; QUEUE_CAPACITY],
        queue_rows: [0; QUEUE_CAPACITY],
        queue_head: 0,
        queue_tail: 0,
        is_far_route_shown: false,
        far_start_column: 0,
        far_start_row: 0,
        block_depths: [[0; COARSE_GRID_ROWS]; COARSE_GRID_COLUMNS],
    };
}

impl Default for PathSearch {
    fn default() -> Self {
        Self::BLANK
    }
}
