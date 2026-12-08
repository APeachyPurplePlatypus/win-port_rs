//! The row of goods pictures the colony window puts together before it draws it.

pub const MOST_ROW_ENTRIES: usize = 9;

/// The entries of the row, each a kind of picture, how many of it to draw, and how many of
/// those to draw marked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProductionRow {
    pub kinds: [u16; MOST_ROW_ENTRIES],
    pub counts: [i16; MOST_ROW_ENTRIES],
    pub marked_counts: [i16; MOST_ROW_ENTRIES],
    pub entry_count: i16,
}

/// The original's `ResetMultiIcon`: starts the row over. The entries it held stay where
/// they are, past the count.
pub fn reset_multi_icon(row: &mut ProductionRow) {
    row.entry_count = 0;
}

/// The original's `AddMultiIcon`: adds an entry to the row, unless it has nothing to draw.
///
/// Panics for an entry past the row's nine: the original writes it over what follows the
/// row, and no caller has been shown to add that many.
pub fn add_multi_icon(row: &mut ProductionRow, kind: i16, count: i16, marked_count: i16) {
    if count == 0 && marked_count == 0 {
        return;
    }
    let entry = usize::try_from(row.entry_count)
        .ok()
        .filter(|entry| *entry < MOST_ROW_ENTRIES)
        .unwrap_or_else(|| {
            panic!(
                "AddMultiIcon would write entry {} of a row that holds {MOST_ROW_ENTRIES}",
                row.entry_count
            )
        });
    row.kinds[entry] = kind as u16;
    row.counts[entry] = count;
    row.marked_counts[entry] = marked_count;
    row.entry_count += 1;
}
