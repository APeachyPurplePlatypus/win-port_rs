//! Sending a ship across the ocean to Europe.

use crate::game::Game;
use crate::host::TickClock;
use crate::map_planes::{is_unit, terrain_at, SEA_LANE};
use crate::nation::{has_father, NationControl, EUROPEAN_NATION_COUNT};
use crate::random::{rand_range, random_activate};
use crate::unit::Orders;

/// What a ship making for a sea lane to Europe is out to do.
const MISSION_SAIL_TO_EUROPE: i8 = 0x45;
/// The orders of a player's ship making for a sea lane; the original has no name for them.
const ORDERS_OF_PLAYERS_SHIP_TO_EUROPE: Orders = Orders(3);
const FERDINAND_MAGELLAN: i16 = 5;

fn is_sea_lane_open_to(game: &Game, x: i16, y: i16, nation: i16) -> bool {
    if terrain_at(game, x, y) != i16::from(SEA_LANE) {
        return false;
    }
    let holder = is_unit(game, x, y);
    holder < 0 || holder == nation
}

/// The nearest sea lane square a nation's ship may enter, looked for in rings around a
/// square: along each ring's top and bottom rows together from the west, then down its
/// east column, then down its west column.
fn nearest_open_sea_lane(game: &Game, x: i16, y: i16, nation: i16) -> Option<(i16, i16)> {
    for reach in 1..game.map_size.width {
        let (west, east) = (x.wrapping_sub(reach), x.wrapping_add(reach));
        let (north, south) = (y.wrapping_sub(reach), y.wrapping_add(reach));
        let rows_first = (west..east).flat_map(|column| [(column, north), (column, south)]);
        let east_column = (north..=south).map(|row| (east, row));
        let west_column = (north..=south).map(|row| (west, row));
        let found = rows_first
            .chain(east_column)
            .chain(west_column)
            .find(|(column, row)| is_sea_lane_open_to(game, *column, *row, nation));
        if found.is_some() {
            return found;
        }
    }
    None
}

/// The original's `set_course_for_europe`: sends a unit to the nearest sea lane its nation
/// may enter. The nation's count of ships on their way goes up, the unit gets the square as
/// its destination and the mission to sail to Europe, and, unless it is on a trade route,
/// orders to match. Nothing changes when there is no such square.
pub fn set_course_for_europe(game: &mut Game, unit_index: i16) {
    let unit = game.units.records[unit_index as usize];
    let nation = unit.owner_nation();
    let Some((lane_x, lane_y)) = nearest_open_sea_lane(
        game,
        i16::from(unit.x()),
        i16::from(unit.y()),
        i16::from(nation),
    ) else {
        return;
    };

    assert!(
        nation < EUROPEAN_NATION_COUNT,
        "set_course_for_europe counts a ship of nation {nation}, past the table of counts"
    );
    let ships_in_transit = &mut game.standings.ships_in_transit[usize::from(nation)];
    *ships_in_transit = ships_in_transit.wrapping_add(1);

    let is_players = game.nation_texts[usize::from(nation)].control() == NationControl::HUMAN;
    let unit = &mut game.units.records[unit_index as usize];
    if unit.orders() != Orders::TRADE_ROUTE {
        unit.set_orders(if is_players {
            ORDERS_OF_PLAYERS_SHIP_TO_EUROPE
        } else {
            Orders::MISSION
        });
    }
    unit.set_destination(lane_x as u8, lane_y as u8);
    unit.set_mission(MISSION_SAIL_TO_EUROPE);
}

const LONG_VOYAGE: i16 = 2;
const SHORT_VOYAGE: i16 = 1;
/// A roll under this, of 1 to 100, always gives the short voyage.
const LOWEST_ROLL_FOR_LONG_VOYAGE: i16 = 90;
const FEWEST_SHIPS_FOR_LONG_VOYAGE: u8 = 3;
/// At or west of this column the original works out a second number and drops it.
const LAST_COLUMN_OF_DROPPED_ROLL: i16 = 2;

/// The original's `get_voyage_delay`: how many turns a ship's crossing starts with, after
/// reseeding the random numbers from the clock: one, or two on a roll of 90 or more for a
/// nation that has three ships or more and not Ferdinand Magellan. The original's third
/// argument is never read and is left out.
pub fn get_voyage_delay(
    game: &mut Game,
    clock: &mut dyn TickClock,
    unit_index: i16,
    column: i16,
) -> i16 {
    random_activate(&mut game.random, clock);
    let roll = rand_range(&mut game.random, 1, 100);
    let nation = game.units.records[unit_index as usize].owner_nation();
    let is_long = roll >= LOWEST_ROLL_FOR_LONG_VOYAGE
        && ship_count(game, nation) >= FEWEST_SHIPS_FOR_LONG_VOYAGE
        && !has_father(&game.nations, i16::from(nation), FERDINAND_MAGELLAN);

    if column <= LAST_COLUMN_OF_DROPPED_ROLL {
        // The original grades a second delay from this roll and never uses it; the roll
        // still moves the random numbers on.
        rand_range(&mut game.random, 0, 1);
    }
    if is_long {
        LONG_VOYAGE
    } else {
        SHORT_VOYAGE
    }
}

fn ship_count(game: &Game, nation: u8) -> u8 {
    assert!(
        nation < EUROPEAN_NATION_COUNT,
        "get_voyage_delay reads the ships of nation {nation}, past the table of counts"
    );
    game.standings.ship_counts[usize::from(nation)]
}
