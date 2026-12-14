//! The plans and the strategies the computer keeps for each European power.
//!
//! Both are tables of the same record with one row for each power: a short row of
//! strategies, which last, and a long row of plans, made afresh from the strategies and
//! kept with the most important first.

use crate::map::map_dist;
use crate::record::{table_byte, table_byte_mut, Record};

pub const PLAN_RECORD_BYTES: usize = 4;
const NATIONS_WITH_PLANS: usize = 4;
pub const STRATEGIES_OF_A_NATION: usize = 16;
pub const STRATEGY_COUNT: usize = NATIONS_WITH_PLANS * STRATEGIES_OF_A_NATION;
pub const PLANS_OF_A_NATION: usize = 64;
pub const PLAN_COUNT: usize = NATIONS_WITH_PLANS * PLANS_OF_A_NATION;

const X_OFFSET: usize = 0;
const Y_OFFSET: usize = 1;
const KIND_OFFSET: usize = 2;
const PRIORITY_OFFSET: usize = 3;
pub const NO_KIND: i8 = -1;
const NO_PRIORITY: i8 = 0;

/// Something the computer means to do at a square: the square, the kind of thing and how
/// much it matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan(pub [u8; PLAN_RECORD_BYTES]);

impl Record for Plan {
    const BYTE_COUNT: usize = PLAN_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Plan {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Plan {
    pub const BLANK: Plan = Plan([0; PLAN_RECORD_BYTES]);

    pub fn x(&self) -> i8 {
        self.0[X_OFFSET] as i8
    }

    pub fn y(&self) -> i8 {
        self.0[Y_OFFSET] as i8
    }

    /// What kind of thing is planned, -1 for an empty entry.
    pub fn kind(&self) -> i8 {
        self.0[KIND_OFFSET] as i8
    }

    /// How much the plan matters, more for more.
    pub fn priority(&self) -> i8 {
        self.0[PRIORITY_OFFSET] as i8
    }
}

/// Sixteen strategies for each European power, one power after another.
pub type StrategyTable = [Plan; STRATEGY_COUNT];
/// Sixty-four plans for each European power, one power after another.
pub type PlanTable = [Plan; PLAN_COUNT];

/// What one entry of either table holds. Every part is a signed byte.
#[derive(Clone, Copy)]
struct Entry {
    x: i8,
    y: i8,
    kind: i8,
    priority: i8,
}

impl Entry {
    fn is_of(&self, x: i16, y: i16, kind: i16) -> bool {
        self.x == x as i8 && self.y == y as i8 && self.kind == kind as i8
    }
}

/// Where an entry begins in a table that gives each nation `entries_of_a_nation` entries.
fn entry_position(entries_of_a_nation: usize, nation: i16, entry: i16) -> i32 {
    let entries_before = i32::from(nation) * entries_of_a_nation as i32 + i32::from(entry);
    entries_before * PLAN_RECORD_BYTES as i32
}

fn entry_at(table: &[Plan], position: i32, routine: &str) -> Entry {
    let byte = |offset: i32| table_byte(table, position + offset, routine) as i8;
    Entry {
        x: byte(0),
        y: byte(1),
        kind: byte(2),
        priority: byte(3),
    }
}

fn put_entry(table: &mut [Plan], position: i32, entry: Entry, routine: &str) {
    let bytes = [entry.x, entry.y, entry.kind, entry.priority];
    for (offset, byte) in bytes.into_iter().enumerate() {
        *table_byte_mut(table, position + offset as i32, routine) = byte as u8;
    }
}

/// Marks an entry as free for another use. Its square is left as it was.
fn empty_entry(table: &mut [Plan], position: i32, routine: &str) {
    *table_byte_mut(table, position + KIND_OFFSET as i32, routine) = NO_KIND as u8;
    *table_byte_mut(table, position + PRIORITY_OFFSET as i32, routine) = NO_PRIORITY as u8;
}

/// Moves every entry of a nation's row from `first` on up one place, losing the last.
fn open_gap(
    table: &mut [Plan],
    entries_of_a_nation: usize,
    nation: i16,
    first: i16,
    routine: &str,
) {
    let last_entry_moved = entries_of_a_nation as i16 - 2;
    for entry in (first..=last_entry_moved).rev() {
        let moved = entry_at(
            table,
            entry_position(entries_of_a_nation, nation, entry),
            routine,
        );
        let place_above = entry_position(entries_of_a_nation, nation, entry + 1);
        put_entry(table, place_above, moved, routine);
    }
}

/// The original's `clear_strategy_row`: empties every strategy of a European power.
pub fn clear_strategy_row(strategies: &mut StrategyTable, nation: i16) {
    for strategy in 0..STRATEGIES_OF_A_NATION as i16 {
        let position = entry_position(STRATEGIES_OF_A_NATION, nation, strategy);
        empty_entry(strategies, position, "clear_strategy_row");
    }
}

/// The original's `kill_strategy`: empties every strategy of a kind that a European power
/// has within a distance of a square. Only the low byte of the kind is compared.
pub fn kill_strategy(
    strategies: &mut StrategyTable,
    nation: i16,
    kind: i16,
    x: i16,
    y: i16,
    reach: i16,
) {
    const ROUTINE: &str = "kill_strategy";

    for strategy in 0..STRATEGIES_OF_A_NATION as i16 {
        let position = entry_position(STRATEGIES_OF_A_NATION, nation, strategy);
        let entry = entry_at(strategies, position, ROUTINE);
        if entry.kind != kind as i8 {
            continue;
        }
        let distance = map_dist(x, y, i16::from(entry.x), i16::from(entry.y));
        if distance <= reach {
            empty_entry(strategies, position, ROUTINE);
        }
    }
}

/// The original's `push_strategy`: makes room at a place in a European power's strategies
/// by moving the strategies from there on up one place. The last is lost.
pub fn push_strategy(strategies: &mut StrategyTable, nation: i16, place: i16) {
    open_gap(
        strategies,
        STRATEGIES_OF_A_NATION,
        nation,
        place,
        "push_strategy",
    );
}

/// The original's `kill_plan`: empties one plan of a European power.
pub fn kill_plan(plans: &mut PlanTable, nation: i16, plan: i16) {
    let position = entry_position(PLANS_OF_A_NATION, nation, plan);
    empty_entry(plans, position, "kill_plan");
}

/// The original's `push_plan`: makes room at a place in a European power's plans by moving
/// the plans from there on up one place. The last is lost.
pub fn push_plan(plans: &mut PlanTable, nation: i16, place: i16) {
    open_gap(plans, PLANS_OF_A_NATION, nation, place, "push_plan");
}

/// The original's `at_plan`: the highest priority among a European power's plans of a kind
/// for a square; nothing when it has none, or none that matters. Only the low bytes of the
/// square and the kind are compared.
pub fn at_plan(plans: &PlanTable, nation: i16, x: i16, y: i16, kind: i16) -> i16 {
    let mut highest_priority = NO_PRIORITY;
    for plan in 0..PLANS_OF_A_NATION as i16 {
        let position = entry_position(PLANS_OF_A_NATION, nation, plan);
        let entry = entry_at(plans, position, "at_plan");
        if entry.is_of(x, y, kind) && highest_priority <= entry.priority {
            highest_priority = entry.priority;
        }
    }
    i16::from(highest_priority)
}

/// Notes an entry in a nation's row, unless the row already has one of that kind for the
/// square that matters at least as much. The entry goes before the first that matters
/// less, or into the first empty place if that comes sooner, and the entries from there on
/// move up, the last being lost. Only the low byte of each number is kept.
fn add_entry(
    table: &mut [Plan],
    entries_of_a_nation: usize,
    nation: i16,
    new_entry: [i16; 4],
    routine: &str,
) {
    let [x, y, kind, priority] = new_entry;
    let entries_of_nation = 0..entries_of_a_nation as i16;
    let entry_of = |table: &[Plan], entry: i16| {
        entry_at(
            table,
            entry_position(entries_of_a_nation, nation, entry),
            routine,
        )
    };
    let is_already_noted = entries_of_nation.clone().any(|entry| {
        let noted = entry_of(table, entry);
        noted.is_of(x, y, kind) && noted.priority >= priority as i8
    });
    if is_already_noted {
        return;
    }
    let place_for_entry = entries_of_nation.clone().find(|entry| {
        let noted = entry_of(table, *entry);
        noted.priority < priority as i8 || noted.kind == NO_KIND
    });
    let Some(place) = place_for_entry else {
        return;
    };
    open_gap(table, entries_of_a_nation, nation, place, routine);
    let entry = Entry {
        x: x as i8,
        y: y as i8,
        kind: kind as i8,
        priority: priority as i8,
    };
    let position = entry_position(entries_of_a_nation, nation, place);
    put_entry(table, position, entry, routine);
}

/// The original's `add_plan`: notes a plan for a European power, unless it already has one
/// of that kind for the square that matters at least as much. The plan goes before the
/// first plan that matters less, or into the first empty place if that comes sooner, and
/// the plans from there on move up, the last being lost. Only the low byte of each number
/// is kept.
pub fn add_plan(plans: &mut PlanTable, nation: i16, x: i16, y: i16, kind: i16, priority: i16) {
    let plan = [x, y, kind, priority];
    add_entry(plans, PLANS_OF_A_NATION, nation, plan, "add_plan");
}

/// The original's `add_strategy`: notes a strategy for a European power, as [`add_plan`]
/// notes a plan.
pub fn add_strategy(
    strategies: &mut StrategyTable,
    nation: i16,
    x: i16,
    y: i16,
    kind: i16,
    priority: i16,
) {
    let strategy = [x, y, kind, priority];
    add_entry(
        strategies,
        STRATEGIES_OF_A_NATION,
        nation,
        strategy,
        "add_strategy",
    );
}

/// The original's `clear_plan`: empties a European power's plans and makes them afresh
/// from its strategies, leaving out the empty ones.
pub fn clear_plan(plans: &mut PlanTable, strategies: &StrategyTable, nation: i16) {
    for plan in 0..PLANS_OF_A_NATION as i16 {
        kill_plan(plans, nation, plan);
    }
    for strategy in 0..STRATEGIES_OF_A_NATION as i16 {
        let position = entry_position(STRATEGIES_OF_A_NATION, nation, strategy);
        let entry = entry_at(strategies, position, "clear_plan");
        if entry.kind < 0 {
            continue;
        }
        add_plan(
            plans,
            nation,
            i16::from(entry.x),
            i16::from(entry.y),
            i16::from(entry.kind),
            i16::from(entry.priority),
        );
    }
}

/// The original's `strategy_routine`: does nothing. The original reads the nation whose
/// view is shown and drops it; whatever it once reported is gone.
pub fn strategy_routine() {}
