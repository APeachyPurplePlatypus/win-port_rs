//! Which European power a native settlement feels most threatened by, and how much.

use crate::arithmetic::min_int_1038_8680;
use crate::colony::{self, Colony};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::{map_dist, on_map};
use crate::map_planes::{is_city, land_region_at, terrain_is_ocean};
use crate::map_searches::top_unit_in_square;
use crate::nation::{european_controls, has_father, is_played_by_human, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::settlement::Settlement;
use crate::unit::UnitKind;
use crate::unit_chain::next_unit;
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "village_anger";
const NATION_FRANCE: i16 = 1;
/// Pocahontas: the threat her power's colonies pose is halved.
const FATHER_POCAHONTAS: i16 = 16;
/// The squares around a settlement whose units it fears: the eight next to it and the
/// twelve beyond them.
const SQUARES_AROUND: usize = 20;
/// Units with an attack of one or none are not counted.
const LEAST_ATTACK_COUNTED: u8 = 2;
/// Colonies further away than this are not counted.
const FARTHEST_COLONY: i16 = 6;
const BUILDING_BIT_BYTES: usize = 6;
/// The buildings a colony may have before they count for or against it.
const BUILDINGS_UNCOUNTED: i16 = 8;
/// Colonists past this many count twice.
const COLONISTS_COUNTED_ONCE: i16 = 6;
/// Against a person's colonies, buildings count by a fraction that grows with the level of
/// difficulty: multiplied by the first number and divided by the second.
const BUILDING_WEIGHTS_BY_DIFFICULTY: [(i16, i16); 5] = [(1, 2), (3, 4), (1, 1), (3, 2), (2, 1)];
const UNWEIGHTED: (i16, i16) = (1, 1);
const NO_POWER: i16 = -1;
/// The low four bits of a settlement's mission byte: the power whose missionary lives there.
const MISSION_NATION_MASK: i8 = 0x0f;
/// The mission's missionary is an expert.
const EXPERT_MISSIONARY_FLAG: i8 = 0x10;

/// The power a settlement feels most threatened by, or -1 for none, and how strongly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Threat {
    pub power: i16,
    pub strength: i16,
}

/// The original's `village_anger`: the European power that most threatens a native
/// settlement. Each power's armed units within two squares count, halved in a colony and
/// again beyond the next square; each colony within six squares counts by its colonists, its
/// buildings and its distance, halved on other land, and with the units of its power added;
/// the threat of France and of a power with Pocahontas is halved. The strongest colony's
/// power is the threat, unless it is nought; a mission of another power doubles it or adds
/// a half, a mission of that power halves it or takes a quarter, by whether its missionary is
/// an expert.
pub fn village_anger(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    settlement_index: i16,
    fonts: PopupFonts,
) -> Threat {
    let settlement = *settlement_record(game, settlement_index);
    let x = i16::from(settlement.x());
    let y = i16::from(settlement.y());
    let forces = forces_around(game, host, controls, report, x, y, fonts);
    let level = tribe_level(game, settlement.owner());
    let region = land_region_at(game, x, y);
    let mut strength = 0;
    let mut strongest_colony = None;
    for colony_index in 0..game.header.colony_count() {
        let colony = colony_record(game, colony_index);
        let distance = map_dist(x, y, i16::from(colony.x()), i16::from(colony.y()));
        if distance > FARTHEST_COLONY {
            continue;
        }
        let colony_threat = colony_threat(game, colony, distance, level, region, &forces);
        if colony_threat > strength {
            strength = colony_threat;
            strongest_colony = Some(colony);
        }
    }
    let Some(colony) = strongest_colony else {
        return Threat {
            power: NO_POWER,
            strength,
        };
    };
    let power = i16::from(colony.nation());
    Threat {
        power,
        strength: weighed_by_mission(strength, settlement.mission(), power),
    }
}

/// The attack of each power's land units on the squares around a settlement.
fn forces_around(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> [i16; EUROPEAN_NATION_COUNT as usize] {
    let mut forces = [0i16; EUROPEAN_NATION_COUNT as usize];
    for square in 0..SQUARES_AROUND {
        let column_step = i16::from(game.steps.field_column_steps[square]);
        let row_step = i16::from(game.steps.field_row_steps[square]);
        let (around_x, around_y) = (column_step.wrapping_add(x), row_step.wrapping_add(y));
        if !on_map(game.map_size, around_x, around_y) || terrain_is_ocean(game, around_x, around_y)
        {
            continue;
        }
        let top = top_unit_in_square(game, host, controls, report, around_x, around_y, fonts);
        if top < 0 {
            continue;
        }
        let power = game.units.records[top as usize].owner_nation();
        if power >= EUROPEAN_NATION_COUNT {
            continue;
        }
        let mut force = attack_of_stack(game, top);
        if is_city(game, around_x, around_y) >= 0 {
            force >>= 1;
        }
        if column_step.abs() > 1 || row_step.abs() > 1 {
            force >>= 1;
        }
        let power_force = &mut forces[usize::from(power)];
        *power_force = power_force.wrapping_add(force);
    }
    forces
}

/// The attack of every land unit in a stack that attacks at all.
fn attack_of_stack(game: &Game, top: i16) -> i16 {
    let mut force: i16 = 0;
    let mut unit_index = top;
    while unit_index >= 0 {
        let kind = game.units.records[unit_index as usize].kind();
        unit_index = next_unit(&game.units, unit_index);
        if is_ship(kind) {
            continue;
        }
        let attack = attack_of(game, kind);
        if attack >= LEAST_ATTACK_COUNTED {
            force = force.wrapping_add(i16::from(attack));
        }
    }
    force
}

fn attack_of(game: &Game, kind: UnitKind) -> u8 {
    unit_type_byte(&game.unit_types, kind, ATTACK_OFFSET, ROUTINE)
}

fn colony_threat(
    game: &Game,
    colony: &Colony,
    distance: i16,
    level: i16,
    region: i16,
    forces: &[i16; EUROPEAN_NATION_COUNT as usize],
) -> i16 {
    let power = i16::from(colony.nation());
    let is_a_persons = is_played_by_human(colony.nation(), &european_controls(&game.nation_texts));
    let difficulty = i16::from(game.header.difficulty());
    let (difficulty_bonus, (multiplier, divisor)) = if is_a_persons {
        let weights = BUILDING_WEIGHTS_BY_DIFFICULTY
            .get(difficulty as usize)
            .copied()
            .unwrap_or(UNWEIGHTED);
        (difficulty, weights)
    } else {
        (0, UNWEIGHTED)
    };
    let buildings_weighed = building_count(colony).wrapping_mul(multiplier) / divisor;
    let bonus = difficulty_bonus + ((buildings_weighed - BUILDINGS_UNCOUNTED) >> 2);
    let colonists = i16::from(colony.population());
    let colonists_counted_once = min_int_1038_8680(colonists, COLONISTS_COUNTED_ONCE);
    let colonists_counted_twice = colonists - colonists_counted_once;
    let worth = min_int_1038_8680(colonists >> 1, level)
        + colonists_counted_twice * 2
        + colonists_counted_once
        + bonus;
    let mut threat = (worth * 2 - (distance + 1)) / (distance + 4);
    if region != land_region_at(game, i16::from(colony.x()), i16::from(colony.y())) {
        threat >>= 1;
    }
    let force = forces.get(power as usize).unwrap_or_else(|| {
        panic!("{ROUTINE} reads the force of power {power}, past the four it counts")
    });
    threat = threat.wrapping_add(*force);
    if power == NATION_FRANCE {
        threat >>= 1;
    }
    if has_father(&game.nations, power, FATHER_POCAHONTAS) {
        threat >>= 1;
    }
    threat
}

fn building_count(colony: &Colony) -> i16 {
    let building_bits = &colony.0[colony::BUILDING_BITS_OFFSET..][..BUILDING_BIT_BYTES];
    building_bits
        .iter()
        .map(|byte| byte.count_ones() as i16)
        .sum()
}

fn weighed_by_mission(strength: i16, mission: i8, power: i16) -> i16 {
    if mission < 0 {
        return strength;
    }
    let is_expert = mission & EXPERT_MISSIONARY_FLAG != 0;
    let is_the_powers = i16::from(mission & MISSION_NATION_MASK) == power;
    match (is_the_powers, is_expert) {
        (false, true) => strength.wrapping_mul(2),
        (false, false) => strength.wrapping_add(strength >> 1),
        (true, true) => strength >> 1,
        (true, false) => strength.wrapping_sub(strength >> 2),
    }
}

fn settlement_record(game: &Game, settlement_index: i16) -> &Settlement {
    game.settlements
        .get(settlement_index as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads settlement {settlement_index}, past the table"))
}

fn colony_record(game: &Game, colony_index: i16) -> &Colony {
    game.colonies
        .get(colony_index as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads colony {colony_index}, past the table"))
}

fn tribe_level(game: &Game, owner: u8) -> i16 {
    let tribe_index = i16::from(owner) - i16::from(EUROPEAN_NATION_COUNT);
    let tribe = game.tribes.get(tribe_index as usize).unwrap_or_else(|| {
        panic!("{ROUTINE} reads the level of tribe {tribe_index}, outside the tribe table")
    });
    i16::from(tribe.level())
}
