//! One unit record, with the same bytes in the same places as the 1995 game's.

/// Size of a unit record in the original's memory and in its saved games.
pub const UNIT_RECORD_BYTES: usize = 28;

const OWNER_NATION_MASK: u8 = 0x0f;
const HOLD_BYTES: usize = 6;
const TOOLS_HOLD_INDEX: usize = 5;

/// What kind of unit a record is. Any byte value can occur in a record, so this is not an enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitKind(pub u8);

impl UnitKind {
    pub const COLONISTS: UnitKind = UnitKind(0);
    pub const SOLDIERS: UnitKind = UnitKind(1);
    pub const PIONEERS: UnitKind = UnitKind(2);
    pub const MISSIONARIES: UnitKind = UnitKind(3);
    /// The throwaway unit the game appends for one calculation and then removes.
    pub const TEMPORARY: UnitKind = UnitKind(23);
}

/// The specialty byte of a unit: what its colonist is trained as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specialty(pub i8);

impl Specialty {
    pub const PIONEER: Specialty = Specialty(20);
    pub const MISSIONARY: Specialty = Specialty(24);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    pub x: u8,
    pub y: u8,
    pub kind: UnitKind,
    /// Low four bits: the owning nation. High four bits: flags not yet named.
    pub owner_and_flags: u8,
    pub status_flags: u8,
    pub moves_used: u8,
    pub home: i8,
    pub mission: i8,
    pub orders: u8,
    pub destination_x: u8,
    pub destination_y: u8,
    pub last_direction: i8,
    pub cargo_count: u8,
    pub cargo: [u8; 3],
    /// Six bytes the game reads differently by unit kind: cargo amounts, a pioneer's tools,
    /// a native unit's turn stamp.
    pub hold: [u8; HOLD_BYTES],
    pub work_counter: u8,
    pub specialty: Specialty,
    pub unit_above: i16,
    pub unit_below: i16,
}

impl Unit {
    pub fn owner_nation(&self) -> u8 {
        self.owner_and_flags & OWNER_NATION_MASK
    }

    pub fn set_owner_nation(&mut self, nation: u8) {
        self.owner_and_flags =
            (self.owner_and_flags & !OWNER_NATION_MASK) | (nation & OWNER_NATION_MASK);
    }

    pub fn tools(&self) -> u8 {
        self.hold[TOOLS_HOLD_INDEX]
    }

    pub fn set_tools(&mut self, tools: u8) {
        self.hold[TOOLS_HOLD_INDEX] = tools;
    }

    pub fn from_record_bytes(bytes: &[u8; UNIT_RECORD_BYTES]) -> Unit {
        Unit {
            x: bytes[0],
            y: bytes[1],
            kind: UnitKind(bytes[2]),
            owner_and_flags: bytes[3],
            status_flags: bytes[4],
            moves_used: bytes[5],
            home: bytes[6] as i8,
            mission: bytes[7] as i8,
            orders: bytes[8],
            destination_x: bytes[9],
            destination_y: bytes[10],
            last_direction: bytes[11] as i8,
            cargo_count: bytes[12],
            cargo: [bytes[13], bytes[14], bytes[15]],
            hold: [
                bytes[16], bytes[17], bytes[18], bytes[19], bytes[20], bytes[21],
            ],
            work_counter: bytes[22],
            specialty: Specialty(bytes[23] as i8),
            unit_above: i16::from_le_bytes([bytes[24], bytes[25]]),
            unit_below: i16::from_le_bytes([bytes[26], bytes[27]]),
        }
    }

    pub fn to_record_bytes(&self) -> [u8; UNIT_RECORD_BYTES] {
        let unit_above = self.unit_above.to_le_bytes();
        let unit_below = self.unit_below.to_le_bytes();
        [
            self.x,
            self.y,
            self.kind.0,
            self.owner_and_flags,
            self.status_flags,
            self.moves_used,
            self.home as u8,
            self.mission as u8,
            self.orders,
            self.destination_x,
            self.destination_y,
            self.last_direction as u8,
            self.cargo_count,
            self.cargo[0],
            self.cargo[1],
            self.cargo[2],
            self.hold[0],
            self.hold[1],
            self.hold[2],
            self.hold[3],
            self.hold[4],
            self.hold[5],
            self.work_counter,
            self.specialty.0 as u8,
            unit_above[0],
            unit_above[1],
            unit_below[0],
            unit_below[1],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_record_byte_survives_a_round_trip() {
        let mut record_bytes = [0u8; UNIT_RECORD_BYTES];
        for (offset, byte) in record_bytes.iter_mut().enumerate() {
            *byte = 0x81u8.wrapping_add(offset as u8);
        }
        let unit = Unit::from_record_bytes(&record_bytes);
        assert_eq!(unit.to_record_bytes(), record_bytes);
    }

    #[test]
    fn setting_the_owner_keeps_the_upper_flag_bits() {
        let mut unit = Unit::from_record_bytes(&[0u8; UNIT_RECORD_BYTES]);
        unit.owner_and_flags = 0xa7;
        unit.set_owner_nation(2);
        assert_eq!(unit.owner_and_flags, 0xa2);
        assert_eq!(unit.owner_nation(), 2);
    }
}
