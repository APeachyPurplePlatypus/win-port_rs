//! Which nation next to a square threatens it.

use crate::control_chain::Controls;
use crate::directions::DIRECTION_COUNT;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{is_city, is_unit, terrain_is_ocean};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::unit_chain::next_unit;
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET};
use crate::village::menace;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "menaced";
const NOBODY: i16 = -1;
const NO_UNIT: i16 = -1;
const FIRST_TRIBE_NATION: i16 = 4;

/// The original's `menaced`: the first nation other than `nation` next to the square, in
/// the order of the directions, whose units or colony `menace` finds a threat, or -1. Only
/// neighbours of the square's own kind, land or water, are looked at, and at sea units
/// threaten only with an armed ship among them. The first European power found with a
/// colony is noted in `adjacent_colony_nation`.
#[allow(clippy::too_many_arguments)]
pub fn menaced(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    nation: i16,
    are_tribes_asked_about: i16,
    fonts: PopupFonts,
) -> i16 {
    let is_at_sea = terrain_is_ocean(game, x, y);
    game.adjacent_colony_nation = NOBODY;
    let mut threat = NOBODY;
    for direction in 0..DIRECTION_COUNT {
        if threat >= 0 {
            break;
        }
        let neighbour_x = i16::from(game.steps.column_steps[direction]).wrapping_add(x);
        let neighbour_y = i16::from(game.steps.row_steps[direction]).wrapping_add(y);
        if terrain_is_ocean(game, neighbour_x, neighbour_y) != is_at_sea {
            continue;
        }
        let units_owner = is_unit(game, neighbour_x, neighbour_y);
        if units_owner >= 0 && units_owner != nation {
            threat = threat_of_units(
                game,
                host,
                controls,
                report,
                (neighbour_x, neighbour_y),
                units_owner,
                nation,
                are_tribes_asked_about,
                fonts,
            );
        }
        let city_owner = is_city(game, neighbour_x, neighbour_y);
        if city_owner >= 0 && city_owner != nation {
            threat = menace(game, nation, city_owner, are_tribes_asked_about, NO_UNIT);
            if threat < FIRST_TRIBE_NATION && game.adjacent_colony_nation < 0 {
                game.adjacent_colony_nation = threat;
            }
        }
    }
    threat
}

/// Whether the units of a nation on a square threaten `nation`: a tribe's are judged by the
/// unit on top of them, and at sea only an armed ship among them threatens.
#[allow(clippy::too_many_arguments)]
fn threat_of_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    (x, y): (i16, i16),
    owner: i16,
    nation: i16,
    are_tribes_asked_about: i16,
    fonts: PopupFonts,
) -> i16 {
    let unit = match owner >= FIRST_TRIBE_NATION {
        true => top_unit_in_square(game, host, controls, report, x, y, fonts),
        false => NO_UNIT,
    };
    let threat = menace(game, nation, owner, are_tribes_asked_about, unit);
    let is_at_sea = terrain_is_ocean(game, x, y);
    if threat >= 0 && is_at_sea && !has_armed_ship(game, host, controls, report, x, y, fonts) {
        return NOBODY;
    }
    threat
}

/// Whether a ship of the stack on the square can attack.
fn has_armed_ship(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> bool {
    let mut unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit >= 0 {
        let kind = game.units.records[unit as usize].kind();
        if is_ship(kind) && unit_type_byte(&game.unit_types, kind, ATTACK_OFFSET, ROUTINE) != 0 {
            return true;
        }
        unit = next_unit(&game.units, unit);
    }
    false
}
