//! Trade routes: their records, which route and stop are current, and the route a unit is on.

use crate::arithmetic::max_ptr_1028_e5ff;
use crate::colony;
use crate::game::Game;
use crate::nation::european_power;
use crate::record::{
    field_position, table_byte, table_byte_mut, table_i16, write_table_i16, Record,
};
use crate::text::{strings, terminated_text};
use crate::unit::{Orders, Unit, ROUTE_OFFSET};
use crate::unit_table::UnitTable;
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};

pub const ROUTE_RECORD_BYTES: usize = 74;
pub const ROUTE_TABLE_CAPACITY: usize = 12;

/// Where a route record keeps how many stops it has, an unsigned byte.
pub const STOP_COUNT_OFFSET: u16 = 33;
/// Where a route record keeps its stops, one after another.
pub const STOPS_OFFSET: usize = 34;
pub const STOP_BYTES: usize = 10;
/// Where a stop keeps its two counts of orders, half a signed byte each.
const STOP_ORDER_COUNTS_OFFSET: u16 = 2;

/// A trade route: its name, whether it goes by sea, and its stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route(pub [u8; ROUTE_RECORD_BYTES]);

impl Record for Route {
    const BYTE_COUNT: usize = ROUTE_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Route {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Route {
    pub const BLANK: Route = Route([0; ROUTE_RECORD_BYTES]);
}

pub type RouteTable = [Route; ROUTE_TABLE_CAPACITY];

/// The original's `set_dest`: makes a trade route current, without checking the number. The
/// current stop stays where it was, in the route that was current before.
pub fn set_dest(game: &mut Game, route: i16) {
    game.current.route = route;
    game.current.route_record_position = route.wrapping_mul(ROUTE_RECORD_BYTES as i16) as u16;
}

/// The original's `set_route`: makes a stop of the current trade route current, without
/// checking the number.
pub fn set_route(game: &mut Game, stop: i16) {
    game.current.route_stop = stop;
    game.current.route_stop_position = position_of_stop(game, stop);
}

/// Where a stop of the current route starts, counted as `route_record_position` is.
fn position_of_stop(game: &Game, stop: i16) -> u16 {
    let stop_within_record =
        (STOPS_OFFSET as u16).wrapping_add(stop.wrapping_mul(STOP_BYTES as i16) as u16);
    game.current
        .route_record_position
        .wrapping_add(stop_within_record)
}

const ROUTE_MASK: u8 = 0x0f;

/// The original's `get_unit_route`: the trade route a unit is on.
pub fn get_unit_route(units: &UnitTable, unit_index: i16) -> i16 {
    let position = field_position::<Unit>(unit_index, ROUTE_OFFSET);
    let route_byte = table_byte(&units.records, position, "get_unit_route");
    i16::from(route_byte & ROUTE_MASK)
}

const DESTINATION_BITS: u32 = 4;

/// The original's `get_unit_dest`: the destination kept in the upper half of the byte a unit
/// shares with its trade route. The byte is signed, so destinations of eight and above come
/// back negative.
pub fn get_unit_dest(units: &UnitTable, unit_index: i16) -> i16 {
    let position = field_position::<Unit>(unit_index, ROUTE_OFFSET);
    let shared_byte = table_byte(&units.records, position, "get_unit_dest") as i8;
    i16::from(shared_byte >> DESTINATION_BITS)
}

/// The original's `set_unit_dest`: keeps a destination in the upper half of the byte a unit
/// shares with its trade route, leaving the route as it was.
pub fn set_unit_dest(units: &mut UnitTable, unit_index: i16, destination: i16) {
    let position = field_position::<Unit>(unit_index, ROUTE_OFFSET);
    let shared_byte = table_byte_mut(&mut units.records, position, "set_unit_dest");
    *shared_byte = (*shared_byte & ROUTE_MASK) | (destination << DESTINATION_BITS) as u8;
}

/// Which of a stop's two lists of orders is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopOrders {
    /// The list counted in the low half of the stop's count byte.
    LowHalf,
    /// The list counted in the high half.
    HighHalf,
}

const ORDER_COUNT_BITS: u32 = 4;
const ORDER_COUNT_MASK: i16 = 0x0f;

/// The original's `get_num_orders`: how many orders one of the current stop's two lists
/// holds. The count byte is signed, so a high-half count of eight and above comes back
/// negative.
pub fn get_num_orders(game: &Game, orders: StopOrders) -> i16 {
    let position = game
        .current
        .route_stop_position
        .wrapping_add(STOP_ORDER_COUNTS_OFFSET);
    let counts = table_byte(&game.routes, i32::from(position), "get_num_orders") as i8;
    match orders {
        StopOrders::HighHalf => i16::from(counts >> ORDER_COUNT_BITS),
        StopOrders::LowHalf => i16::from(counts) & ORDER_COUNT_MASK,
    }
}

const DESTINATION_MASK: u8 = 0xf0;

/// The original's `set_unit_route`: puts a unit on a trade route, leaving its destination
/// as it was.
pub fn set_unit_route(units: &mut UnitTable, unit_index: i16, route: i16) {
    let position = field_position::<Unit>(unit_index, ROUTE_OFFSET);
    let shared_byte = table_byte_mut(&mut units.records, position, "set_unit_route");
    *shared_byte = (*shared_byte & DESTINATION_MASK) | (route as u8 & ROUTE_MASK);
}

const LOW_HALF_MASK: u8 = 0x0f;
const HIGH_HALF_MASK: u8 = 0xf0;

/// The original's `set_num_orders`: records how many orders one of the current stop's two
/// lists holds. A count past 15 is cut to its low four bits.
pub fn set_num_orders(game: &mut Game, orders: StopOrders, count: i16) {
    let position = game
        .current
        .route_stop_position
        .wrapping_add(STOP_ORDER_COUNTS_OFFSET);
    let counts = table_byte_mut(&mut game.routes, i32::from(position), "set_num_orders");
    *counts = match orders {
        StopOrders::HighHalf => (*counts & LOW_HALF_MASK) | (count << ORDER_COUNT_BITS) as u8,
        StopOrders::LowHalf => (*counts & HIGH_HALF_MASK) | (count as u8 & LOW_HALF_MASK),
    };
}

const FIRST_ORDER_OF_SECOND_LIST: i16 = 6;
const FIRST_LIST_OFFSET: u16 = 6;
const SECOND_LIST_OFFSET: u16 = 3;

/// The original's `new_dest`: makes a colony the destination of the current stop and
/// empties both of the stop's lists of orders.
pub fn new_dest(game: &mut Game, colony: i16) {
    let stop_position = i32::from(game.current.route_stop_position);
    write_table_i16(&mut game.routes, stop_position, colony, "new_dest");
    set_num_orders(game, StopOrders::HighHalf, 0);
    set_num_orders(game, StopOrders::LowHalf, 0);
}

/// The original's `orders_pointer`: where the byte holding one of the current stop's orders
/// is, counted in bytes from the start of the route table as the current stop is. Two
/// orders share a byte; the first six are of one list and the rest of the other. The number
/// is not checked.
pub fn orders_pointer(game: &Game, order: i16) -> u16 {
    let (order_in_list, list_offset) = if order >= FIRST_ORDER_OF_SECOND_LIST {
        (order - FIRST_ORDER_OF_SECOND_LIST, SECOND_LIST_OFFSET)
    } else {
        (order, FIRST_LIST_OFFSET)
    };
    game.current
        .route_stop_position
        .wrapping_add((order_in_list >> 1) as u16)
        .wrapping_add(list_offset)
}

const HALF_BYTE_BITS: u32 = 4;

/// The original's `get_order`: one of the current stop's orders. An odd-numbered order is
/// the high half of the byte it shares with the order before it.
pub fn get_order(game: &Game, order: i16) -> i16 {
    let position = i32::from(orders_pointer(game, order));
    let shared_byte = table_byte(&game.routes, position, "get_order");
    let is_high_half = order & 1 != 0;
    if is_high_half {
        i16::from(shared_byte >> HALF_BYTE_BITS)
    } else {
        i16::from(shared_byte & LOW_HALF_MASK)
    }
}

/// The original's `set_order`: records the goods of one of the current stop's orders in
/// its half of the byte it shares, leaving the other half as it was.
pub fn set_order(game: &mut Game, order: i16, goods: i16) {
    let position = i32::from(orders_pointer(game, order));
    let shared_byte = table_byte_mut(&mut game.routes, position, "set_order");
    let is_high_half = order & 1 != 0;
    *shared_byte = if is_high_half {
        (*shared_byte & LOW_HALF_MASK) | ((goods << HALF_BYTE_BITS) as u8)
    } else {
        (*shared_byte & HIGH_HALF_MASK) | (goods as u8 & LOW_HALF_MASK)
    };
}

const NO_ROUTE: i16 = 0;
const FIRST_STOP: i16 = 0;

fn is_carrier_of_nation_on_turn(game: &Game, unit_index: i16, routine: &str) -> bool {
    let unit = game.units.records[unit_index as usize];
    let is_of_nation_on_turn = unit.owner_nation() == game.header.turn_nation() as u8;
    is_of_nation_on_turn && unit_type_byte(&game.unit_types, unit.kind(), HOLDS_OFFSET, routine) > 0
}

/// The original's `route_remove`: removes a trade route. Ships and wagon trains of the
/// nation on turn that follow it are taken off it, the routes after it move down one
/// place, and the count of routes comes down.
pub fn route_remove(game: &mut Game, route: i16) {
    for unit_index in 0..game.header.unit_count() {
        if !is_carrier_of_nation_on_turn(game, unit_index, "route_remove") {
            continue;
        }
        let route_of_unit = get_unit_route(&game.units, unit_index);
        if route_of_unit == route {
            set_unit_route(&mut game.units, unit_index, NO_ROUTE);
            set_unit_dest(&mut game.units, unit_index, FIRST_STOP);
            let unit = &mut game.units.records[unit_index as usize];
            if unit.orders() == Orders::TRADE_ROUTE {
                unit.set_orders(Orders::NONE);
            }
        } else if route_of_unit > route {
            // BUG(1995) B28: the lowered route number is written as the unit's stop, and
            // the unit keeps its old route number.
            set_unit_dest(&mut game.units, unit_index, route_of_unit - 1);
        }
    }
    close_gap_in_routes(game, route, "route_remove");
}

/// Moves the routes after `removed_route` down one place over it, and counts one route
/// fewer.
///
/// Panics, naming `routine`, where a route moved lies outside the table.
pub(crate) fn close_gap_in_routes(game: &mut Game, removed_route: i16, routine: &str) {
    let route_count = game.header.trade_route_count();
    let last_route = route_count.wrapping_sub(1);
    for route in removed_route..last_route {
        assert!(
            (0..ROUTE_TABLE_CAPACITY as i16 - 1).contains(&route),
            "{routine}: route {route} or the one after it is outside the table of routes"
        );
        game.routes[route as usize] = game.routes[route as usize + 1];
    }
    game.header.set_trade_route_count(last_route);
}

/// The original's `kill_dest`: removes a stop from the current trade route. Ships and wagon
/// trains of the nation on turn that follow the route and are bound for that stop or a
/// later one are bound for the stop before theirs, the stops after it move down one place,
/// and the count of stops comes down. Neither the stop nor the count is checked: stops past
/// the four a route holds are whatever follows them in the table of routes.
pub fn kill_dest(game: &mut Game, stop: i16) {
    for unit_index in 0..game.header.unit_count() {
        let follows_current_route = is_carrier_of_nation_on_turn(game, unit_index, "kill_dest")
            && get_unit_route(&game.units, unit_index) == game.current.route;
        if !follows_current_route {
            continue;
        }
        let stop_of_unit = get_unit_dest(&game.units, unit_index);
        if stop_of_unit >= stop {
            let stop_before = stop_of_unit.wrapping_sub(1);
            let new_stop = *max_ptr_1028_e5ff(&FIRST_STOP, &stop_before);
            set_unit_dest(&mut game.units, unit_index, new_stop);
        }
    }
    close_gap_in_stops(game, stop);
}

pub(crate) fn stop_count_position(game: &Game) -> i32 {
    i32::from(
        game.current
            .route_record_position
            .wrapping_add(STOP_COUNT_OFFSET),
    )
}

/// The count is read again before every move, as the original reads it: a stop moved to
/// before the first one lands on the count itself.
fn close_gap_in_stops(game: &mut Game, removed_stop: i16) {
    const ROUTINE: &str = "kill_dest";

    let count_position = stop_count_position(game);
    let mut stop = removed_stop;
    while i16::from(table_byte(&game.routes, count_position, ROUTINE)) - 1 > stop {
        let from = i32::from(position_of_stop(game, stop.wrapping_add(1)));
        let to = i32::from(position_of_stop(game, stop));
        for offset in 0..STOP_BYTES as i32 {
            let moved_byte = table_byte(&game.routes, from + offset, ROUTINE);
            *table_byte_mut(&mut game.routes, to + offset, ROUTINE) = moved_byte;
        }
        stop = stop.wrapping_add(1);
    }
    let count = table_byte_mut(&mut game.routes, count_position, ROUTINE);
    *count = count.wrapping_sub(1);
}

/// What a stop holds in place of a colony when it is the nation's port in Europe.
const EUROPE_STOP: i16 = 0x3e7;

/// The original's `dest_name`: the name of a stop of the current trade route, which is its
/// colony's name or, for the port in Europe, the home port of the nation on turn.
pub fn dest_name(game: &Game, stop: i16) -> &[u8] {
    const ROUTINE: &str = "dest_name";
    let stop_position = i32::from(position_of_stop(game, stop));
    let colony = table_i16(&game.routes, stop_position, ROUTINE);
    if colony == EUROPE_STOP {
        let nation_on_turn = european_power(game.header.turn_nation(), ROUTINE);
        return strings(&game.text_pool, game.data_words.home_ports[nation_on_turn]);
    }
    let colony_record = usize::try_from(colony)
        .ok()
        .and_then(|colony| game.colonies.get(colony))
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} reads the name of colony {colony}, and the table holds {}",
                game.colonies.len()
            )
        });
    terminated_text(&colony_record.0, colony::NAME_OFFSET, ROUTINE)
}
