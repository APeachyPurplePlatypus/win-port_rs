//! Checks the list of entries the encyclopedia shows against the original's, step by step.

use colonization_rules::pedia_entries::{
    linked_list_pedia_entry_ctor, linked_list_pedia_entry_dtor, pedia_win_add_string,
    pedia_win_current_entry, pedia_win_empty_string_list, pedia_win_entry, PediaEntries,
    PediaEntryRef,
};
use original_check::assert_matches_original;

const ENTRY_STEPS: usize = 24;
const WALKED_ENTRIES: usize = 32;
const SCRIPTS: usize = 3_000;
const NO_PLACE: i16 = -1;
const NONE_CHOSEN: i16 = -1;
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
        let mut entries = PediaEntries::new(NONE_CHOSEN, 0);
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
