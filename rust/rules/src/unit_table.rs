//! Every unit in the game, in the fixed table the 1995 game keeps them in.

use crate::unit::Unit;

/// The original's table holds 300 units and one more slot for its throwaway unit.
pub const UNIT_TABLE_CAPACITY: usize = 301;

/// A fixed table, not a growable list: the original leaves a removed unit's bytes in place
/// past the count of live units and later reads them (docs/original-bugs.md, A1, A2, B1).
/// The count itself is in the game header.
#[derive(Clone)]
pub struct UnitTable {
    pub records: [Unit; UNIT_TABLE_CAPACITY],
}

impl UnitTable {
    pub fn empty() -> UnitTable {
        UnitTable {
            records: [Unit::BLANK; UNIT_TABLE_CAPACITY],
        }
    }
}
