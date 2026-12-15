//! How strong a colony's defence looks to the Crown: its muskets, its armed units and its walls.

use crate::arithmetic::max_int_1038_86a6;
use crate::cash_flow::stock_of_current_colony;
use crate::colony_facts::has_building;
use crate::combat_strength::get_combat;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::unit_chain::next_unit;
use crate::unit_facts::is_ship;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "get_strength";
const MUSKETS: i16 = 15;
const FORT: i16 = 1;
const FORTRESS: i16 = 2;
const LEAST_STRENGTH: i16 = 1;
/// Muskets in store count a point for every hundred, rounded to the nearest hundred.
const MUSKETS_PER_POINT: i16 = 100;
const MUSKETS_ROUNDING: i16 = 50;
/// A unit counts a sixteenth of its attack, which is given in eighths of a point.
const UNIT_ATTACK_SHIFT: u32 = 4;

/// The original's `get_strength`: the current colony's strength against an attack, counting
/// its muskets in store and every unit on its square other than ships, doubled behind a
/// fortress and half as much again behind a fort; never below one.
pub fn get_strength(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let muskets = stock_of_current_colony(game, MUSKETS, ROUTINE);
    let mut strength =
        LEAST_STRENGTH.wrapping_add(muskets.wrapping_add(MUSKETS_ROUNDING) / MUSKETS_PER_POINT);
    let colony = &game.colonies[game.current.colony_record];
    let (x, y) = (i16::from(colony.x()), i16::from(colony.y()));
    let mut unit_index = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit_index >= 0 {
        if !is_ship(game.units.records[unit_index as usize].kind()) {
            let attack = get_combat(game, unit_index, true);
            strength = strength.wrapping_add(attack >> UNIT_ATTACK_SHIFT);
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    strength = strengthened_by_walls(game, strength);
    max_int_1038_86a6(LEAST_STRENGTH, strength)
}

fn strengthened_by_walls(game: &Game, strength: i16) -> i16 {
    if has_building(game, FORTRESS) != 0 {
        return strength.wrapping_mul(2);
    }
    if has_building(game, FORT) != 0 {
        return strength.wrapping_mul(2).wrapping_add(strength) >> 1;
    }
    strength
}
