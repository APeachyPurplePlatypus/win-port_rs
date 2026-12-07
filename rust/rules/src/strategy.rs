//! The strategies the computer keeps for each European power.

use crate::record::{field_position, table_byte_mut, Record};

pub const PLAN_RECORD_BYTES: usize = 4;
pub const STRATEGIES_OF_A_NATION: usize = 16;
const NATIONS_WITH_STRATEGIES: usize = 4;
pub const STRATEGY_COUNT: usize = NATIONS_WITH_STRATEGIES * STRATEGIES_OF_A_NATION;

const KIND_OFFSET: usize = 2;
const PRIORITY_OFFSET: usize = 3;
const NO_KIND: u8 = 0xff;
const NO_PRIORITY: u8 = 0;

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
}

/// Sixteen strategies for each European power, one power after another.
pub type StrategyTable = [Plan; STRATEGY_COUNT];

/// The original's `clear_strategy_row`: empties every strategy of a European power. Their
/// squares are left as they were.
pub fn clear_strategy_row(strategies: &mut StrategyTable, nation: i16) {
    const ROUTINE: &str = "clear_strategy_row";

    let bytes_of_a_nation = (STRATEGIES_OF_A_NATION * PLAN_RECORD_BYTES) as i32;
    let first_byte_of_nation = i32::from(nation) * bytes_of_a_nation;
    for strategy in 0..STRATEGIES_OF_A_NATION as i16 {
        let kind_position = first_byte_of_nation + field_position::<Plan>(strategy, KIND_OFFSET);
        let priority_position =
            first_byte_of_nation + field_position::<Plan>(strategy, PRIORITY_OFFSET);
        *table_byte_mut(strategies, kind_position, ROUTINE) = NO_KIND;
        *table_byte_mut(strategies, priority_position, ROUTINE) = NO_PRIORITY;
    }
}
