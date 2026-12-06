//! The squares around a colony that its colonists can work.

/// How many squares around a colony can be worked.
pub const FIELD_COUNT: usize = 20;
/// The original keeps one more entry than it has fields; `field_index` never reads it.
pub const FIELD_OFFSET_ENTRIES: usize = 21;

/// Where each field lies from the colony's square, as signed bytes. The values come from the
/// game's own files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColonyFieldOffsets {
    pub columns: [u8; FIELD_OFFSET_ENTRIES],
    pub rows: [u8; FIELD_OFFSET_ENTRIES],
}

impl ColonyFieldOffsets {
    pub const BLANK: ColonyFieldOffsets = ColonyFieldOffsets {
        columns: [0; FIELD_OFFSET_ENTRIES],
        rows: [0; FIELD_OFFSET_ENTRIES],
    };
}

/// The colony's own square within the five-by-five block its fields are counted in.
const COLONY_COLUMN_IN_BLOCK: i16 = 2;
const COLONY_ROW_IN_BLOCK: i16 = 2;
const NOT_A_FIELD: i16 = -1;

/// The original's `field_index`: which field of a colony the square at `column`, `row` of its
/// five-by-five block is, or -1 for a square that is not a field.
pub fn field_index(field_offsets: &ColonyFieldOffsets, column: i16, row: i16) -> i16 {
    // BUG(1995) B81: only the low byte of each distance is compared, so squares 256 apart
    // count as the same field.
    let column_from_colony = column.wrapping_sub(COLONY_COLUMN_IN_BLOCK) as u8;
    let row_from_colony = row.wrapping_sub(COLONY_ROW_IN_BLOCK) as u8;
    (0..FIELD_COUNT)
        .find(|&field| {
            field_offsets.columns[field] == column_from_colony
                && field_offsets.rows[field] == row_from_colony
        })
        .map_or(NOT_A_FIELD, |field| field as i16)
}
