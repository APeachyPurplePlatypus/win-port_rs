//! Trade routes: their records, which route and stop are current, and the route a unit is on.

use crate::game::Game;
use crate::record::{field_position, table_byte, Record};
use crate::unit::{Unit, ROUTE_OFFSET};
use crate::unit_table::UnitTable;

pub const ROUTE_RECORD_BYTES: usize = 74;
pub const ROUTE_TABLE_CAPACITY: usize = 12;

/// Where a route record keeps its stops, one after another.
pub const STOPS_OFFSET: usize = 34;
pub const STOP_BYTES: usize = 10;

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
    let stop_within_record =
        (STOPS_OFFSET as u16).wrapping_add(stop.wrapping_mul(STOP_BYTES as i16) as u16);
    game.current.route_stop = stop;
    game.current.route_stop_position = game
        .current
        .route_record_position
        .wrapping_add(stop_within_record);
}

const ROUTE_MASK: u8 = 0x0f;

/// The original's `get_unit_route`: the trade route a unit is on.
pub fn get_unit_route(units: &UnitTable, unit_index: i16) -> i16 {
    let position = field_position::<Unit>(unit_index, ROUTE_OFFSET);
    let route_byte = table_byte(&units.records, position, "get_unit_route");
    i16::from(route_byte & ROUTE_MASK)
}
