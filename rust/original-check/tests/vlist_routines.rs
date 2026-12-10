//! Checks the list that the game keeps values in against the original's, step by step.

use colonization_rules::vlist::{
    vlist_add, vlist_add_1060_693c, vlist_clear_list, vlist_count, vlist_ctor, vlist_dtor,
    vlist_head, vlist_head_1060_68db, vlist_insert, vlist_is_empty, vlist_next,
    vlist_next_1060_68fb, vlist_remove, VList,
};
use original_check::assert_matches_original;

const LIST_STEPS: usize = 24;
const WALKED_ITEMS: usize = 32;
const SCRIPTS: usize = 6_000;
const LINKED_WRONG_WAY_MARK: i16 = 0x4000;
const NO_PLACE: i16 = -1;
const NO_LAST_ITEM: i16 = -1;
/// Values stay small, so that the oracle's 32-bit pointers carry them unchanged, and include
/// the null value, which ends a count and a walk early.
const SMALLEST_VALUE: i16 = -3;
const VALUE_SPREAD: u32 = 40;

#[derive(Clone, Copy)]
enum Step {
    Add,
    Insert,
    Head,
    Next,
    Remove,
    Count,
    IsEmpty,
    Clear,
    Remake,
    Head1060,
    Next1060,
    Add1060,
}

/// The steps a script picks from, each as often as it appears, adding values most.
const STEP_CHOICES: [Step; 18] = [
    Step::Add,
    Step::Add,
    Step::Add,
    Step::Add1060,
    Step::Insert,
    Step::Insert,
    Step::Insert,
    Step::Head,
    Step::Head1060,
    Step::Next,
    Step::Next,
    Step::Next1060,
    Step::Remove,
    Step::Remove,
    Step::Count,
    Step::IsEmpty,
    Step::Clear,
    Step::Remake,
];

struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % sides
    }
}

fn step_number(step: Step) -> i16 {
    step as i16
}

fn take_step(list: &mut VList<i16>, step: Step, value: i16) -> i16 {
    match step {
        Step::Add => vlist_add(list, value),
        Step::Insert => vlist_insert(list, value),
        Step::Head => return vlist_head(list),
        Step::Next => return vlist_next(list),
        Step::Remove => vlist_remove(list),
        Step::Count => return vlist_count(list),
        Step::IsEmpty => return i16::from(vlist_is_empty(list)),
        Step::Clear => vlist_clear_list(list),
        Step::Remake => {
            vlist_dtor(list);
            *list = vlist_ctor();
        }
        Step::Head1060 => return vlist_head_1060_68db(list),
        Step::Next1060 => return vlist_next_1060_68fb(list),
        Step::Add1060 => vlist_add_1060_693c(list, value),
    }
    0
}

fn put_list_into(results: &mut Vec<u8>, list: &VList<i16>) {
    let mut walked = [0i16; WALKED_ITEMS];
    let mut cursor_place = NO_PLACE;
    let mut before = None;
    let mut item = list.first;
    for (place, walked_value) in walked.iter_mut().enumerate() {
        let Some(item_ref) = item else { break };
        let held = list.item(item_ref);
        *walked_value = held.value;
        if held.prev != before {
            *walked_value ^= LINKED_WRONG_WAY_MARK;
        }
        if list.cur == item {
            cursor_place = place as i16;
        }
        before = item;
        item = held.next;
    }

    let mut backwards: u16 = 0;
    let mut item = list.last;
    for place in 1..=WALKED_ITEMS as u16 {
        let Some(item_ref) = item else { break };
        let held = list.item(item_ref);
        backwards = backwards.wrapping_add((held.value as u16).wrapping_mul(place));
        item = held.prev;
    }

    let last_value = list.last.map_or(NO_LAST_ITEM, |last| list.item(last).value);
    for number in walked
        .into_iter()
        .chain([cursor_place, last_value, backwards as i16])
    {
        results.extend_from_slice(&number.to_le_bytes());
    }
}

fn scripts() -> Vec<[(Step, i16); LIST_STEPS]> {
    let mut dice = Dice(0x5eed);
    (0..SCRIPTS)
        .map(|_| {
            std::array::from_fn(|_| {
                let step = STEP_CHOICES[dice.roll(STEP_CHOICES.len() as u32) as usize];
                let value = SMALLEST_VALUE + dice.roll(VALUE_SPREAD) as i16;
                (step, value)
            })
        })
        .collect()
}

#[test]
fn vlist_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for script in scripts() {
        let mut list = vlist_ctor();
        for (step, value) in script {
            oracle_input.extend_from_slice(&step_number(step).to_le_bytes());
            oracle_input.extend_from_slice(&value.to_le_bytes());
            let answer = take_step(&mut list, step, value);
            ported_results.extend_from_slice(&answer.to_le_bytes());
            put_list_into(&mut ported_results, &list);
        }
        vlist_dtor(&mut list);
    }
    assert_matches_original("VList", &oracle_input, &ported_results);
}
