//! Counts the units of a stack: the stack on the current colony's square, and the current
//! power's stack in Europe, keeping the unit picked from each within the count.

use crate::arithmetic::min_int_1018_b329;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::top_unit_in_square;
use crate::numbered_units::{can_carry_cargo, europe_square, is_land_unit};
use crate::popup_text::PopupFonts;
use crate::unit::UnitKind;
use crate::unit_chain::next_unit;
use crate::unit_facts::is_colonist;
use crate::window_classes::ReportWindowParts;

/// The most colonists the colony screen counts on its square.
const MOST_COLONISTS_COUNTED: i16 = 50;
const FIRST_PICKED: i16 = 0;
/// The Europe screen's ship selections when no ship is picked.
const NO_SHIP_PICKED: i16 = 0;

/// The original's `reset_colony_units`: counts the units on the current colony's square, its
/// colonists and the units that cannot carry cargo, and picks the first unit that cannot
/// again where the one picked is no longer among them.
pub fn reset_colony_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    game.colony_square_colonists = 0;
    game.colony_square_units = 0;
    game.colony_square_non_carriers = 0;
    let colony = &game.colonies[game.current.colony_record];
    let (x, y) = (i16::from(colony.x()), i16::from(colony.y()));
    let first_unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    game.colony_square_first_unit = first_unit;
    let mut unit_index = first_unit;
    while unit_index >= 0 {
        if is_colonist(game, unit_index) {
            game.colony_square_colonists = game.colony_square_colonists.wrapping_add(1);
        }
        if !can_carry_cargo(game, unit_index) {
            game.colony_square_non_carriers = game.colony_square_non_carriers.wrapping_add(1);
        }
        game.colony_square_units = game.colony_square_units.wrapping_add(1);
        unit_index = next_unit(&game.units, unit_index);
    }
    game.colony_square_colonists =
        min_int_1018_b329(MOST_COLONISTS_COUNTED, game.colony_square_colonists);
    let non_carriers = game.colony_square_non_carriers;
    if non_carriers != 0 && game.colony_square_picked >= non_carriers {
        game.colony_square_picked = FIRST_PICKED;
    }
}

/// The original's `reset_europe_units`: counts the current power's units in Europe other
/// than ships, and picks the first again where the one picked is no longer among them.
pub fn reset_europe_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    game.europe_land_units = 0;
    let (x, y) = europe_square(game);
    let mut unit_index = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit_index >= 0 {
        if is_land_unit(game, unit_index) {
            game.europe_land_units = game.europe_land_units.wrapping_add(1);
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    let land_units = game.europe_land_units;
    if land_units != 0 && game.europe_land_picked >= land_units {
        game.europe_land_picked = FIRST_PICKED;
    }
}

/// What [`num_cargo_vessels`] counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CargoVessels {
    pub count: i16,
    /// Those of them damaged, an artillery's damage not counted.
    pub damaged: i16,
}

/// The original's `num_cargo_vessels`: how many of the current power's units in Europe can
/// carry cargo, and how many of those are damaged.
pub fn num_cargo_vessels(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> CargoVessels {
    let mut vessels = CargoVessels {
        count: 0,
        damaged: 0,
    };
    let (x, y) = europe_square(game);
    let mut unit_index = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit_index >= 0 {
        if can_carry_cargo(game, unit_index) {
            let unit = &game.units.records[unit_index as usize];
            if unit.is_damaged() && unit.kind() != UnitKind::ARTILLERY {
                vessels.damaged = vessels.damaged.wrapping_add(1);
            }
            vessels.count = vessels.count.wrapping_add(1);
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    vessels
}

/// The original's `compute_europe_parameters`: recounts the current power's ships in port and
/// the damaged ones among them, unpicks the ship picked, and recounts the units on the dock.
pub fn compute_europe_parameters(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let vessels = num_cargo_vessels(game, host, controls, report, fonts);
    game.ships_in_port = vessels.count;
    game.damaged_ships_in_port = vessels.damaged;
    game.europe_selected_ship = NO_SHIP_PICKED;
    game.europe_ship_highlight = NO_SHIP_PICKED;
    reset_europe_units(game, host, controls, report, fonts);
}

/// The original's `colony_cargo_units`: how many units on the current colony's square can
/// carry cargo, the wagon trains and ships the colony screen can load.
pub fn colony_cargo_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let colony = &game.colonies[game.current.colony_record];
    let (x, y) = (i16::from(colony.x()), i16::from(colony.y()));
    let mut carriers: i16 = 0;
    let mut unit_index = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit_index >= 0 {
        if can_carry_cargo(game, unit_index) {
            carriers = carriers.wrapping_add(1);
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    carriers
}
