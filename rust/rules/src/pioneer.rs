//! A pioneer's tools.

use crate::host::MessageBoard;
use crate::nation::{is_played_by_human, EuropeanControls};
use crate::unit::{Specialty, Unit, UnitKind};
use crate::unit_table::UnitTable;

pub const TOOLS_PER_JOB: u8 = 20;

const USED_UP_TOOLS_TEXT_KEY: &str = "USEDUPTOOLS";
const USED_UP_TOOLS_MESSAGE_ARGUMENT: i16 = 3;

/// The original's `use_tools`: one finished job costs the unit 20 tools, and a unit left with
/// fewer than 20 stops being a pioneer.
pub fn use_tools(
    units: &mut UnitTable,
    controls: &EuropeanControls,
    unit_index: usize,
    messages: &mut dyn MessageBoard,
) {
    let unit = &mut units.records[unit_index];
    // BUG(1995) A3: the tools byte wraps below zero, so 10 tools become 246.
    // BUG(1995) A2: no test for the throwaway unit, which this can turn into a real colonist.
    let tools_after_job = unit.tools().wrapping_sub(TOOLS_PER_JOB);
    unit.set_tools(tools_after_job);
    if tools_after_job >= TOOLS_PER_JOB {
        return;
    }
    unit.set_tools(0);
    unit.set_kind(kind_without_tools(unit));
    if is_played_by_human(unit.owner_nation(), controls) {
        messages.show_message(USED_UP_TOOLS_TEXT_KEY, USED_UP_TOOLS_MESSAGE_ARGUMENT);
    }
}

fn kind_without_tools(unit: &Unit) -> UnitKind {
    if unit.specialty() == Specialty::MISSIONARY {
        UnitKind::MISSIONARIES
    } else {
        UnitKind::COLONISTS
    }
}
