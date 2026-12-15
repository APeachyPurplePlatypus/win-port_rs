//! How hard the units of other powers press on the current colony.

use crate::arithmetic::max_int_1018_b34f;
use crate::control_chain::Controls;
use crate::diplomacy::get_treaty;
use crate::directions::DIRECTION_COUNT;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::top_unit_in_square;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::popup_text::PopupFonts;
use crate::stack::{stack_check, LAND_UNITS_THAT_ATTACK, STRENGTH_IN_ITS_ELEMENT};
use crate::window_classes::ReportWindowParts;

/// The bit of a treaty that says two nations are at peace.
const AT_PEACE: i16 = 0x40;
const NOBODY: i16 = -1;
/// Strength in its element is counted in eighths of a point.
const EIGHTHS_SHIFT: u32 = 3;

/// What [`siege_check`] counts around the current colony: land units that attack, on the
/// colony's square and the eight around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Siege {
    /// How many more the besiegers have than the colony's own power, or nought.
    pub besiegers_ahead_by: i16,
    /// The besieging power with the most on one square, the last of equals, or -1.
    pub strongest_besieger: i16,
    /// The colony's own power's, on the colony's square and around it.
    pub defenders: i16,
    /// The besiegers': the powers around the colony that are not at peace with it.
    pub besiegers: i16,
}

/// The original's `siege_check`: counts the land units that attack on the current colony's
/// square and the eight around it. Units of the colony's own power defend it; those of
/// another European power besiege it unless the colony's power is at peace with theirs; a
/// tribe's are not counted. Only the top unit of each square says whose its stack is.
pub fn siege_check(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> Siege {
    let colony = &game.colonies[game.current.colony_record];
    let (colony_x, colony_y) = (i16::from(colony.x()), i16::from(colony.y()));
    let colony_nation = i16::from(colony.nation());
    let mut siege = Siege {
        besiegers_ahead_by: 0,
        strongest_besieger: NOBODY,
        defenders: 0,
        besiegers: 0,
    };
    let top = top_unit_in_square(game, host, controls, report, colony_x, colony_y, fonts);
    if top >= 0 {
        siege.defenders = stack_check(game, top, LAND_UNITS_THAT_ATTACK);
    }
    let mut strongest = 0;
    for direction in 0..DIRECTION_COUNT {
        let x = colony_x.wrapping_add(i16::from(game.steps.column_steps[direction]));
        let y = colony_y.wrapping_add(i16::from(game.steps.row_steps[direction]));
        let top = top_unit_in_square(game, host, controls, report, x, y, fonts);
        if top < 0 {
            continue;
        }
        let nation = i16::from(game.units.records[top as usize].owner_nation());
        if nation >= i16::from(EUROPEAN_NATION_COUNT) {
            continue;
        }
        let strength = stack_check(game, top, LAND_UNITS_THAT_ATTACK);
        if nation == colony_nation {
            siege.defenders = siege.defenders.wrapping_add(strength);
            continue;
        }
        if get_treaty(&game.nations, &game.tribes, colony_nation, nation) & AT_PEACE != 0 {
            continue;
        }
        siege.besiegers = siege.besiegers.wrapping_add(strength);
        if strength >= strongest {
            strongest = strength;
            siege.strongest_besieger = nation;
        }
    }
    let difference = siege.besiegers.wrapping_sub(siege.defenders);
    siege.besiegers_ahead_by = max_int_1018_b34f(0, difference);
    siege
}

/// What [`siege_check_2`] counts of one power's units around the current colony.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerBeside {
    /// The strength in their element of the power's stacks around the colony, each
    /// stack's in whole points.
    pub strength: i16,
    /// The power, where the top unit of a stack around the colony is its, or -1.
    pub power_found: i16,
    /// The land units that attack on the colony's own square, whoever's they are.
    pub on_the_colony: i16,
    /// The power's land units that attack around the colony.
    pub beside: i16,
}

/// The original's `siege_check_2`: counts one power's stacks on the eight squares around
/// the current colony, the strength of each in its element and its land units that attack,
/// and the land units that attack on the colony's own square. Only the top unit of each
/// square says whose its stack is.
pub fn siege_check_2(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    power: i16,
    fonts: PopupFonts,
) -> PowerBeside {
    let colony = &game.colonies[game.current.colony_record];
    let (colony_x, colony_y) = (i16::from(colony.x()), i16::from(colony.y()));
    let mut counted = PowerBeside {
        strength: 0,
        power_found: NOBODY,
        on_the_colony: 0,
        beside: 0,
    };
    let top = top_unit_in_square(game, host, controls, report, colony_x, colony_y, fonts);
    if top >= 0 {
        counted.on_the_colony = stack_check(game, top, LAND_UNITS_THAT_ATTACK);
    }
    for direction in 0..DIRECTION_COUNT {
        let x = colony_x.wrapping_add(i16::from(game.steps.column_steps[direction]));
        let y = colony_y.wrapping_add(i16::from(game.steps.row_steps[direction]));
        let top = top_unit_in_square(game, host, controls, report, x, y, fonts);
        if top < 0 {
            continue;
        }
        let owner = i16::from(game.units.records[top as usize].owner_nation());
        if owner != power {
            continue;
        }
        let in_eighths = stack_check(game, top, STRENGTH_IN_ITS_ELEMENT);
        counted.strength = counted.strength.wrapping_add(in_eighths >> EIGHTHS_SHIFT);
        let attackers = stack_check(game, top, LAND_UNITS_THAT_ATTACK);
        counted.beside = counted.beside.wrapping_add(attackers);
        counted.power_found = power;
    }
    counted
}
