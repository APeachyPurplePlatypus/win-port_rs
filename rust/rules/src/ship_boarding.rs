//! Ships taking aboard the units of their square that should sail with them.

use crate::colony::{COLONY_RECORD_BYTES, COLONY_TABLE_CAPACITY};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{is_city, terrain_is_ocean};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::record::table_byte;
use crate::stack_order::{relocate_stacked_units, sort_stack_by_class};
use crate::stack_placing::{relocate_unit, Square};
use crate::unit::{Orders, Unit, UNIT_RECORD_BYTES};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET, SIZE_OFFSET};
use crate::window_classes::ReportWindowParts;

const STACK_SHIP: &str = "stack_ship";
const FIND_ORPHAN_CARGO_UNITS: &str = "find_orphan_cargo_units";
const STACK_UNITS: &str = "stack_units";

/// The square off the map where a ship and the units it takes aboard are stacked together.
const BOARDING_SQUARE: Square = Square { x: -2, y: -2 };
/// Where a ship on a trade route is lifted to while what is left on its square boards.
const LIFTED_OFF: Square = Square { x: -4, y: -4 };
/// A unit's x where it stands in its own power's Europe: this plus the power.
const EUROPE_X: u8 = 0xec;
const OWNER_BITS: u8 = 0x0f;
const UNIT_X_OFFSET: i32 = 0;
const UNIT_Y_OFFSET: i32 = 1;
const NO_SHIP: i16 = -1;

/// The original's `stack_ship`: takes aboard the ship the units of its square that should
/// sail with it, from the top of the stack down, while its holds have room: units on
/// sentry, units in the water, and units off the map anywhere but their own power's Europe.
/// Each is put on sentry. A ship on a trade route has no room, unless it is out on the map
/// on a square no colony or settlement holds and the units left on its square, boarded onto
/// the other ships there, are some; that step is skipped while a ship is already boarding.
#[allow(clippy::too_many_arguments)]
pub fn stack_ship(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    ship: i16,
    fonts: PopupFonts,
) {
    let was_boarding = game.boarding_in_progress;
    game.boarding_in_progress = 1;
    let mut has_room = true;
    if was_boarding == 0 {
        sort_stack_by_class(game, host, controls, report, ship, fonts);
        if unit_record(game, ship, STACK_SHIP).orders() == Orders::TRADE_ROUTE {
            has_room = route_ship_leaves_units_to_board(game, host, controls, report, ship, fonts);
        }
    }
    let mut room = 0;
    if has_room {
        room = room_in_the_holds(game, ship);
    }
    let mut unit = top_unit(&game.units, ship);
    if unit == ship {
        unit = next_unit(&game.units, unit);
    }
    relocate_unit(game, host, controls, report, ship, BOARDING_SQUARE, fonts);
    while unit >= 0 {
        let next = next_unit(&game.units, unit);
        let boards = should_board(game, unit);
        let size = i16::from(kind_byte(game, unit, SIZE_OFFSET));
        if size <= room && boards {
            room -= size;
            game.units.records[unit as usize].set_orders(Orders::SENTRY);
            relocate_unit(game, host, controls, report, unit, BOARDING_SQUARE, fonts);
        }
        unit = next;
    }
    game.boarding_in_progress = was_boarding;
}

/// Whether a ship on a trade route out on the map, on a square no colony or settlement
/// holds, leaves some units on its square once the other ships there have boarded them.
#[allow(clippy::too_many_arguments)]
fn route_ship_leaves_units_to_board(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    ship: i16,
    fonts: PopupFonts,
) -> bool {
    let record = unit_record(game, ship, STACK_SHIP);
    if is_in_its_own_europe(record) {
        return false;
    }
    let square = Square {
        x: i16::from(record.x()),
        y: i16::from(record.y()),
    };
    let holds_a_colony_or_settlement = is_city(game, square.x, square.y) >= 0;
    if holds_a_colony_or_settlement {
        return false;
    }
    relocate_unit(game, host, controls, report, ship, LIFTED_OFF, fonts);
    let left_on_the_square =
        top_unit_in_square(game, host, controls, report, square.x, square.y, fonts);
    let first_left =
        find_orphan_cargo_units(game, host, controls, report, left_on_the_square, fonts);
    relocate_unit(game, host, controls, report, ship, square, fonts);
    first_left >= 0
}

fn room_in_the_holds(game: &Game, ship: i16) -> i16 {
    let holds = i16::from(kind_byte(game, ship, HOLDS_OFFSET));
    let cargo = i16::from(unit_record(game, ship, STACK_SHIP).cargo_count());
    holds - cargo
}

/// Whether a unit of the ship's square should be taken aboard: one on sentry, one off the
/// map anywhere but its own power's Europe, or any other in the water.
fn should_board(game: &Game, unit: i16) -> bool {
    let record = unit_record(game, unit, STACK_SHIP);
    if record.orders() == Orders::SENTRY {
        return true;
    }
    if (record.x() as i8) < 0 {
        return !is_in_its_own_europe(record);
    }
    terrain_is_ocean(game, i16::from(record.x()), i16::from(record.y()))
}

fn is_in_its_own_europe(record: &Unit) -> bool {
    let europe_x = (record.owner_and_flags() & OWNER_BITS).wrapping_add(EUROPE_X);
    record.x() == europe_x
}

/// The original's `find_orphan_cargo_units`: boards the units of a unit's square onto the
/// ships there, each ship found taking its share through [`stack_ship`] and the square
/// searched again from the top after each, then moves what is left onto the last ship's
/// stack. Gives the unit at the top of the square before that last move.
pub fn find_orphan_cargo_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    fonts: PopupFonts,
) -> i16 {
    sort_stack_by_class(game, host, controls, report, unit, fonts);
    let square = square_of(game, top_unit(&game.units, unit));
    let mut last_ship = NO_SHIP;
    while let Some(ship) = first_ship_on(game, host, controls, report, square, fonts) {
        last_ship = ship;
        stack_ship(game, host, controls, report, ship, fonts);
    }
    let first_left = top_unit_in_square(game, host, controls, report, square.x, square.y, fonts);
    relocate_stacked_units(game, host, controls, report, last_ship, square, fonts);
    first_left
}

/// The square a unit stands on, as `find_orphan_cargo_units` reads it.
fn square_of(game: &Game, unit: i16) -> Square {
    if unit >= 0 {
        let record = unit_record(game, unit, FIND_ORPHAN_CARGO_UNITS);
        return Square {
            x: i16::from(record.x()),
            y: i16::from(record.y()),
        };
    }
    // BUG(1995) B146: no unit, given when a ship on a trade route has left its square empty,
    // is read as unit -1, from the last bytes of the colony table, which lies just before the
    // unit table.
    let colony_table_bytes = (COLONY_TABLE_CAPACITY * COLONY_RECORD_BYTES) as i32;
    let record_start = i32::from(unit) * UNIT_RECORD_BYTES as i32 + colony_table_bytes;
    let byte = |offset: i32| {
        let position = record_start + offset;
        i16::from(table_byte(
            &game.colonies,
            position,
            FIND_ORPHAN_CARGO_UNITS,
        ))
    };
    Square {
        x: byte(UNIT_X_OFFSET),
        y: byte(UNIT_Y_OFFSET),
    }
}

fn first_ship_on(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    square: Square,
    fonts: PopupFonts,
) -> Option<i16> {
    let mut unit = top_unit_in_square(game, host, controls, report, square.x, square.y, fonts);
    while unit >= 0 {
        let kind = unit_record(game, unit, FIND_ORPHAN_CARGO_UNITS).kind();
        if is_ship(kind) {
            return Some(unit);
        }
        unit = next_unit(&game.units, unit);
    }
    None
}

fn kind_byte(game: &Game, unit: i16, field_offset: usize) -> u8 {
    let kind = unit_record(game, unit, STACK_SHIP).kind();
    unit_type_byte(&game.unit_types, kind, field_offset, STACK_SHIP)
}

fn unit_record<'a>(game: &'a Game, unit: i16, routine: &str) -> &'a Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{routine} reads unit {unit}, outside the unit table"))
}

/// The original's `stack_units`: a ship takes aboard the units of its square through
/// [`stack_ship`]; any other unit is put on the boarding square. Nothing for no unit.
pub fn stack_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    fonts: PopupFonts,
) {
    if unit < 0 {
        return;
    }
    if is_ship(unit_record(game, unit, STACK_UNITS).kind()) {
        stack_ship(game, host, controls, report, unit, fonts);
    } else {
        relocate_unit(game, host, controls, report, unit, BOARDING_SQUARE, fonts);
    }
}
