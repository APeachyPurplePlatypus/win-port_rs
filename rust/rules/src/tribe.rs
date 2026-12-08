//! The eight native tribes: their records and how angry they are.

use crate::record::{field_position, table_i16, Record};

pub const TRIBE_RECORD_BYTES: usize = 78;
pub const TRIBE_COUNT: usize = 8;

pub const LEVEL_OFFSET: usize = 2;
/// How many squares of its land the tribe has sold.
pub const LAND_SALES_OFFSET: usize = 5;
/// One byte per nation: the tribe's treaty with it.
pub const TREATIES_OFFSET: usize = 58;
const ANGER_OFFSET: usize = 70;
const ANGER_ENTRY_BYTES: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tribe(pub [u8; TRIBE_RECORD_BYTES]);

impl Record for Tribe {
    const BYTE_COUNT: usize = TRIBE_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Tribe {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Tribe {
    pub const BLANK: Tribe = Tribe([0; TRIBE_RECORD_BYTES]);
}

pub type TribeTable = [Tribe; TRIBE_COUNT];

/// The original's `pissed`: how angry a tribe is with a European nation.
pub fn pissed(tribes: &TribeTable, tribe: i16, nation: i16) -> i16 {
    let anger_entry = ANGER_OFFSET as i32 + i32::from(nation) * ANGER_ENTRY_BYTES as i32;
    table_i16(
        tribes,
        field_position::<Tribe>(tribe, 0) + anger_entry,
        "pissed",
    )
}

const CONTENT_BELOW: i16 = 25;
const RESTLESS_BELOW: i16 = 50;
const ANGRY_BELOW: i16 = 75;

/// The original's `piss_factor`: an anger figure as one of four levels, 0 (content) to 3.
pub fn piss_factor(anger: i16) -> i16 {
    if anger < CONTENT_BELOW {
        0
    } else if anger < RESTLESS_BELOW {
        1
    } else if anger < ANGRY_BELOW {
        2
    } else {
        3
    }
}
