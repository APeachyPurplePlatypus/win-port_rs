//! What stands on each square of the current colony's map, as the colony screen marks it.

use crate::arithmetic::magnitude;
use crate::colony::{Colony, WORKPLACES_OFFSET};
use crate::colony_facts::colony_map_status;
use crate::colony_fields::on_colony_map;
use crate::control_chain::Controls;
use crate::directions::field_index;
use crate::game::{Game, COLONY_MAP_SIDE};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{is_unit, lost_city_at, site_get, terrain_is_ocean};
use crate::map_searches::top_unit_in_square;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::sighting::spot_unit;
use crate::unit::{Orders, UnitKind};
use crate::unit_chain::next_unit;
use crate::unit_type::{UnitType, ATTACK_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "colony_field_status";

/// The marks of a square, a bit each.
pub const LOST_CITY: i16 = 0x02;
pub const SETTLEMENT: i16 = 0x04;
pub const COLONY_SQUARE: i16 = 0x08;
pub const UNUSABLE: i16 = 0x10;
pub const OTHER_COLONY: i16 = 0x20;
pub const WORKED_BY_A_NEIGHBOUR: i16 = 0x40;
pub const HELD_BY_A_POWER: i16 = 0x80;

/// The colony stands in the middle of its map of five squares by five.
const MIDDLE: i16 = 2;
/// A neighbouring colony this many squares away or nearer may work the square.
const NEIGHBOUR_REACH: i16 = 2;
const FIRST_SITE_SEEN_BIT: u8 = 0x10;
/// A unit with more attack than this holds the square.
const LEAST_HOLDING_ATTACK: u8 = 1;

/// The original's `colony_field_status`: the marks of the square at a column and row of the
/// current colony's map. A square the colony cannot use gets that mark alone. A power's
/// fortified units standing on another square mark it held, and are spotted by the colony's
/// owner.
pub fn colony_field_status(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    column: i16,
    row: i16,
    fonts: PopupFonts,
) -> i16 {
    let colony = game.colonies[game.current.colony_record];
    let column_step = column.wrapping_sub(MIDDLE);
    let row_step = row.wrapping_sub(MIDDLE);
    let x = i16::from(colony.x()).wrapping_add(column_step);
    let y = i16::from(colony.y()).wrapping_add(row_step);
    let (column_distance, row_distance) = (magnitude(column_step), magnitude(row_step));
    if !is_usable(game, &colony, x, y, column_distance, row_distance) {
        return UNUSABLE;
    }
    let mut marks = 0;
    if is_held_by_another_power(game, host, controls, report, &colony, x, y, fonts) {
        marks |= HELD_BY_A_POWER;
    }
    if lost_city_at(game, x, y) {
        marks |= LOST_CITY;
    }
    if is_settlement_on(game, x, y) {
        marks |= SETTLEMENT;
    }
    marks |= other_colonies_marks(game, &colony, column, row, x, y);
    if column_distance == 0 && row_distance == 0 {
        marks |= COLONY_SQUARE;
    }
    marks
}

/// Whether the square is on the map, within the colony's reach and, for a power's colony,
/// seen by that power.
fn is_usable(
    game: &Game,
    colony: &Colony,
    x: i16,
    y: i16,
    column_distance: i16,
    row_distance: i16,
) -> bool {
    let is_within_reach = on_map(game.map_size, x, y)
        && on_colony_map(column_distance, row_distance, colony_map_status(game));
    if !is_within_reach {
        return false;
    }
    let owner = colony.nation();
    owner >= EUROPEAN_NATION_COUNT || site_get(game, x, y) & (FIRST_SITE_SEEN_BIT << owner) != 0
}

/// Whether units of another power stand on the square on land and any of them hold it, each
/// that does being spotted by the colony's owner.
#[allow(clippy::too_many_arguments)]
fn is_held_by_another_power(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony: &Colony,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> bool {
    let owner = is_unit(game, x, y);
    let colony_owner = i16::from(colony.nation());
    let is_another_power_there = owner >= 0
        && owner != colony_owner
        && !terrain_is_ocean(game, x, y)
        && owner < i16::from(EUROPEAN_NATION_COUNT);
    if !is_another_power_there {
        return false;
    }
    let mut is_held = false;
    let mut unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit >= 0 {
        if is_holding(game, unit) {
            is_held = true;
            spot_unit(&mut game.units, unit, colony_owner);
        }
        unit = next_unit(&game.units, unit);
    }
    is_held
}

/// Whether a unit holds its square: a fortified unit that can attack, or fortified pioneers
/// of a power a person plays.
fn is_holding(game: &Game, unit_index: i16) -> bool {
    let unit = game.units.records[unit_index as usize];
    let is_fortified = unit.orders() == Orders::FORTIFY || unit.orders() == Orders::FORTIFIED;
    let kind = i16::from(unit.kind().0);
    let attack_position = field_position::<UnitType>(kind, ATTACK_OFFSET);
    let can_attack = table_byte(&game.unit_types, attack_position, ROUTINE) > LEAST_HOLDING_ATTACK;
    let owner = unit.owner_nation();
    let are_a_persons_pioneers = unit.kind() == UnitKind::PIONEERS
        && owner < EUROPEAN_NATION_COUNT
        && game.nation_texts[usize::from(owner)].control() == NationControl::HUMAN;
    (can_attack || are_a_persons_pioneers) && is_fortified
}

fn is_settlement_on(game: &Game, x: i16, y: i16) -> bool {
    let count = game.header.settlement_count();
    let mut is_on = false;
    for index in 0..count.max(0) as usize {
        let settlement = game.settlements.get(index).unwrap_or_else(|| {
            panic!("{ROUTINE} reads settlement {index}, past the settlement table")
        });
        if settlement.x() == x as u8 && settlement.y() == y as u8 {
            is_on = true;
        }
    }
    is_on
}

/// The marks other colonies put on the square: standing on it, and working it from near by.
fn other_colonies_marks(
    game: &Game,
    colony: &Colony,
    column: i16,
    row: i16,
    x: i16,
    y: i16,
) -> i16 {
    let mut marks = 0;
    for index in 0..game.header.colony_count().max(0) {
        if index == game.current.colony_requested {
            continue;
        }
        let other = game
            .colonies
            .get(index as usize)
            .unwrap_or_else(|| panic!("{ROUTINE} reads colony {index}, past the colony table"));
        if other.x() == x as u8 && other.y() == y as u8 {
            marks |= OTHER_COLONY;
        }
        let (other_x, other_y) = (i16::from(other.x()), i16::from(other.y()));
        let is_near = magnitude(other_x.wrapping_sub(x)) <= NEIGHBOUR_REACH
            && magnitude(other_y.wrapping_sub(y)) <= NEIGHBOUR_REACH;
        if !is_near {
            continue;
        }
        let other_column = column.wrapping_sub(other_x.wrapping_sub(i16::from(colony.x())));
        let other_row = row.wrapping_sub(other_y.wrapping_sub(i16::from(colony.y())));
        let field = field_index(&game.steps, other_column, other_row);
        if field >= 0 && (other.0[WORKPLACES_OFFSET + field as usize] as i8) >= 0 {
            marks |= WORKED_BY_A_NEIGHBOUR;
        }
    }
    marks
}

/// The original's `colony_field_table`: notes the marks of every square of the current
/// colony's map, by column and row, a row at a time, unless they are noted already.
pub fn colony_field_table(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    if !game.current.are_grid_marks_done {
        for row in 0..COLONY_MAP_SIDE {
            for column in 0..COLONY_MAP_SIDE {
                let marks = colony_field_status(
                    game,
                    host,
                    controls,
                    report,
                    column as i16,
                    row as i16,
                    fonts,
                );
                game.grid_marks[column][row] = marks as i8;
            }
        }
    }
    game.current.are_grid_marks_done = true;
}
