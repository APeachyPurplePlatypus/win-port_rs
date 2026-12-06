//! Where each unit waiting on the Europe screen's docks is drawn.

/// Where one waiting unit is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockLocation {
    /// Which row the unit is in; units past the second row are in row 2 and are not drawn.
    pub row: i16,
    pub x: i16,
    /// The original sets none for a unit past the second row.
    pub y: Option<i16>,
    pub width: i16,
    pub height: i16,
}

const FIRST_ROW_UNIT_COUNT: i16 = 3;
const SECOND_ROW_UNIT_COUNT: i16 = 5;
const UNIT_SIZE: i16 = 32;
const UNIT_SPACING: i16 = UNIT_SIZE + 1;
const FIRST_ROW_Y: i16 = 0x138;
const SECOND_ROW_Y: i16 = 0x16e;

/// The original's `get_unit_loc`: where the unit numbered `unit_number` among those waiting
/// is drawn, given where its row starts. The original hands the five results back through
/// pointers; here they come back together.
pub fn get_unit_loc(unit_number: i16, row_x: i16) -> DockLocation {
    let (row, place) = row_and_place(unit_number);
    let y = match row {
        0 => Some(FIRST_ROW_Y),
        1 => Some(SECOND_ROW_Y),
        _ => None,
    };
    DockLocation {
        row,
        x: place.wrapping_mul(UNIT_SPACING).wrapping_add(row_x),
        y,
        width: UNIT_SIZE,
        height: UNIT_SIZE,
    }
}

fn row_and_place(unit_number: i16) -> (i16, i16) {
    if unit_number < FIRST_ROW_UNIT_COUNT {
        return (0, unit_number);
    }
    let number_past_first_row = unit_number.wrapping_sub(FIRST_ROW_UNIT_COUNT);
    if number_past_first_row < SECOND_ROW_UNIT_COUNT {
        return (1, number_past_first_row);
    }
    (2, 0)
}
