//! The entries the encyclopedia lists, and which of them is chosen.

use std::cmp::Ordering;

use crate::building::{self, Building};
use crate::colonist::{self, Specialty};
use crate::fathers::{self, Father, FATHER_COUNT};
use crate::game::Game;
use crate::market::GOODS_KIND_COUNT;
use crate::named_lines::{pedia_win_pedia_name, PediaEntry, DISPLAY_NAME_BYTES};
use crate::record::{field_position, table_i16, Record};
use crate::terrain::{self, TerrainFacts};
use crate::text::{say_string, terminated_text};
use crate::unit_type::{self, UnitType};
use crate::vlist::{
    vlist_add_1060_693c, vlist_count, vlist_ctor, vlist_dtor, vlist_head_1060_68db,
    vlist_next_1060_68fb, vlist_remove, VList,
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
    /// The place in its group of the entry to choose once the list is filled; -1 for none.
    pub wanted: i16,
    /// The page of the index shown, counted from 1.
    pub page: i16,
}

/// The place `chosen` holds while no entry is chosen.
pub const NONE_CHOSEN: i16 = -1;
/// The place `wanted` holds while no entry is wanted.
pub const NONE_WANTED: i16 = -1;
/// The page the index opens on.
pub const FIRST_PAGE: i16 = 1;
/// How many words name the encyclopedia's articles on the game's concepts.
pub const PEDIA_WORD_COUNT: usize = 30;

impl Default for PediaEntries {
    fn default() -> Self {
        Self::new()
    }
}

impl PediaEntries {
    /// The encyclopedia's entries before any is listed: none chosen and none wanted, on
    /// the index's first page.
    pub fn new() -> Self {
        Self {
            made: Vec::new(),
            list: linked_list_pedia_entry_ctor(),
            chosen: NONE_CHOSEN,
            count: 0,
            wanted: NONE_WANTED,
            page: FIRST_PAGE,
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

const GOODS_GROUP: i16 = 0;
const UNIT_GROUP: i16 = 1;
const TERRAIN_GROUP: i16 = 2;
const SPECIALTY_GROUP: i16 = 3;
const BUILDING_GROUP: i16 = 4;
const FATHER_GROUP: i16 = 5;
const CONCEPT_GROUP: i16 = 6;

const LISTED_UNIT_TYPES: i16 = 0x17;
const LISTED_TERRAIN_KINDS: i16 = 0x1d;
/// The terrain kinds that are not shown: the eight in the middle of the table.
const UNLISTED_TERRAIN_KINDS: std::ops::Range<i16> = 0x10..0x18;
const LISTED_SPECIALTIES: i16 = 0x1c;
const UNLISTED_SPECIALTY: i16 = 0x12;
const LISTED_BUILDINGS: i16 = 0x2a;
const UNLISTED_BUILDINGS: [i16; 2] = [0x1e, 0x1f];

/// The original's `PediaWin_FillStringList`: lists the entries of a group anew, sorted by
/// name, and chooses the wanted entry where there is one.
///
/// Panics where the wanted entry is not in the list, which the original reads through a
/// null pointer (B78).
pub fn pedia_win_fill_string_list(game: &mut Game, entries: &mut PediaEntries, group: i16) {
    pedia_win_empty_string_list(entries);
    for (index, name) in names_of_group(game, group) {
        pedia_win_add_string(entries, name, group, index);
    }
    entries.count = vlist_count(&mut entries.list);
    pedia_win_sort_entries(game, entries);
    if entries.wanted != NONE_WANTED {
        choose_wanted_entry(entries);
    }
}

/// Each entry of a group the encyclopedia lists: its place in the group and the stored
/// text of its name.
fn names_of_group(game: &Game, group: i16) -> Vec<(i16, i16)> {
    const ROUTINE: &str = "PediaWin_FillStringList";

    let named_in = |places: std::ops::Range<i16>, name_of: &dyn Fn(i16) -> i16| {
        places
            .map(|place| (place, name_of(place)))
            .collect::<Vec<_>>()
    };
    match group {
        GOODS_GROUP => named_in(0..GOODS_KIND_COUNT as i16, &|goods| {
            game.goods_name_words[goods as usize]
        }),
        UNIT_GROUP => named_in(0..LISTED_UNIT_TYPES, &|kind| {
            name_in::<UnitType>(&game.unit_types, kind, unit_type::NAME_OFFSET, ROUTINE)
        }),
        TERRAIN_GROUP => named_in(0..LISTED_TERRAIN_KINDS, &|kind| {
            name_in::<TerrainFacts>(&game.terrain_facts, kind, terrain::NAME_OFFSET, ROUTINE)
        })
        .into_iter()
        .filter(|(kind, _)| !UNLISTED_TERRAIN_KINDS.contains(kind))
        .collect(),
        SPECIALTY_GROUP => named_in(0..LISTED_SPECIALTIES, &|specialty| {
            name_in::<Specialty>(&game.specialties, specialty, colonist::NAME_OFFSET, ROUTINE)
        })
        .into_iter()
        .filter(|&(specialty, _)| specialty != UNLISTED_SPECIALTY)
        .collect(),
        BUILDING_GROUP => building_names(game, ROUTINE),
        FATHER_GROUP => named_in(0..FATHER_COUNT as i16, &|father| {
            name_in::<Father>(&game.fathers, father, fathers::NAME_OFFSET, ROUTINE)
        }),
        CONCEPT_GROUP => named_in(0..game.pedia_count.max(0), &|concept| {
            *game.pedia_words.get(concept as usize).unwrap_or_else(|| {
                panic!("{ROUTINE} reads word {concept} of a table that holds {PEDIA_WORD_COUNT}")
            })
        }),
        _ => Vec::new(),
    }
}

fn name_in<R: Record>(table: &[R], index: i16, name_offset: usize, routine: &str) -> i16 {
    table_i16(table, field_position::<R>(index, name_offset), routine)
}

/// The buildings, each listed once for all the levels that show the same name as the one
/// before it, less the two that are not shown.
fn building_names(game: &Game, routine: &str) -> Vec<(i16, i16)> {
    let mut listed = Vec::new();
    let mut name_before = [0u8; DISPLAY_NAME_BYTES];
    for building in 0..LISTED_BUILDINGS {
        let name = name_in::<Building>(&game.buildings, building, building::NAME_OFFSET, routine);
        let mut shown = [0u8; DISPLAY_NAME_BYTES];
        say_string(&mut shown, &game.text_pool, name);
        let is_the_name_before =
            terminated_text(&shown, 0, routine) == terminated_text(&name_before, 0, routine);
        if is_the_name_before || UNLISTED_BUILDINGS.contains(&building) {
            continue;
        }
        listed.push((building, name));
        name_before = shown;
    }
    listed
}

/// Chooses the first listed entry whose place in its group is the one wanted.
fn choose_wanted_entry(entries: &mut PediaEntries) {
    let mut place = 0;
    loop {
        let Some(entry) = pedia_win_entry(entries, place) else {
            // BUG(1995) B78: the original reads the place of a null entry past the list's end.
            panic!(
                "PediaWin_FillStringList reads the entry past the end of the list for the \
                 wanted place {}",
                entries.wanted
            );
        };
        if entries.entry(entry).index == entries.wanted {
            entries.chosen = place;
            return;
        }
        place += 1;
    }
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
