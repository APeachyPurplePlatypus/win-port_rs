//! How strong a unit is on one side of a fight, and what the game notes about each side.

use crate::game::Game;
use crate::nation::has_father;
use crate::unit::{Specialty, UnitKind};
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET, DEFENCE_OFFSET};

pub const ATTACKING_SIDE: usize = 0;
pub const DEFENDING_SIDE: usize = 1;

pub const ATTACKS_FLAG: i16 = 0x0001;
pub const VETERAN_FLAG: i16 = 0x0002;
pub const CARRIES_CARGO_FLAG: i16 = 0x0004;
pub const TIRED_FLAG: i16 = 0x0100;
/// The side is a colonist whose speciality is named in place of its kind.
pub const SPECIALIST_FLAG: i16 = 0x0200;
pub const MUSKETS_TAKEN_UP_FLAG: i16 = 0x0400;
pub const ARTILLERY_IN_THE_OPEN_FLAG: i16 = 0x0800;
pub const SPANISH_CONQUEST_FLAG: i16 = 0x1000;
pub const DRAKE_FLAG: i16 = 0x4000;
pub const BOMBARDS_FLAG: i16 = 0x8000_u16 as i16;

pub const ARTILLERY_AGAINST_RAID_FLAG: i16 = 0x0001;
pub const TORY_UNREST_FLAG: i16 = 0x0002;
pub const REBEL_UNREST_FLAG: i16 = 0x0004;
pub const EXHAUSTED_FLAG: i16 = 0x0008;

/// What the game remembers about the attacker and the defender for its combat report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatSides {
    /// The bonuses and penalties that applied to each side, one bit each.
    pub flags: [i16; 2],
    /// More of them, in a second word.
    pub second_flags: [i16; 2],
    /// Each side's strength before any bonus.
    pub base_strengths: [i16; 2],
    /// The terrain's defence when it did not apply to the defender, for the report to say so.
    pub unused_terrain_defence: i16,
    /// The native settlement and the colony last defended.
    pub defending_settlement: i16,
    pub defending_colony: i16,
}

impl CombatSides {
    pub const NOTHING_NOTED: CombatSides = CombatSides {
        flags: [0; 2],
        second_flags: [0; 2],
        base_strengths: [0; 2],
        unused_terrain_defence: 0,
        defending_settlement: 0,
        defending_colony: 0,
    };
}

const FRANCIS_DRAKE: i16 = 13;
const WEAKENED_ARTILLERY_FLAG: u8 = 0x80;
const WEAKENED_ARTILLERY_PENALTY: i16 = 2;
/// Strengths are worked out in eighths of a point.
const EIGHTHS_SHIFT: u32 = 3;

fn half_again(strength: i16) -> i16 {
    strength.wrapping_add(strength >> 1)
}

/// The original's `get_combat`: a unit's strength in eighths for one side of a fight. It
/// notes the base strength and each bonus that applied against that side, adding to the
/// flags already there.
pub fn get_combat(game: &mut Game, unit_index: i16, is_attacking: bool) -> i16 {
    let unit = game.units.records[unit_index as usize];
    let kind = unit.kind();
    let (side, strength_offset) = if is_attacking {
        (ATTACKING_SIDE, ATTACK_OFFSET)
    } else {
        (DEFENDING_SIDE, DEFENCE_OFFSET)
    };
    let mut noted_flags = if is_attacking { ATTACKS_FLAG } else { 0 };

    let strength_of_kind = unit_type_byte(&game.unit_types, kind, strength_offset, "get_combat");
    let mut base_strength = i16::from(strength_of_kind);
    let is_weakened_artillery =
        kind == UnitKind::ARTILLERY && unit.condition_flags() & WEAKENED_ARTILLERY_FLAG != 0;
    if is_weakened_artillery {
        base_strength -= WEAKENED_ARTILLERY_PENALTY;
    }

    let mut strength = base_strength << EIGHTHS_SHIFT;
    let is_armed_colonist = kind == UnitKind::SOLDIERS || kind == UnitKind::DRAGOONS;
    if is_armed_colonist && unit.specialty() == Specialty::SOLDIER {
        strength = half_again(strength);
        noted_flags |= VETERAN_FLAG;
    }
    let is_privateer_with_drake = kind == UnitKind::PRIVATEER
        && has_father(&game.nations, i16::from(unit.owner_nation()), FRANCIS_DRAKE);
    if is_privateer_with_drake {
        strength = half_again(strength);
        noted_flags |= DRAKE_FLAG;
    }
    if is_ship(kind) {
        strength = strength.wrapping_sub(i16::from(unit.cargo_count()));
        if unit.cargo_count() != 0 {
            noted_flags |= CARRIES_CARGO_FLAG;
        }
    }

    game.combat.flags[side] |= noted_flags;
    game.combat.base_strengths[side] = base_strength;
    strength
}
