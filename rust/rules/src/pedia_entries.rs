//! The entries the encyclopedia lists, and which of them is chosen.

use std::cmp::Ordering;

use crate::game::Game;
use crate::named_lines::{pedia_win_pedia_name, PediaEntry};
use crate::vlist::{
    vlist_add_1060_693c, vlist_ctor, vlist_dtor, vlist_head_1060_68db, vlist_next_1060_68fb,
    vlist_remove, VList,
};

/// Where the encyclopedia keeps one of its entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PediaEntryRef(usize);

/// The encyclopedia's entries: each made on its own, as the original allocates them, and
/// listed in the order they are shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PediaEntries {
    made: Vec<Option<PediaEntry>>,
    pub list: VList<Option<PediaEntryRef>>,
    /// The place of the chosen entry in the list; negative for none.
    pub chosen: i16,
    /// How many entries the window counts as listed.
    pub count: i16,
}

impl PediaEntries {
    /// The encyclopedia's entries before any is listed.
    pub fn new(chosen: i16, count: i16) -> Self {
        Self {
            made: Vec::new(),
            list: linked_list_pedia_entry_ctor(),
            chosen,
            count,
        }
    }

    /// The entry kept at `entry`. Panics for one let go of, which the original would read
    /// from freed memory.
    pub fn entry(&self, entry: PediaEntryRef) -> &PediaEntry {
        self.made[entry.0].as_ref().unwrap_or_else(|| {
            panic!(
                "the encyclopedia reads its entry {} after letting it go",
                entry.0
            )
        })
    }

    /// How many of the entries made are not yet let go of.
    pub fn entries_held(&self) -> usize {
        self.made.iter().flatten().count()
    }

    fn make(&mut self, entry: PediaEntry) -> PediaEntryRef {
        self.made.push(Some(entry));
        PediaEntryRef(self.made.len() - 1)
    }

    fn swap(&mut self, one: PediaEntryRef, other: PediaEntryRef) {
        let one_entry = *self.entry(one);
        let other_entry = *self.entry(other);
        self.made[one.0] = Some(other_entry);
        self.made[other.0] = Some(one_entry);
    }

    fn let_go_of(&mut self, entry: PediaEntryRef) {
        self.made[entry.0]
            .take()
            .unwrap_or_else(|| panic!("the encyclopedia lets go of its entry {} twice", entry.0));
    }
}

/// The original's `LinkedList_PediaEntry_ctor`: an empty list of entries.
pub fn linked_list_pedia_entry_ctor() -> VList<Option<PediaEntryRef>> {
    vlist_ctor()
}

/// The original's `LinkedList_PediaEntry_dtor`: lets go of the list's items, not of the
/// entries they hold. The original also lets go of the list itself when asked to; here
/// whoever holds the list drops it.
pub fn linked_list_pedia_entry_dtor(list: &mut VList<Option<PediaEntryRef>>) {
    vlist_dtor(list);
}

/// The original's `PediaWin_AddString`: makes an entry of a stored text's number, the
/// group of entries it is in and its place in that group, and puts it at the end of the
/// list. The count of entries is left as it was.
pub fn pedia_win_add_string(entries: &mut PediaEntries, name: i16, category: i16, index: i16) {
    let made = entries.make(PediaEntry {
        name,
        category,
        index,
    });
    vlist_add_1060_693c(&mut entries.list, Some(made));
}

/// The original's `PediaWin_Entry`: the entry at a place in the list, or none at or past
/// the count of entries, or where the list ends sooner.
pub fn pedia_win_entry(entries: &mut PediaEntries, place: i16) -> Option<PediaEntryRef> {
    if entries.count <= place {
        return None;
    }
    let mut entry = vlist_head_1060_68db(&mut entries.list);
    let mut steps_left = place;
    while steps_left > 0 && entry.is_some() {
        entry = vlist_next_1060_68fb(&mut entries.list);
        steps_left -= 1;
    }
    entry
}

/// The original's `PediaWin_CurrentEntry`: the chosen entry, or none while none is chosen
/// or the list ends before it.
pub fn pedia_win_current_entry(entries: &mut PediaEntries) -> Option<PediaEntryRef> {
    if entries.chosen < 0 {
        return None;
    }
    let mut entry = vlist_head_1060_68db(&mut entries.list);
    for _ in 0..entries.chosen {
        entry = vlist_next_1060_68fb(&mut entries.list);
    }
    entry
}

/// The original's `PediaWin_EmptyStringList`: lets go of every entry, from the head, and
/// counts none.
pub fn pedia_win_empty_string_list(entries: &mut PediaEntries) {
    while let Some(entry) = vlist_head_1060_68db(&mut entries.list) {
        entries.let_go_of(entry);
        vlist_remove(&mut entries.list);
    }
    entries.count = 0;
}

/// The original's `PediaWin_SortEntries`: puts the entries in the order of the names the
/// encyclopedia shows for them, ignoring case. It sorts by choosing, for each place, the
/// first entry of least name from there on, and swaps what two entries hold rather than
/// moving them in the list. The name of the last entry it compares stays in
/// `game.display_name`.
///
/// Panics where the list holds other than `count` entries, which the original would read
/// or write past the room it makes for them, and where two names differ first by a
/// character whose order the original's comparison is not known for.
pub fn pedia_win_sort_entries(game: &mut Game, entries: &mut PediaEntries) {
    const ROUTINE: &str = "PediaWin_SortEntries";

    let listed = listed_entries(entries);
    if usize::try_from(entries.count) != Ok(listed.len()) {
        panic!(
            "{ROUTINE} counts {} entries and lists {}",
            entries.count,
            listed.len()
        );
    }
    for (place, &entry_at_place) in listed.iter().enumerate() {
        let mut least = entry_at_place;
        for &candidate in &listed[place + 1..] {
            let least_name = pedia_win_pedia_name(game, entries.entry(least)).to_vec();
            let candidate_name = pedia_win_pedia_name(game, entries.entry(candidate));
            if compare_ignoring_case(candidate_name, &least_name, ROUTINE) == Ordering::Less {
                least = candidate;
            }
        }
        if least != entry_at_place {
            entries.swap(entry_at_place, least);
        }
    }
}

fn listed_entries(entries: &mut PediaEntries) -> Vec<PediaEntryRef> {
    let mut listed = Vec::new();
    let mut entry = vlist_head_1060_68db(&mut entries.list);
    while let Some(listed_entry) = entry {
        listed.push(listed_entry);
        entry = vlist_next_1060_68fb(&mut entries.list);
    }
    listed
}

/// The order of two names as the original's run-time library gives it, ignoring the case
/// of letters. Its comparison folds letters to one case and compares bytes as numbers;
/// which case, and whether bytes past 0x7f count as negative, is not known, so a first
/// difference that either would decide is refused.
fn compare_ignoring_case(one: &[u8], other: &[u8], routine: &str) -> Ordering {
    let ended = std::iter::once(0);
    for (one_byte, other_byte) in one
        .iter()
        .copied()
        .chain(ended.clone())
        .zip(other.iter().copied().chain(ended))
    {
        let order = one_byte
            .to_ascii_lowercase()
            .cmp(&other_byte.to_ascii_lowercase());
        if order == Ordering::Equal {
            continue;
        }
        if has_unknown_order(one_byte, other_byte) {
            panic!(
                "{routine} compares bytes {one_byte:#04x} and {other_byte:#04x}, whose order \
                 the original's comparison is not known for"
            );
        }
        return order;
    }
    Ordering::Equal
}

/// Whether two bytes would be ordered differently by a comparison that folds letters to
/// capitals than by one that folds them to small letters, or by one that counts bytes past
/// 0x7f as negative than by one that does not.
fn has_unknown_order(one: u8, other: u8) -> bool {
    const BETWEEN_THE_CASES: std::ops::RangeInclusive<u8> = b'['..=b'`';
    let is_between_cases_against_a_letter = |between: u8, letter: u8| {
        BETWEEN_THE_CASES.contains(&between) && letter.is_ascii_alphabetic()
    };
    one.is_ascii() != other.is_ascii()
        || is_between_cases_against_a_letter(one, other)
        || is_between_cases_against_a_letter(other, one)
}
