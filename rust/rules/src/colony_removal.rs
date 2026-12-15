//! Taking a colony off the map and renumbering everything that counted it.

use crate::colony::Colony;
use crate::colony_founding::SETTLEMENT_FEATURE;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::feature_set;
use crate::map_redraw::draw_map;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::popup_text::PopupFonts;
use crate::record::{table_byte, table_i16, write_table_i16};
use crate::route::{kill_dest, set_dest, set_route, stop_count_position};
use crate::unit::Unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "delete_colony";

/// What a stop holds in place of a colony when it is the nation's port in Europe.
const EUROPE_STOP: i16 = 999;

/// What a unit holds as its home colony when it has none.
const NO_HOME: i8 = -1;

/// The original's `delete_colony`: takes a colony off the map. Its power has one colony
/// fewer, its square no longer shows a settlement, the colonies after it move down one place
/// and the count of colonies comes down. Stops of trade routes at the colony are removed and
/// those at later colonies renumbered; the powers' units that had it as their home have none,
/// and those whose home came after it are renumbered. The map is drawn afresh.
pub fn delete_colony(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony_index: i16,
    fonts: PopupFonts,
) {
    let colony = *colony_record(game, colony_index);
    uncount_colony_of(game, colony.nation());
    feature_set(
        game,
        colony.x().into(),
        colony.y().into(),
        SETTLEMENT_FEATURE.into(),
        false,
    );
    close_gap_in_colonies(game, colony_index);
    renumber_route_stops(game, colony_index);
    renumber_homes(game, colony_index);
    draw_map(game, host, controls, report, true, fonts);
}

fn colony_record(game: &Game, colony_index: i16) -> &Colony {
    usize::try_from(colony_index)
        .ok()
        .and_then(|index| game.colonies.get(index))
        .unwrap_or_else(|| panic!("{ROUTINE} reads colony {colony_index}, past the colony table"))
}

fn uncount_colony_of(game: &mut Game, nation: u8) {
    let count = game
        .standings
        .colony_counts
        .get_mut(usize::from(nation))
        .filter(|_| nation < EUROPEAN_NATION_COUNT)
        .unwrap_or_else(|| panic!("{ROUTINE} uncounts a colony of nation {nation}, not a power"));
    *count = count.wrapping_sub(1);
}

fn close_gap_in_colonies(game: &mut Game, removed_colony: i16) {
    let colony_count = game.header.colony_count();
    let mut colony_index = removed_colony;
    while colony_count.wrapping_sub(1) > colony_index {
        let next = *colony_record(game, colony_index.wrapping_add(1));
        game.colonies[colony_index as usize] = next;
        colony_index = colony_index.wrapping_add(1);
    }
    game.header.set_colony_count(colony_count.wrapping_sub(1));
}

/// Walks each route's stops from the last, since removing a stop moves those after it down.
fn renumber_route_stops(game: &mut Game, removed_colony: i16) {
    for route in 0..game.header.trade_route_count() {
        set_dest(game, route);
        let stop_count = i16::from(table_byte(&game.routes, stop_count_position(game), ROUTINE));
        for stop in (0..stop_count).rev() {
            set_route(game, stop);
            let stop_position = i32::from(game.current.route_stop_position);
            let stop_colony = table_i16(&game.routes, stop_position, ROUTINE);
            if stop_colony == EUROPE_STOP {
                continue;
            }
            if stop_colony == removed_colony {
                kill_dest(game, stop);
            } else if stop_colony > removed_colony {
                let renumbered = stop_colony.wrapping_sub(1);
                write_table_i16(&mut game.routes, stop_position, renumbered, ROUTINE);
            }
        }
    }
}

/// Only the low byte of the colony's number is compared with the units' homes, signed.
fn renumber_homes(game: &mut Game, removed_colony: i16) {
    let removed_home = removed_colony as i8;
    for unit_index in (0..game.header.unit_count()).rev() {
        let unit = unit_record_mut(game, unit_index);
        if unit.owner_nation() >= EUROPEAN_NATION_COUNT {
            continue;
        }
        let home = unit.home();
        if home == removed_home {
            unit.set_home(NO_HOME);
        } else if home > removed_home {
            unit.set_home(home.wrapping_sub(1));
        }
    }
}

fn unit_record_mut(game: &mut Game, unit_index: i16) -> &mut Unit {
    game.units
        .records
        .get_mut(unit_index as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit_index}, past the unit table"))
}
