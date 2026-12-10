//! Checks the list of entries the encyclopedia shows, its filling and its sorting, against the
//! original.

use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::pedia_entries::{
    linked_list_pedia_entry_ctor, linked_list_pedia_entry_dtor, pedia_win_add_string,
    pedia_win_current_entry, pedia_win_empty_string_list, pedia_win_entry,
    pedia_win_fill_string_list, pedia_win_sort_entries, PediaEntries, PediaEntryRef,
};
use colonization_rules::text::TextPool;
use original_check::assert_matches_original;

const ENTRY_STEPS: usize = 24;
const WALKED_ENTRIES: usize = 32;
const SCRIPTS: usize = 3_000;
const NO_PLACE: i16 = -1;
/// Places and counts reach a little either side of the lists a script makes, which hold
/// at most `ENTRY_STEPS` entries.
const SMALLEST_PLACE: i16 = -3;
const PLACE_SPREAD: u32 = 30;

#[derive(Clone, Copy)]
enum Step {
    Add,
    Entry,
    Current,
    Empty,
    Choose,
    Count,
    Remake,
    Unmake,
}

/// The list's destructor is run only as a member's, not asked to let go of the list
/// itself, which the oracle's window holds in place.
///
/// The steps a script picks from, each as often as it appears, adding entries most.
const STEP_CHOICES: [Step; 14] = [
    Step::Add,
    Step::Add,
    Step::Add,
    Step::Add,
    Step::Entry,
    Step::Entry,
    Step::Current,
    Step::Current,
    Step::Empty,
    Step::Choose,
    Step::Count,
    Step::Count,
    Step::Remake,
    Step::Unmake,
];

struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % sides
    }

    fn place(&mut self) -> i16 {
        SMALLEST_PLACE + self.roll(PLACE_SPREAD) as i16
    }

    fn number(&mut self) -> i16 {
        self.roll(0x1_0000) as u16 as i16
    }
}

struct ScriptStep {
    step: Step,
    numbers: [i16; 3],
}

fn take_step(entries: &mut PediaEntries, script_step: &ScriptStep) -> Option<PediaEntryRef> {
    let [first, second, third] = script_step.numbers;
    match script_step.step {
        Step::Add => pedia_win_add_string(entries, first, second, third),
        Step::Entry => return pedia_win_entry(entries, first),
        Step::Current => return pedia_win_current_entry(entries),
        Step::Empty => pedia_win_empty_string_list(entries),
        Step::Choose => entries.chosen = first,
        Step::Count => entries.count = first,
        Step::Remake => entries.list = linked_list_pedia_entry_ctor(),
        Step::Unmake => linked_list_pedia_entry_dtor(&mut entries.list),
    }
    None
}

fn put_number_into(results: &mut Vec<u8>, number: i16) {
    results.extend_from_slice(&number.to_le_bytes());
}

fn put_entry_into(results: &mut Vec<u8>, entries: &PediaEntries, entry: Option<PediaEntryRef>) {
    let fields = entry.map(|entry| *entries.entry(entry));
    results.push(u8::from(fields.is_some()));
    let fields = fields.unwrap_or_default();
    for number in [fields.name, fields.category, fields.index] {
        put_number_into(results, number);
    }
}

fn put_window_into(results: &mut Vec<u8>, entries: &PediaEntries) {
    let list = &entries.list;
    let mut cursor_place = NO_PLACE;
    let mut item = list.first;
    for place in 0..WALKED_ENTRIES {
        let Some(item_ref) = item else {
            put_entry_into(results, entries, None);
            continue;
        };
        put_entry_into(results, entries, list.item(item_ref).value);
        if list.cur == item {
            cursor_place = place as i16;
        }
        item = list.item(item_ref).next;
    }
    put_number_into(results, cursor_place);
    put_number_into(results, entries.chosen);
    put_number_into(results, entries.count);
    put_number_into(results, entries.entries_held() as i16);
}

fn script(dice: &mut Dice) -> Vec<ScriptStep> {
    (0..ENTRY_STEPS)
        .map(|_| {
            let step = STEP_CHOICES[dice.roll(STEP_CHOICES.len() as u32) as usize];
            let numbers = match step {
                Step::Add => [dice.number(), dice.number(), dice.number()],
                _ => [dice.place(), 0, 0],
            };
            ScriptStep { step, numbers }
        })
        .collect()
}

#[test]
fn pedia_entries_match_the_original() {
    let mut dice = Dice(0x9ed1a);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..SCRIPTS {
        let mut entries = PediaEntries::new();
        for script_step in script(&mut dice) {
            put_number_into(&mut oracle_input, script_step.step as i16);
            for number in script_step.numbers {
                put_number_into(&mut oracle_input, number);
            }
            let answer = take_step(&mut entries, &script_step);
            put_entry_into(&mut ported_results, &entries, answer);
            put_window_into(&mut ported_results, &entries);
        }
    }
    assert_matches_original("PediaEntries", &oracle_input, &ported_results);
}

const SORTED_ENTRIES: usize = 12;
const POOL_BYTES: usize = 160;
const SORT_CASES: usize = 3_000;
const STORED_TEXTS: i16 = 14;
const LONGEST_NAME: u32 = 7;
const FEATURE_FOREST: usize = 0;
const TERRAIN_CATEGORY: i16 = 2;
/// The characters names are made of: letters of both cases, and the space, apostrophe,
/// hyphen and digit that come before every letter in either case.
const NAME_CHARACTERS: &[u8] = b"AaBbcCdE ' -7";

fn stored_texts(dice: &mut Dice) -> [u8; POOL_BYTES] {
    let mut pool = [0u8; POOL_BYTES];
    let mut end = 0;
    for _ in 0..STORED_TEXTS {
        for _ in 0..dice.roll(LONGEST_NAME + 1) {
            pool[end] = NAME_CHARACTERS[dice.roll(NAME_CHARACTERS.len() as u32) as usize];
            end += 1;
        }
        end += 1;
    }
    pool
}

fn game_with_texts(pool: &[u8], forest_word: i16) -> Game {
    let mut game = Game::blank();
    game.text_pool = TextPool {
        heap: Heap::locked_over(pool.to_vec()),
        count: STORED_TEXTS,
        ..TextPool::empty()
    };
    game.feature_words[FEATURE_FOREST] = forest_word;
    game
}

/// An entry named by any stored text; a third are forested kinds of terrain, named with
/// the word for a forest after them.
fn sorted_entry(dice: &mut Dice) -> [i16; 3] {
    let name = dice.roll(STORED_TEXTS as u32) as i16;
    let is_forested = dice.roll(3) == 0;
    let category = if is_forested {
        TERRAIN_CATEGORY
    } else {
        dice.roll(5) as i16
    };
    let index = 6 + dice.roll(12) as i16;
    [name, category, index]
}

fn sorted(game: &mut Game, listed: &[[i16; 3]]) -> PediaEntries {
    let mut entries = PediaEntries::new();
    for &[name, category, index] in listed {
        pedia_win_add_string(&mut entries, name, category, index);
    }
    entries.count = listed.len() as i16;
    pedia_win_sort_entries(game, &mut entries);
    entries
}

/// Lists of none to twelve entries, named by texts that tie, that end inside one another
/// and that differ only in case.
///
/// Left out: names that differ first by a character whose order the original's
/// comparison is not known for, which the port refuses, as the test after this one shows.
#[test]
fn pedia_win_sort_entries_matches_the_original() {
    let mut dice = Dice(0x50_47);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..SORT_CASES {
        let pool = stored_texts(&mut dice);
        let forest_word = dice.roll(STORED_TEXTS as u32) as i16;
        let listed_count = dice.roll(SORTED_ENTRIES as u32 + 1) as usize;
        let given: [[i16; 3]; SORTED_ENTRIES] = std::array::from_fn(|_| sorted_entry(&mut dice));

        oracle_input.extend_from_slice(&pool);
        for number in [STORED_TEXTS, forest_word, listed_count as i16] {
            put_number_into(&mut oracle_input, number);
        }
        for number in given.as_flattened() {
            put_number_into(&mut oracle_input, *number);
        }

        let mut game = game_with_texts(&pool, forest_word);
        let entries = sorted(&mut game, &given[..listed_count]);
        let mut entry = entries.list.first;
        while let Some(item) = entry {
            let held = entries.entry(
                entries
                    .list
                    .item(item)
                    .value
                    .expect("each item holds an entry"),
            );
            for number in [held.name, held.category, held.index] {
                put_number_into(&mut ported_results, number);
            }
            entry = entries.list.item(item).next;
        }
        ported_results.extend_from_slice(&game.display_name);
    }
    assert_matches_original("PediaWin_SortEntries", &oracle_input, &ported_results);
}

fn sorted_names(names: &[&[u8]]) {
    let pool: Vec<u8> = names
        .iter()
        .flat_map(|name| name.iter().copied().chain([0]))
        .collect();
    let mut game = game_with_texts(&pool, 0);
    game.text_pool.count = names.len() as i16;
    let listed: Vec<[i16; 3]> = (0..names.len() as i16).map(|name| [name, 0, 0]).collect();
    sorted(&mut game, &listed);
}

#[test]
#[should_panic(expected = "PediaWin_SortEntries compares bytes 0x5f and 0x61")]
fn a_name_differing_first_by_a_character_between_the_cases_is_refused() {
    sorted_names(&[b"Ca", b"C_"]);
}

#[test]
#[should_panic(expected = "PediaWin_SortEntries compares bytes 0xe9 and 0x00")]
fn a_name_differing_first_by_a_character_past_0x7f_is_refused() {
    sorted_names(&[b"Ca", b"Ca\xe9"]);
}

#[test]
#[should_panic(expected = "PediaWin_SortEntries counts 3 entries and lists 2")]
fn a_count_above_the_entries_listed_is_refused() {
    let mut game = game_with_texts(b"a\0", 0);
    let mut entries = PediaEntries::new();
    pedia_win_add_string(&mut entries, 0, 0, 0);
    pedia_win_add_string(&mut entries, 0, 0, 0);
    entries.count = 3;
    pedia_win_sort_entries(&mut game, &mut entries);
}

const FILL_CASES: usize = 2_000;
const FILLED_GOODS: usize = 16;
const FILLED_UNIT_TYPES: usize = 0x17;
const FILLED_TERRAIN_KINDS: usize = 0x1d;
const FILLED_SPECIALTIES: usize = 0x1c;
const FILLED_BUILDINGS: usize = 0x2a;
const FILLED_FATHERS: usize = 25;
const FILLED_CONCEPTS: usize = 30;
/// The groups of entries, and one on each side of them, which lists nothing.
const SMALLEST_GROUP: i16 = -1;
const GROUP_SPREAD: u32 = 9;
const NO_ENTRY_WANTED: i16 = -1;

/// The names of every table the encyclopedia lists, in the order the oracle reads them.
struct GroupNames {
    goods: [i16; FILLED_GOODS],
    unit_types: [i16; FILLED_UNIT_TYPES],
    terrain_kinds: [i16; FILLED_TERRAIN_KINDS],
    specialties: [i16; FILLED_SPECIALTIES],
    buildings: [i16; FILLED_BUILDINGS],
    fathers: [i16; FILLED_FATHERS],
    concepts: [i16; FILLED_CONCEPTS],
}

impl GroupNames {
    /// Names drawn from the stored texts; a third of the buildings show the name of the one
    /// before them, as the levels of one building do.
    fn drawn(dice: &mut Dice) -> Self {
        let mut text = || dice.roll(STORED_TEXTS as u32) as i16;
        let goods = std::array::from_fn(|_| text());
        let unit_types = std::array::from_fn(|_| text());
        let terrain_kinds = std::array::from_fn(|_| text());
        let specialties = std::array::from_fn(|_| text());
        let fathers = std::array::from_fn(|_| text());
        let concepts = std::array::from_fn(|_| text());
        let mut buildings = [0; FILLED_BUILDINGS];
        for building in 0..FILLED_BUILDINGS {
            let repeats_the_one_before = building > 0 && dice.roll(3) == 0;
            buildings[building] = if repeats_the_one_before {
                buildings[building - 1]
            } else {
                dice.roll(STORED_TEXTS as u32) as i16
            };
        }
        Self {
            goods,
            unit_types,
            terrain_kinds,
            specialties,
            buildings,
            fathers,
            concepts,
        }
    }

    fn all(&self) -> impl Iterator<Item = i16> + '_ {
        self.goods
            .iter()
            .chain(&self.unit_types)
            .chain(&self.terrain_kinds)
            .chain(&self.specialties)
            .chain(&self.buildings)
            .chain(&self.fathers)
            .chain(&self.concepts)
            .copied()
    }

    fn put_into(&self, game: &mut Game) {
        game.goods_name_words[..FILLED_GOODS].copy_from_slice(&self.goods);
        let name_bytes = |name: &i16| name.to_le_bytes();
        for (record, name) in game.unit_types.iter_mut().zip(&self.unit_types) {
            record.0[..2].copy_from_slice(&name_bytes(name));
        }
        for (record, name) in game.terrain_facts.iter_mut().zip(&self.terrain_kinds) {
            record.0[..2].copy_from_slice(&name_bytes(name));
        }
        for (record, name) in game.specialties.iter_mut().zip(&self.specialties) {
            record.0[..2].copy_from_slice(&name_bytes(name));
        }
        for (record, name) in game.buildings.iter_mut().zip(&self.buildings) {
            record.0[..2].copy_from_slice(&name_bytes(name));
        }
        for (record, name) in game.fathers.iter_mut().zip(&self.fathers) {
            record.0[..2].copy_from_slice(&name_bytes(name));
        }
        game.pedia_words = self.concepts;
    }
}

fn filled(
    game: &mut Game,
    group: i16,
    wanted: i16,
    chosen: i16,
    stale_entries: i16,
) -> PediaEntries {
    let mut entries = PediaEntries::new();
    for place in 0..stale_entries {
        pedia_win_add_string(&mut entries, STALE_NAME, STALE_GROUP, place);
    }
    entries.wanted = wanted;
    entries.chosen = chosen;
    pedia_win_fill_string_list(game, &mut entries, group);
    entries
}

fn put_listed_entries_into(results: &mut Vec<u8>, entries: &PediaEntries) {
    let mut entry = entries.list.first;
    while let Some(item) = entry {
        let held = entries.entry(
            entries
                .list
                .item(item)
                .value
                .expect("each item holds an entry"),
        );
        for number in [held.name, held.category, held.index] {
            put_number_into(results, number);
        }
        entry = entries.list.item(item).next;
    }
}

/// No entry wanted a quarter of the time; otherwise the place of an entry the group lists.
fn wanted_entry(dice: &mut Dice, game: &Game, group: i16) -> i16 {
    let listed = filled(
        &mut game.clone(),
        group,
        NO_ENTRY_WANTED,
        NONE_CHOSEN_BEFORE,
        0,
    );
    if listed.count == 0 || dice.roll(4) == 0 {
        return NO_ENTRY_WANTED;
    }
    let place = dice.roll(listed.count as u32) as i16;
    let mut probe = listed;
    let entry = pedia_win_entry(&mut probe, place).expect("a place below the count is listed");
    probe.entry(entry).index
}

const NONE_CHOSEN_BEFORE: i16 = -1;
/// Entries listed before the list is filled, which filling it lets go of.
const STALE_NAME: i16 = 0;
const STALE_GROUP: i16 = 9;
const MOST_STALE_ENTRIES: u32 = 3;

/// Every group and one on each side; all numbers of concepts and some past either end;
/// buildings that repeat the name of the one before; an entry wanted or not; none to three
/// entries listed before.
///
/// Left out: a wanted entry the group does not list, which the original reads through a
/// null pointer and the port refuses (B78), and more concepts than the table holds, which
/// the original reads past it and the port refuses.
#[test]
fn pedia_win_fill_string_list_matches_the_original() {
    let mut dice = Dice(0xf111);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..FILL_CASES {
        let pool = stored_texts(&mut dice);
        let group = SMALLEST_GROUP + dice.roll(GROUP_SPREAD) as i16;
        let concepts = dice.roll(FILLED_CONCEPTS as u32 + 3) as i16 - 2;
        let chosen = dice.place();
        let names = GroupNames::drawn(&mut dice);
        let mut game = game_with_texts(&pool, 0);
        names.put_into(&mut game);
        game.pedia_count = concepts;
        let wanted = wanted_entry(&mut dice, &game, group);
        let stale_entries = dice.roll(MOST_STALE_ENTRIES + 1) as i16;

        oracle_input.extend_from_slice(&pool);
        for number in [STORED_TEXTS, group, wanted, chosen, concepts, stale_entries]
            .into_iter()
            .chain(names.all())
        {
            put_number_into(&mut oracle_input, number);
        }

        let entries = filled(&mut game, group, wanted, chosen, stale_entries);
        put_number_into(&mut ported_results, entries.count);
        put_number_into(&mut ported_results, entries.chosen);
        put_listed_entries_into(&mut ported_results, &entries);
        ported_results.extend_from_slice(&game.display_name);
    }
    assert_matches_original("PediaWin_FillStringList", &oracle_input, &ported_results);
}

#[test]
#[should_panic(
    expected = "PediaWin_FillStringList reads the entry past the end of the list for the wanted place 99"
)]
fn a_wanted_entry_the_group_does_not_list_is_refused() {
    let mut game = game_with_texts(b"a\0", 0);
    filled(&mut game, 0, 99, NONE_CHOSEN_BEFORE, 0);
}

#[test]
#[should_panic(expected = "PediaWin_FillStringList reads word 30 of a table that holds 30")]
fn more_concepts_than_the_table_holds_are_refused() {
    let mut game = game_with_texts(b"a\0", 0);
    game.pedia_count = 31;
    filled(&mut game, 6, NO_ENTRY_WANTED, NONE_CHOSEN_BEFORE, 0);
}
