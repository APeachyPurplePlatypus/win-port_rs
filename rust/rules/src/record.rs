//! Reading the game's records as the bytes the 1995 program keeps them in.
//!
//! Every record type is a fixed number of bytes with named accessors, and a table is a row of
//! records. Some original routines index past the field or the record they name; reading by
//! byte position within the table gives the same result the original gets.

/// A record of the original game, held as its bytes.
pub trait Record {
    const BYTE_COUNT: usize;

    fn bytes(&self) -> &[u8];
}

pub fn read_i16(record_bytes: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes([record_bytes[offset], record_bytes[offset + 1]])
}

pub fn read_i32(record_bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([
        record_bytes[offset],
        record_bytes[offset + 1],
        record_bytes[offset + 2],
        record_bytes[offset + 3],
    ])
}

pub fn write_i16(record_bytes: &mut [u8], offset: usize, value: i16) {
    record_bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

pub fn write_i32(record_bytes: &mut [u8], offset: usize, value: i32) {
    record_bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

/// The text that starts at `byte_position` of a table, up to the zero byte that ends it,
/// which may lie in a later record.
///
/// Panics, naming `reader`, when the text runs out of the table, as [`table_byte`] does.
pub fn table_text<R: Record>(table: &[R], byte_position: i32, reader: &str) -> Vec<u8> {
    (byte_position..)
        .map(|position| table_byte(table, position, reader))
        .take_while(|&byte| byte != 0)
        .collect()
}

/// The byte at `byte_position` counted from the start of the table's first record.
///
/// Panics, naming `reader`, when the position is outside the table: the original would read
/// whatever lies beside the table there, and no routine has been shown to do so.
pub fn table_byte<R: Record>(table: &[R], byte_position: i32, reader: &str) -> u8 {
    let table_byte_count = (table.len() * R::BYTE_COUNT) as i32;
    assert!(
        (0..table_byte_count).contains(&byte_position),
        "{reader} reads byte {byte_position} of a table that holds {table_byte_count}"
    );
    let record_index = byte_position as usize / R::BYTE_COUNT;
    let offset_in_record = byte_position as usize % R::BYTE_COUNT;
    table[record_index].bytes()[offset_in_record]
}

/// The byte at `byte_position` counted from the start of the table's first record, to write.
///
/// Panics, naming `writer`, when the position is outside the table, as [`table_byte`] does for a
/// read.
pub fn table_byte_mut<'table, R: Record + AsMut<[u8]>>(
    table: &'table mut [R],
    byte_position: i32,
    writer: &str,
) -> &'table mut u8 {
    let table_byte_count = (table.len() * R::BYTE_COUNT) as i32;
    assert!(
        (0..table_byte_count).contains(&byte_position),
        "{writer} writes byte {byte_position} of a table that holds {table_byte_count}"
    );
    let record_index = byte_position as usize / R::BYTE_COUNT;
    let offset_in_record = byte_position as usize % R::BYTE_COUNT;
    &mut table[record_index].as_mut()[offset_in_record]
}

/// The 16-bit value whose first byte is at `byte_position` of the table. See [`table_byte`].
pub fn table_i16<R: Record>(table: &[R], byte_position: i32, reader: &str) -> i16 {
    i16::from_le_bytes([
        table_byte(table, byte_position, reader),
        table_byte(table, byte_position + 1, reader),
    ])
}

/// Writes a 16-bit value with its first byte at `byte_position` of the table. See
/// [`table_byte_mut`].
pub fn write_table_i16<R: Record + AsMut<[u8]>>(
    table: &mut [R],
    byte_position: i32,
    value: i16,
    writer: &str,
) {
    for (offset, byte) in value.to_le_bytes().into_iter().enumerate() {
        *table_byte_mut(table, byte_position + offset as i32, writer) = byte;
    }
}

/// The 32-bit value whose first byte is at `byte_position` of the table. See [`table_byte`].
pub fn table_i32<R: Record>(table: &[R], byte_position: i32, reader: &str) -> i32 {
    i32::from_le_bytes([
        table_byte(table, byte_position, reader),
        table_byte(table, byte_position + 1, reader),
        table_byte(table, byte_position + 2, reader),
        table_byte(table, byte_position + 3, reader),
    ])
}

/// Writes a 32-bit value with its first byte at `byte_position` of the table. See
/// [`table_byte_mut`].
pub fn write_table_i32<R: Record + AsMut<[u8]>>(
    table: &mut [R],
    byte_position: i32,
    value: i32,
    writer: &str,
) {
    for (offset, byte) in value.to_le_bytes().into_iter().enumerate() {
        *table_byte_mut(table, byte_position + offset as i32, writer) = byte;
    }
}

/// Where a field of one record sits in its table, as a byte position for [`table_byte`].
pub fn field_position<R: Record>(record_index: i16, field_offset: usize) -> i32 {
    i32::from(record_index) * R::BYTE_COUNT as i32 + field_offset as i32
}
