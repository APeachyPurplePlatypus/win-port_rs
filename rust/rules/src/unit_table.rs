//! Every unit in the game, in the fixed table the 1995 game keeps them in.

use crate::unit::{Unit, UNIT_RECORD_BYTES};

/// The original's table holds 300 units and one more slot for its throwaway unit.
pub const UNIT_TABLE_CAPACITY: usize = 301;

/// A fixed table and a count, not a growable list: the original leaves a removed unit's bytes
/// in place past `live_count`, and later reads them (docs/original-bugs.md, A1, A2, B1).
#[derive(Clone)]
pub struct UnitTable {
    pub records: [Unit; UNIT_TABLE_CAPACITY],
    pub live_count: i16,
}

impl UnitTable {
    pub fn empty() -> UnitTable {
        UnitTable {
            records: [Unit::from_record_bytes(&[0u8; UNIT_RECORD_BYTES]); UNIT_TABLE_CAPACITY],
            live_count: 0,
        }
    }
}
