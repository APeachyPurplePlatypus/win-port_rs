//! The computer's coarse map: one byte of marks for each block of squares.

/// How many columns of squares one cell of the sketch covers, as a shift.
const CELL_SHIFT: i16 = 2;
pub const SKETCH_COLUMNS: usize = 15;
pub const SKETCH_ROWS: usize = 18;

/// One byte of marks for each four-by-four block of the map, a column of blocks after
/// another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sketch(pub [[i8; SKETCH_ROWS]; SKETCH_COLUMNS]);

impl Sketch {
    pub const BLANK: Sketch = Sketch([[0; SKETCH_ROWS]; SKETCH_COLUMNS]);

    /// Adds marks to the cell that holds a square of the map. Panics, naming `routine`, for a
    /// square past the sketch.
    pub fn mark_square(&mut self, x: i16, y: i16, marks: i8, routine: &str) {
        let column = usize::try_from(x >> CELL_SHIFT).ok();
        let row = usize::try_from(y >> CELL_SHIFT).ok();
        let cell = column
            .zip(row)
            .and_then(|(column, row)| self.0.get_mut(column)?.get_mut(row));
        let Some(cell) = cell else {
            panic!("{routine} marks square ({x}, {y}), past the sketch");
        };
        *cell |= marks;
    }
}
