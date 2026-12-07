//! The computer's list of colonies with cargo worth sending a ship for, the most valuable
//! first.

use crate::record::{field_position, read_i16, table_byte, table_byte_mut, write_i16, Record};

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

const COLONY_OFFSET: usize = 0;
const VALUE_OFFSET: usize = 2;
const LOADS_OFFSET: usize = 4;
const TROOPS_OFFSET: usize = 5;
const NO_COLONY: i16 = -1;

impl Pickup {
    pub const BLANK: Pickup = Pickup([0; PICKUP_RECORD_BYTES]);

    fn colony(&self) -> i16 {
        read_i16(&self.0, COLONY_OFFSET)
    }

    fn value(&self) -> i16 {
        read_i16(&self.0, VALUE_OFFSET)
    }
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

/// The original's `clear_pickup`: empties the list. Only each entry's colony is changed.
pub fn clear_pickup(pickups: &mut PickupTable) {
    for pickup in pickups {
        write_i16(&mut pickup.0, COLONY_OFFSET, NO_COLONY);
    }
}

/// The original's `add_pickup`: notes a colony with cargo to collect, before the first
/// entry worth less or into the first empty place if that comes sooner. The entries from
/// there on move up, the last being lost; a list of entries all worth as much or more
/// drops the colony. Only the low bytes of the loads and the troops are kept.
pub fn add_pickup(pickups: &mut PickupTable, colony: i16, value: i16, loads: i16, troops: i16) {
    let place_for_colony = pickups
        .iter()
        .position(|pickup| pickup.value() < value || pickup.colony() < 0);
    let Some(place) = place_for_colony else {
        return;
    };
    push_pickup(pickups, place as i16);
    let pickup = &mut pickups[place].0;
    write_i16(pickup, COLONY_OFFSET, colony);
    write_i16(pickup, VALUE_OFFSET, value);
    pickup[LOADS_OFFSET] = loads as u8;
    pickup[TROOPS_OFFSET] = troops as u8;
}
