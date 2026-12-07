//! The computer's list of colonies with cargo worth sending a ship for, the most valuable
//! first.

use crate::record::{field_position, table_byte, table_byte_mut, Record};

pub const PICKUP_RECORD_BYTES: usize = 6;
pub const PICKUP_COUNT: usize = 16;

/// A colony, what its surplus is worth and how many loads of it wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pickup(pub [u8; PICKUP_RECORD_BYTES]);

impl Record for Pickup {
    const BYTE_COUNT: usize = PICKUP_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Pickup {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Pickup {
    pub const BLANK: Pickup = Pickup([0; PICKUP_RECORD_BYTES]);
}

pub type PickupTable = [Pickup; PICKUP_COUNT];

/// The original's `push_pickup`: makes room at a place in the list by moving the entries
/// from there on up one place. The last is lost.
pub fn push_pickup(pickups: &mut PickupTable, place: i16) {
    const ROUTINE: &str = "push_pickup";

    let last_entry_moved = PICKUP_COUNT as i16 - 2;
    for entry in (place..=last_entry_moved).rev() {
        for offset in 0..PICKUP_RECORD_BYTES {
            let moved = table_byte(pickups, field_position::<Pickup>(entry, offset), ROUTINE);
            let place_above = field_position::<Pickup>(entry + 1, offset);
            *table_byte_mut(pickups, place_above, ROUTINE) = moved;
        }
    }
}
