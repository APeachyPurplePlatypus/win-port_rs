//! The eight native tribes: their records and how angry they are.

use crate::record::{field_position, table_i16, write_table_i16, Record};

pub const TRIBE_RECORD_BYTES: usize = 78;
pub const TRIBE_COUNT: usize = 8;

pub const LEVEL_OFFSET: usize = 2;
pub const FLAGS_OFFSET: usize = 3;
/// The flag of a tribe that has been wiped out.
pub const DESTROYED_FLAG: u8 = 0x80;
/// How many squares of its land the tribe has sold.
pub const LAND_SALES_OFFSET: usize = 5;
/// One byte per nation: the tribe's treaty with it.
pub const TREATIES_OFFSET: usize = 58;
const MUSKETS_OFFSET: usize = 7;
const HORSE_HERDS_OFFSET: usize = 8;
const HORSES_OFFSET: usize = 10;
const SILVER_BASE_OFFSET: usize = 12;
const GOODS_DRIFT_OFFSET: usize = 14;
const GOODS_DRIFT_ENTRY_BYTES: usize = 2;
const GOODS_DRIFT_COUNT: usize = 16;
const MOOD_OFFSET: usize = 46;
const MOOD_ENTRY_BYTES: usize = 2;
const ANGER_OFFSET: usize = 70;
const ANGER_ENTRY_BYTES: usize = 2;
const X_OFFSET: usize = 0;
const Y_OFFSET: usize = 1;
const FIRST_UNNAMED_OFFSET: usize = 4;
const SECOND_UNNAMED_OFFSET: usize = 6;
const CALM_OFFSET: usize = 54;
const CALM_BYTES: usize = 4;
const TREATIES_BYTES: usize = 12;
/// Where a tribe stands before its capital is placed.
const FIRST_PLACE: u8 = 1;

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

    pub fn level(&self) -> u8 {
        self.0[LEVEL_OFFSET]
    }

    pub fn is_destroyed(&self) -> bool {
        self.0[FLAGS_OFFSET] & DESTROYED_FLAG != 0
    }

    pub fn mark_destroyed(&mut self) {
        self.0[FLAGS_OFFSET] |= DESTROYED_FLAG;
    }

    pub fn muskets(&self) -> i8 {
        self.0[MUSKETS_OFFSET] as i8
    }

    pub fn set_muskets(&mut self, muskets: i8) {
        self.0[MUSKETS_OFFSET] = muskets as u8;
    }

    pub fn horse_herds(&self) -> i8 {
        self.0[HORSE_HERDS_OFFSET] as i8
    }

    pub fn set_horse_herds(&mut self, horse_herds: i8) {
        self.0[HORSE_HERDS_OFFSET] = horse_herds as u8;
    }

    pub fn horses(&self) -> i16 {
        self.i16_at(HORSES_OFFSET)
    }

    pub fn set_horses(&mut self, horses: i16) {
        self.0[HORSES_OFFSET..][..2].copy_from_slice(&horses.to_le_bytes());
    }

    pub fn silver_base(&self) -> i16 {
        self.i16_at(SILVER_BASE_OFFSET)
    }

    /// How the tribe's trade in a kind of goods has drifted: above nought when it has
    /// plenty.
    pub fn goods_drift(&self, goods: usize) -> i16 {
        assert!(
            goods < GOODS_DRIFT_COUNT,
            "the tribe has no drift for goods {goods}"
        );
        self.i16_at(GOODS_DRIFT_OFFSET + goods * GOODS_DRIFT_ENTRY_BYTES)
    }

    pub fn set_goods_drift(&mut self, goods: usize, drift: i16) {
        assert!(
            goods < GOODS_DRIFT_COUNT,
            "the tribe has no drift for goods {goods}"
        );
        let offset = GOODS_DRIFT_OFFSET + goods * GOODS_DRIFT_ENTRY_BYTES;
        self.0[offset..][..2].copy_from_slice(&drift.to_le_bytes());
    }

    pub fn set_silver_base(&mut self, silver: i16) {
        self.set_i16_at(SILVER_BASE_OFFSET, silver);
    }

    /// How the tribe's calls on a European power last went: 1 once it made a demand, 2 once
    /// it was content.
    pub fn mood_toward(&self, nation: usize) -> i16 {
        self.i16_at(MOOD_OFFSET + nation * MOOD_ENTRY_BYTES)
    }

    pub fn set_mood_toward(&mut self, nation: usize, mood: i16) {
        self.set_i16_at(MOOD_OFFSET + nation * MOOD_ENTRY_BYTES, mood);
    }

    pub fn x(&self) -> u8 {
        self.0[X_OFFSET]
    }

    pub fn y(&self) -> u8 {
        self.0[Y_OFFSET]
    }

    /// Where the tribe's capital stands.
    pub fn set_place(&mut self, x: u8, y: u8) {
        self.0[X_OFFSET] = x;
        self.0[Y_OFFSET] = y;
    }

    /// Readies the tribe for a new game: its level from the game's table, its place at the
    /// map's corner, and no land sold, arms, horses, silver, calm, treaties or drift in its
    /// trade. Its flags, its moods and its anger are left as they are.
    pub fn start_afresh(&mut self, level: u8) {
        self.0[LEVEL_OFFSET] = level;
        self.set_place(FIRST_PLACE, FIRST_PLACE);
        for offset in [
            FIRST_UNNAMED_OFFSET,
            LAND_SALES_OFFSET,
            SECOND_UNNAMED_OFFSET,
            MUSKETS_OFFSET,
            HORSE_HERDS_OFFSET,
        ] {
            self.0[offset] = 0;
        }
        self.set_horses(0);
        self.set_silver_base(0);
        self.0[CALM_OFFSET..][..CALM_BYTES].fill(0);
        self.0[TREATIES_OFFSET..][..TREATIES_BYTES].fill(0);
        let drift_bytes = GOODS_DRIFT_COUNT * GOODS_DRIFT_ENTRY_BYTES;
        self.0[GOODS_DRIFT_OFFSET..][..drift_bytes].fill(0);
    }

    fn set_i16_at(&mut self, offset: usize, value: i16) {
        self.0[offset..][..2].copy_from_slice(&value.to_le_bytes());
    }

    fn i16_at(&self, offset: usize) -> i16 {
        i16::from_le_bytes([self.0[offset], self.0[offset + 1]])
    }
}

pub type TribeTable = [Tribe; TRIBE_COUNT];

/// The original's `pissed`: how angry a tribe is with a European nation.
pub fn pissed(tribes: &TribeTable, tribe: i16, nation: i16) -> i16 {
    table_i16(tribes, anger_position(tribe, nation), "pissed")
}

/// Sets how angry a tribe is with a European nation, where [`pissed`] reads it.
pub fn set_anger(tribes: &mut TribeTable, tribe: i16, nation: i16, anger: i16, writer: &str) {
    write_table_i16(tribes, anger_position(tribe, nation), anger, writer);
}

pub fn anger_position(tribe: i16, nation: i16) -> i32 {
    let anger_entry = ANGER_OFFSET as i32 + i32::from(nation) * ANGER_ENTRY_BYTES as i32;
    field_position::<Tribe>(tribe, 0) + anger_entry
}

pub const CONTENT_BELOW: i16 = 25;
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
