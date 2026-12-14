//! The unit-type table: what every unit of one kind has in common.
//!
//! The game fills both tables from its own files when it starts, so they hold no values here.

use crate::record::{field_position, table_byte, Record};
use crate::unit::UnitKind;

pub const UNIT_TYPE_RECORD_BYTES: usize = 14;
pub const UNIT_TYPE_COUNT: usize = 24;

/// Movement allowance in thirds of a move.
/// The number of the stored text that names the unit kind.
pub const NAME_OFFSET: usize = 0;
/// The number of the picture that shows a unit of the kind.
pub const ICON_OFFSET: usize = 2;
pub const MOVES_OFFSET: usize = 4;
pub const DEFENCE_OFFSET: usize = 5;
pub const ATTACK_OFFSET: usize = 6;
/// How many cargo slots a unit of the type has.
pub const HOLDS_OFFSET: usize = 7;
/// The hammers the unit kind costs, in thirty-twos.
/// How much room on a ship a unit of the kind takes.
pub const SIZE_OFFSET: usize = 8;
pub const HAMMERS_OFFSET: usize = 9;
/// A byte of flags about the kind.
pub const FLAGS_OFFSET: usize = 13;
/// The tools the unit kind costs, in tens.
pub const TOOLS_OFFSET: usize = 10;
pub const GUNS_OFFSET: usize = 11;
pub const HULL_OFFSET: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitType(pub [u8; UNIT_TYPE_RECORD_BYTES]);

impl Record for UnitType {
    const BYTE_COUNT: usize = UNIT_TYPE_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for UnitType {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl UnitType {
    pub const BLANK: UnitType = UnitType([0; UNIT_TYPE_RECORD_BYTES]);
}

pub type UnitTypeTable = [UnitType; UNIT_TYPE_COUNT];

/// One byte of a unit kind's record. Panics, naming `reader`, for a kind past the table.
pub fn unit_type_byte(
    unit_types: &UnitTypeTable,
    kind: UnitKind,
    field_offset: usize,
    reader: &str,
) -> u8 {
    let position = field_position::<UnitType>(i16::from(kind.0), field_offset);
    table_byte(unit_types, position, reader)
}

/// The number of the stored text that names a unit kind. Panics, naming `reader`, for a
/// kind past the table.
pub fn kind_name(unit_types: &UnitTypeTable, kind: UnitKind, reader: &str) -> i16 {
    i16::from_le_bytes([
        unit_type_byte(unit_types, kind, NAME_OFFSET, reader),
        unit_type_byte(unit_types, kind, NAME_OFFSET + 1, reader),
    ])
}

pub const UNIT_TYPE_JOB_RECORD_BYTES: usize = 1;

/// The job a unit kind's colonist does, as a signed byte; negative for a kind that is not a
/// colonist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitTypeJob(pub [u8; UNIT_TYPE_JOB_RECORD_BYTES]);

impl Record for UnitTypeJob {
    const BYTE_COUNT: usize = UNIT_TYPE_JOB_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for UnitTypeJob {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl UnitTypeJob {
    pub const BLANK: UnitTypeJob = UnitTypeJob([0; UNIT_TYPE_JOB_RECORD_BYTES]);
}

pub type UnitTypeJobTable = [UnitTypeJob; UNIT_TYPE_COUNT];

/// The job byte of a unit kind. Panics, naming `reader`, for a kind past the table.
pub fn unit_type_job(unit_type_jobs: &UnitTypeJobTable, kind: UnitKind, reader: &str) -> i8 {
    let position = field_position::<UnitTypeJob>(i16::from(kind.0), 0);
    table_byte(unit_type_jobs, position, reader) as i8
}
