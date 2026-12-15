//! Whether a unit may step onto a square, and why not when the game has something to say.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{
    continent_at, is_anything, is_city, is_colony, is_unit, map_get, OCEAN, SEA_LANE,
};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::ship_boarding::stack_units;
use crate::stack::cargo_check;
use crate::stack_order::relocate_stacked_units;
use crate::stack_placing::Square;
use crate::unit::{Orders, Unit, UnitKind};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_facts::{is_ship, move_rate};
use crate::unit_type::{unit_type_byte, SIZE_OFFSET};
use crate::window_classes::ReportWindowParts;

const MOVE_IS_LEGAL: &str = "move_is_legal";

/// Why the last step asked about was refused, as the original keeps it for the caller to
/// act on: nothing to say.
pub const NO_MOVE_REASON: i16 = 0;
/// A ship stepping onto land carries a unit that can go ashore.
pub const UNIT_CAN_LAND: i16 = 2;
/// The same, onto a river.
pub const UNIT_CAN_LAND_ON_RIVER: i16 = 3;
/// A ship stepping off the east or west edge of the map.
pub const SHIP_AT_THE_EDGE: i16 = 4;
/// A ship stepping east along a sea lane, not already bound for Europe.
pub const SHIP_ON_THE_SEA_LANE: i16 = 5;
/// A ship stepping onto a foreign unit, not being a warship.
pub const SHIP_BLOCKED_BY_FOREIGNERS: i16 = 7;
/// A ship stepping into water not joined to the open sea.
pub const SHIP_LEAVING_THE_SEA: i16 = 8;
/// A unit stepping ashore from a ship onto a foreign square.
pub const LANDING_ON_FOREIGNERS: i16 = 9;

/// The part of a square's terrain byte that names its terrain.
const TERRAIN_BITS: u8 = 0x1f;
const RIVER_BIT: u8 = 0x40;
/// The size of a unit kind too big to go ashore from a ship.
const SIZE_OF_THE_IMMOBILE: u8 = 99;
/// The continent number of the open sea.
const OPEN_SEA: u8 = 1;

/// The original's `move_is_legal`: whether a unit may step onto a square, judged with the
/// units it carries stacked on it and put back where they stood afterwards. When the game
/// has something to say about a refusal, the reason is left in the game's move reason, and
/// for a unit that can go ashore, the unit in the game's move reason unit.
#[allow(clippy::too_many_arguments)]
pub fn move_is_legal(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> bool {
    game.move_reason = NO_MOVE_REASON;
    if y < 1 || game.map_size.height - 1 <= y {
        return false;
    }
    if game.map_size.width - 1 <= x || x < 1 {
        if is_ship(unit_record(game, unit).kind()) {
            game.move_reason = SHIP_AT_THE_EDGE;
        }
        return false;
    }
    let record = unit_record(game, unit);
    let source = Square {
        x: i16::from(record.x()),
        y: i16::from(record.y()),
    };
    let step = Step {
        unit,
        source,
        destination: Square { x, y },
        settlement_owner: is_city(game, x, y),
        holder: is_anything(game, x, y),
    };
    stack_units(game, host, controls, report, unit, fonts);
    let is_legal = is_step_legal(game, host, controls, report, &step, fonts);
    relocate_stacked_units(game, host, controls, report, unit, source, fonts);
    is_legal
}

/// What is known of a step before the unit's stack is gathered.
struct Step {
    unit: i16,
    source: Square,
    destination: Square,
    /// The power whose colony or settlement stands on the destination, or below nought.
    settlement_owner: i16,
    /// The power whose colony, settlement or unit stands on the destination, or below nought.
    holder: i16,
}

fn is_step_legal(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    step: &Step,
    fonts: PopupFonts,
) -> bool {
    let (destination, source) = (step.destination, step.source);
    let destination_byte = map_get(game, destination.x, destination.y);
    let destination_terrain = destination_byte & TERRAIN_BITS;
    let source_terrain = map_get(game, source.x, source.y) & TERRAIN_BITS;
    let record = *unit_record(game, step.unit);
    let nation = i16::from(record.owner_nation());
    let is_a_ship = is_ship(record.kind());
    if is_water(destination_terrain) && !is_a_ship {
        let carrier = top_unit_in_square(
            game,
            host,
            controls,
            report,
            destination.x,
            destination.y,
            fonts,
        );
        if !has_room_aboard(game, carrier, &record) {
            return false;
        }
    }
    if !is_water(destination_terrain) {
        if is_a_ship {
            if step.settlement_owner < 0 {
                note_who_could_land(game, step, destination_byte, source_terrain);
                return false;
            }
        } else if is_water(source_terrain) && step.holder >= 0 && nation != step.holder {
            game.move_reason = LANDING_ON_FOREIGNERS;
            return false;
        }
    }
    if !is_a_ship {
        return true;
    }
    if is_water(destination_terrain) {
        if continent_at(game, destination.x, destination.y) != OPEN_SEA {
            game.move_reason = SHIP_LEAVING_THE_SEA;
            return false;
        }
        let unit_owner = is_unit(game, destination.x, destination.y);
        if unit_owner >= 0 && nation != unit_owner && !is_warship(record.kind()) {
            game.move_reason = SHIP_BLOCKED_BY_FOREIGNERS;
            return false;
        }
    }
    let is_sailing_east_on_lanes =
        destination_terrain == SEA_LANE && source_terrain == SEA_LANE && source.x < destination.x;
    if is_sailing_east_on_lanes && !is_bound_for_europe(record.orders()) {
        game.move_reason = SHIP_ON_THE_SEA_LANE;
        return false;
    }
    true
}

/// Whether a ship of the unit's power on a square of water has room for it.
fn has_room_aboard(game: &mut Game, carrier: i16, unit: &Unit) -> bool {
    if carrier < 0 {
        return false;
    }
    if unit_record(game, carrier).owner_nation() != unit.owner_nation() {
        return false;
    }
    let size = i16::from(unit_type_byte(
        &game.unit_types,
        unit.kind(),
        SIZE_OFFSET,
        MOVE_IS_LEGAL,
    ));
    cargo_check(game, carrier, size, false) != 0
}

/// Where a ship steps onto open land: unless a foreign power holds the square, and when the
/// ship comes from the water or a colony, notes the first unit of its stack that can go
/// ashore, if any.
fn note_who_could_land(game: &mut Game, step: &Step, destination_byte: u8, source_terrain: u8) {
    let nation = i16::from(unit_record(game, step.unit).owner_nation());
    if step.holder >= 0 && nation != step.holder {
        return;
    }
    let is_leaving_water_or_colony =
        is_water(source_terrain) || is_colony(game, step.source.x, step.source.y) >= 0;
    if !is_leaving_water_or_colony {
        return;
    }
    let Some(lander) = first_unit_able_to_land(game, step.unit) else {
        return;
    };
    game.move_reason_unit = lander;
    game.move_reason = match destination_byte & RIVER_BIT {
        0 => UNIT_CAN_LAND,
        _ => UNIT_CAN_LAND_ON_RIVER,
    };
}

fn first_unit_able_to_land(game: &Game, ship: i16) -> Option<i16> {
    let mut unit = top_unit(&game.units, ship);
    while unit >= 0 {
        let record = unit_record(game, unit);
        let size = unit_type_byte(&game.unit_types, record.kind(), SIZE_OFFSET, MOVE_IS_LEGAL);
        if size < SIZE_OF_THE_IMMOBILE && move_rate(game, unit) > record.moves_used() {
            return Some(unit);
        }
        unit = next_unit(&game.units, unit);
    }
    None
}

fn is_water(terrain: u8) -> bool {
    terrain == OCEAN || terrain == SEA_LANE
}

fn is_warship(kind: UnitKind) -> bool {
    (UnitKind::PRIVATEER.0..=UnitKind::MAN_O_WAR.0).contains(&kind.0)
}

fn is_bound_for_europe(orders: Orders) -> bool {
    orders == Orders::GO_TO || orders == Orders::TRADE_ROUTE
}

fn unit_record(game: &Game, unit: i16) -> &Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{MOVE_IS_LEGAL} reads unit {unit}, outside the unit table"))
}
