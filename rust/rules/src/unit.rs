//! One unit record, with the same bytes in the same places as the 1995 game's.

use crate::record::{read_i16, write_i16, Record};

/// Size of a unit record in the original's memory and in its saved games.
pub const UNIT_RECORD_BYTES: usize = 28;

pub const X_OFFSET: usize = 0;
pub const Y_OFFSET: usize = 1;
const KIND_OFFSET: usize = 2;
pub const OWNER_AND_FLAGS_OFFSET: usize = 3;
pub const CONDITION_FLAGS_OFFSET: usize = 4;
const MOVES_USED_OFFSET: usize = 5;
/// A signed byte: the native settlement a native unit comes from, negative for none.
pub const HOME_OFFSET: usize = 6;
/// A signed byte: what a unit on a mission is out to do.
pub const MISSION_OFFSET: usize = 7;
pub const ORDERS_OFFSET: usize = 8;
pub const DESTINATION_X_OFFSET: usize = 9;
pub const DESTINATION_Y_OFFSET: usize = 10;
pub const CARGO_COUNT_OFFSET: usize = 12;
pub const CARGO_OFFSET: usize = 13;
/// Six bytes the game reads differently by unit kind: cargo amounts, a pioneer's tools,
/// a native unit's turn stamp.
pub const HOLD_OFFSET: usize = 16;
const TOOLS_OFFSET: usize = HOLD_OFFSET + 5;
const COUNTER_OFFSET: usize = 22;
pub const SPECIALTY_OFFSET: usize = 23;
/// The byte whose low half `get_unit_route` reads as a trade route: the specialty byte.
pub const ROUTE_OFFSET: usize = SPECIALTY_OFFSET;
const UNIT_ABOVE_OFFSET: usize = 24;
const UNIT_BELOW_OFFSET: usize = 26;

pub const OWNER_NATION_MASK: u8 = 0x0f;
pub const DAMAGED_FLAG: u8 = 0x80;
const OFF_MAP: u8 = 0xff;

/// What kind of unit a record is. Any byte value can occur in a record, so this is not an enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitKind(pub u8);

impl UnitKind {
    pub const COLONISTS: UnitKind = UnitKind(0);
    pub const SOLDIERS: UnitKind = UnitKind(1);
    pub const PIONEERS: UnitKind = UnitKind(2);
    pub const MISSIONARIES: UnitKind = UnitKind(3);
    pub const DRAGOONS: UnitKind = UnitKind(4);
    pub const SCOUTS: UnitKind = UnitKind(5);
    pub const REGULARS: UnitKind = UnitKind(6);
    pub const CONTINENTAL_CAVALRY: UnitKind = UnitKind(7);
    pub const CAVALRY: UnitKind = UnitKind(8);
    pub const CONTINENTAL_ARMY: UnitKind = UnitKind(9);
    pub const TREASURE_TRAIN: UnitKind = UnitKind(10);
    pub const ARTILLERY: UnitKind = UnitKind(11);
    pub const WAGON_TRAIN: UnitKind = UnitKind(12);
    pub const FIRST_SHIP: UnitKind = UnitKind(13);
    pub const CARAVEL: UnitKind = UnitKind(13);
    pub const MERCHANTMAN: UnitKind = UnitKind(14);
    pub const GALLEON: UnitKind = UnitKind(15);
    pub const PRIVATEER: UnitKind = UnitKind(16);
    pub const FRIGATE: UnitKind = UnitKind(17);
    pub const MAN_O_WAR: UnitKind = UnitKind(18);
    pub const LAST_SHIP: UnitKind = UnitKind(18);
    pub const BRAVES: UnitKind = UnitKind(19);
    pub const ARMED_BRAVES: UnitKind = UnitKind(20);
    pub const MOUNTED_BRAVES: UnitKind = UnitKind(21);
    pub const MOUNTED_WARRIORS: UnitKind = UnitKind(22);
    /// The throwaway unit the game appends for one calculation and then removes.
    pub const TEMPORARY: UnitKind = UnitKind(23);
}

/// The specialty byte of a unit: what its colonist is trained as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specialty(pub i8);

impl Specialty {
    pub const PIONEER: Specialty = Specialty(20);
    pub const SOLDIER: Specialty = Specialty(21);
    pub const SCOUT: Specialty = Specialty(22);
    pub const MISSIONARY: Specialty = Specialty(24);
}

/// What a unit has been told to do. Any byte value can occur in a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Orders(pub u8);

impl Orders {
    pub const NONE: Orders = Orders(0);
    pub const SENTRY: Orders = Orders(1);
    pub const TRADE_ROUTE: Orders = Orders(2);
    pub const GO_TO: Orders = Orders(3);
    pub const FORTIFY: Orders = Orders(5);
    pub const FORTIFIED: Orders = Orders(6);
    pub const PLOW: Orders = Orders(8);
    pub const BUILD_ROAD: Orders = Orders(9);
    pub const MISSION: Orders = Orders(11);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit(pub [u8; UNIT_RECORD_BYTES]);

impl Record for Unit {
    const BYTE_COUNT: usize = UNIT_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Unit {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Unit {
    pub const BLANK: Unit = Unit([0; UNIT_RECORD_BYTES]);

    pub fn x(&self) -> u8 {
        self.0[X_OFFSET]
    }

    pub fn y(&self) -> u8 {
        self.0[Y_OFFSET]
    }

    pub fn set_position(&mut self, x: u8, y: u8) {
        self.0[X_OFFSET] = x;
        self.0[Y_OFFSET] = y;
    }

    /// Takes the unit off the map: both its column and its row become the byte for -1.
    pub fn set_off_map(&mut self) {
        self.set_position(OFF_MAP, OFF_MAP);
    }

    /// The native settlement a native unit comes from, negative for none.
    pub fn home(&self) -> i8 {
        self.0[HOME_OFFSET] as i8
    }

    pub fn set_home(&mut self, home: i8) {
        self.0[HOME_OFFSET] = home as u8;
    }

    pub fn kind(&self) -> UnitKind {
        UnitKind(self.0[KIND_OFFSET])
    }

    pub fn set_kind(&mut self, kind: UnitKind) {
        self.0[KIND_OFFSET] = kind.0;
    }

    /// Low four bits: the owning nation. High four bits: flags not yet named.
    pub fn owner_and_flags(&self) -> u8 {
        self.0[OWNER_AND_FLAGS_OFFSET]
    }

    pub fn set_owner_and_flags(&mut self, owner_and_flags: u8) {
        self.0[OWNER_AND_FLAGS_OFFSET] = owner_and_flags;
    }

    pub fn owner_nation(&self) -> u8 {
        self.owner_and_flags() & OWNER_NATION_MASK
    }

    pub fn set_owner_nation(&mut self, nation: u8) {
        self.0[OWNER_AND_FLAGS_OFFSET] =
            (self.owner_and_flags() & !OWNER_NATION_MASK) | (nation & OWNER_NATION_MASK);
    }

    /// Bit 0x80 marks a damaged ship or weakened artillery; the other bits are not yet named.
    pub fn condition_flags(&self) -> u8 {
        self.0[CONDITION_FLAGS_OFFSET]
    }

    pub fn set_condition_flags(&mut self, condition_flags: u8) {
        self.0[CONDITION_FLAGS_OFFSET] = condition_flags;
    }

    /// Whether the unit is a damaged ship or weakened artillery.
    pub fn is_damaged(&self) -> bool {
        self.condition_flags() & DAMAGED_FLAG != 0
    }

    /// How much of this turn's movement allowance is spent, in thirds of a move.
    pub fn moves_used(&self) -> u8 {
        self.0[MOVES_USED_OFFSET]
    }

    pub fn set_moves_used(&mut self, thirds_of_a_move: u8) {
        self.0[MOVES_USED_OFFSET] = thirds_of_a_move;
    }

    pub fn orders(&self) -> Orders {
        Orders(self.0[ORDERS_OFFSET])
    }

    pub fn set_orders(&mut self, orders: Orders) {
        self.0[ORDERS_OFFSET] = orders.0;
    }

    pub fn mission(&self) -> i8 {
        self.0[MISSION_OFFSET] as i8
    }

    pub fn set_mission(&mut self, mission: i8) {
        self.0[MISSION_OFFSET] = mission as u8;
    }

    pub fn destination_x(&self) -> u8 {
        self.0[DESTINATION_X_OFFSET]
    }

    pub fn destination_y(&self) -> u8 {
        self.0[DESTINATION_Y_OFFSET]
    }

    pub fn set_destination(&mut self, x: u8, y: u8) {
        self.0[DESTINATION_X_OFFSET] = x;
        self.0[DESTINATION_Y_OFFSET] = y;
    }

    pub fn cargo_count(&self) -> u8 {
        self.0[CARGO_COUNT_OFFSET]
    }

    pub fn set_cargo_count(&mut self, cargo_count: u8) {
        self.0[CARGO_COUNT_OFFSET] = cargo_count;
    }

    pub fn tools(&self) -> u8 {
        self.0[TOOLS_OFFSET]
    }

    pub fn set_tools(&mut self, tools: u8) {
        self.0[TOOLS_OFFSET] = tools;
    }

    /// A count kept with the unit: for a damaged one, how far its repair has come.
    pub fn counter(&self) -> u8 {
        self.0[COUNTER_OFFSET]
    }

    pub fn set_counter(&mut self, counter: u8) {
        self.0[COUNTER_OFFSET] = counter;
    }

    pub fn specialty(&self) -> Specialty {
        Specialty(self.0[SPECIALTY_OFFSET] as i8)
    }

    pub fn set_specialty(&mut self, specialty: Specialty) {
        self.0[SPECIALTY_OFFSET] = specialty.0 as u8;
    }

    pub fn unit_above(&self) -> i16 {
        read_i16(&self.0, UNIT_ABOVE_OFFSET)
    }

    pub fn set_unit_above(&mut self, unit_index: i16) {
        write_i16(&mut self.0, UNIT_ABOVE_OFFSET, unit_index);
    }

    pub fn unit_below(&self) -> i16 {
        read_i16(&self.0, UNIT_BELOW_OFFSET)
    }

    pub fn set_unit_below(&mut self, unit_index: i16) {
        write_i16(&mut self.0, UNIT_BELOW_OFFSET, unit_index);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_the_owner_keeps_the_upper_flag_bits() {
        let mut unit = Unit::BLANK;
        unit.0[OWNER_AND_FLAGS_OFFSET] = 0xa7;
        unit.set_owner_nation(2);
        assert_eq!(unit.owner_and_flags(), 0xa2);
        assert_eq!(unit.owner_nation(), 2);
    }

    #[test]
    fn links_are_stored_low_byte_first() {
        let mut unit = Unit::BLANK;
        unit.set_unit_above(0x0102);
        unit.set_unit_below(-2);
        assert_eq!(&unit.0[UNIT_ABOVE_OFFSET..], &[0x02, 0x01, 0xfe, 0xff]);
        assert_eq!((unit.unit_above(), unit.unit_below()), (0x0102, -2));
    }
}
