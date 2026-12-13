//! Questions about one unit that its record and its kind's table entry answer.

use crate::arithmetic::{max_int_1030_ead6, xy_dist};
use crate::cargo::{get_cargo, get_cargo_amount, FULL_SLOT_AMOUNT};
use crate::colonist;
use crate::colony::{self, Colony};
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::land_region_at;
use crate::nation::has_father;
use crate::record::{field_position, table_byte, table_byte_mut};
use crate::unit::{self, Orders, Unit, UnitKind};
use crate::unit_type::{self, unit_type_byte, unit_type_job, HOLDS_OFFSET, MOVES_OFFSET};

const FERDINAND_MAGELLAN: i16 = 5;
/// Moves are counted in thirds, so this is one whole move.
const MAGELLAN_EXTRA_MOVES: u8 = 3;

/// Whether a unit kind is one of the six ships.
pub fn is_ship(kind: UnitKind) -> bool {
    (UnitKind::FIRST_SHIP.0..=UnitKind::LAST_SHIP.0).contains(&kind.0)
}

pub(crate) fn unit_record(game: &Game, unit_index: i16) -> &Unit {
    &game.units.records[unit_index as usize]
}

/// The original's `move_rate`: a unit's movement allowance in thirds of a move, one move more
/// for a ship whose nation has Magellan. The sum is kept in a byte.
pub fn move_rate(game: &Game, unit_index: i16) -> u8 {
    let unit = unit_record(game, unit_index);
    let moves_of_kind = unit_type_byte(&game.unit_types, unit.kind(), MOVES_OFFSET, "move_rate");
    let owner_has_magellan = has_father(
        &game.nations,
        i16::from(unit.owner_nation()),
        FERDINAND_MAGELLAN,
    );
    if owner_has_magellan && is_ship(unit.kind()) {
        moves_of_kind.wrapping_add(MAGELLAN_EXTRA_MOVES)
    } else {
        moves_of_kind
    }
}

/// How many jobs, from the colonist's on, have a unit kind in [`Game::job_unit_kinds`].
pub const JOB_UNIT_KIND_COUNT: usize = 9;

/// The original's `unit_of_job`: the unit kind a job makes when its colonist leaves a colony.
/// Panics for a job before the colonist's or past the table, whose kind the original reads
/// from the data beside it.
pub fn unit_of_job(game: &Game, job: i16) -> i16 {
    let place = job.wrapping_sub(colonist::COLONIST);
    usize::try_from(place)
        .ok()
        .and_then(|place| game.job_unit_kinds.get(place))
        .map(|&kind| i16::from(kind))
        .unwrap_or_else(|| panic!("unit_of_job reads the unit kind of job {job}, past the table"))
}

/// The original's `job_of_unit`: the job a unit's kind does as a colonist, negative for a
/// kind that is not a colonist.
pub fn job_of_unit(game: &Game, unit_index: i16) -> i16 {
    let kind = unit_record(game, unit_index).kind();
    i16::from(unit_type_job(&game.unit_type_jobs, kind, "job_of_unit"))
}

/// The original's `is_colonist`: whether a unit's kind is a colonist rather than a ship, a
/// wagon or the like.
pub fn is_colonist(game: &Game, unit_index: i16) -> bool {
    let kind = unit_record(game, unit_index).kind();
    unit_type_job(&game.unit_type_jobs, kind, "is_colonist") >= 0
}

/// What [`cargo_holds_free`] finds: the slots a goods can go into and the amount they take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CargoRoom {
    pub usable_slots: i16,
    pub amount: i16,
}

/// The original's `cargo_holds_free`: how much more of `goods` a unit can take. Each unused
/// slot takes a full load; only a unit with no unused slot has its part-filled slots of that
/// goods counted.
pub fn cargo_holds_free(game: &Game, unit_index: i16, goods: i16) -> CargoRoom {
    let unit = unit_record(game, unit_index);
    let slots_of_kind = unit_type_byte(
        &game.unit_types,
        unit.kind(),
        HOLDS_OFFSET,
        "cargo_holds_free",
    );
    let slots_in_use = i16::from(unit.cargo_count());
    let unused_slots = i16::from(slots_of_kind) - slots_in_use;
    let mut room = CargoRoom {
        usable_slots: unused_slots,
        amount: unused_slots.wrapping_mul(FULL_SLOT_AMOUNT),
    };
    if unused_slots != 0 {
        return room;
    }
    for slot in 0..slots_in_use {
        if get_cargo(&game.units, unit_index, slot) != goods {
            continue;
        }
        let amount_held = get_cargo_amount(&game.units, unit_index, slot);
        if amount_held < FULL_SLOT_AMOUNT {
            room.usable_slots = room.usable_slots.wrapping_add(1);
            room.amount = room
                .amount
                .wrapping_add(FULL_SLOT_AMOUNT.wrapping_sub(amount_held));
        }
    }
    room
}

fn is_unit_number_in_use(game: &Game, unit_index: i16) -> bool {
    unit_index >= 0 && unit_index < game.header.unit_count()
}

/// Only the low byte of the number of the nation whose turn it is is compared.
fn is_of_turn_nation(game: &Game, unit: &Unit) -> bool {
    unit.owner_nation() == game.header.turn_nation() as u8
}

fn is_waiting(unit: &Unit) -> bool {
    matches!(unit.orders(), Orders::SENTRY | Orders::FORTIFIED)
}

fn is_laid_up(unit: &Unit) -> bool {
    unit.is_damaged() && unit.kind() != UnitKind::ARTILLERY
}

fn has_moves_left(game: &Game, unit_index: i16) -> bool {
    move_rate(game, unit_index) > unit_record(game, unit_index).moves_used()
}

fn can_be_moved_now(game: &Game, unit_index: i16) -> bool {
    let unit = unit_record(game, unit_index);
    is_of_turn_nation(game, unit)
        && !is_waiting(unit)
        && !is_laid_up(unit)
        && has_moves_left(game, unit_index)
}

fn is_unit_on_map(game: &Game, unit: &Unit) -> bool {
    on_map(game.map_size, i16::from(unit.x()), i16::from(unit.y()))
}

/// The original's `unit_is_active`: whether a unit can be given a move now. It must be a
/// unit of the nation whose turn it is, on the map, neither on sentry nor fortified, not a
/// damaged ship, and with part of its movement allowance left.
pub fn unit_is_active(game: &Game, unit_index: i16) -> bool {
    is_unit_number_in_use(game, unit_index)
        && is_unit_on_map(game, unit_record(game, unit_index))
        && can_be_moved_now(game, unit_index)
}

/// Added to a nation's number, in a byte, for the column the game gives the nation's units
/// that are in Europe.
const EUROPE_COLUMN_BASE: u8 = 236;

fn is_in_europe(unit: &Unit) -> bool {
    unit.x() == unit.owner_nation().wrapping_add(EUROPE_COLUMN_BASE)
}

/// The original's `unit_special_active`: [`unit_is_active`], which also accepts a unit in
/// Europe that follows a trade route.
pub fn unit_special_active(game: &Game, unit_index: i16) -> bool {
    if !is_unit_number_in_use(game, unit_index) {
        return false;
    }
    let unit = unit_record(game, unit_index);
    let is_trading_from_europe = unit.orders() == Orders::TRADE_ROUTE && is_in_europe(unit);
    (is_unit_on_map(game, unit) || is_trading_from_europe) && can_be_moved_now(game, unit_index)
}

/// The original's `enemy_is_active`: whether a unit of the nation whose turn it is still has
/// a move to make, whatever its orders. A unit whose column, read as a signed byte, is
/// negative is off the map and has none.
pub fn enemy_is_active(game: &Game, unit_index: i16) -> bool {
    if !is_unit_number_in_use(game, unit_index) {
        return false;
    }
    let unit = unit_record(game, unit_index);
    let is_off_map = (unit.x() as i8) < 0;
    !is_off_map
        && is_of_turn_nation(game, unit)
        && !is_laid_up(unit)
        && has_moves_left(game, unit_index)
}

const BLOCKADE_SPEED_ABOVE_MOVES: i16 = 3;
const GALLEON_BLOCKADE_BONUS: i16 = 3;
const BLOCKADE_SPEED_LOST_PER_CARGO_SLOT: i16 = 4;
const LEAST_BLOCKADE_SPEED: i16 = 1;

/// The original's `blockade_speed`: how fast a ship is at running or holding a blockade:
/// three more than its movement allowance, doubled for a privateer, three more again for a
/// galleon, less four for each cargo slot in use, and never below one.
pub fn blockade_speed(game: &Game, unit_index: i16) -> i16 {
    let unit = unit_record(game, unit_index);
    let unladen_speed = i16::from(move_rate(game, unit_index)) + BLOCKADE_SPEED_ABOVE_MOVES;
    let speed_of_kind = match unit.kind() {
        UnitKind::PRIVATEER => unladen_speed * 2,
        UnitKind::GALLEON => unladen_speed + GALLEON_BLOCKADE_BONUS,
        _ => unladen_speed,
    };
    let lost_to_cargo = i16::from(unit.cargo_count()) * BLOCKADE_SPEED_LOST_PER_CARGO_SLOT;
    max_int_1030_ead6(LEAST_BLOCKADE_SPEED, speed_of_kind - lost_to_cargo)
}

/// The original's `is_armed`: whether a unit's kind carries weapons: soldiers, dragoons,
/// artillery, armed braves and mounted warriors.
pub fn is_armed(game: &Game, unit_index: i16) -> bool {
    matches!(
        unit_record(game, unit_index).kind(),
        UnitKind::SOLDIERS
            | UnitKind::DRAGOONS
            | UnitKind::ARTILLERY
            | UnitKind::ARMED_BRAVES
            | UnitKind::MOUNTED_WARRIORS
    )
}

/// The original's `is_horse`: whether a unit's kind rides: dragoons, scouts, mounted braves
/// and mounted warriors.
pub fn is_horse(game: &Game, unit_index: i16) -> bool {
    matches!(
        unit_record(game, unit_index).kind(),
        UnitKind::DRAGOONS
            | UnitKind::SCOUTS
            | UnitKind::MOUNTED_BRAVES
            | UnitKind::MOUNTED_WARRIORS
    )
}

/// The number that stands for Europe where a colony's number is asked for.
pub const EUROPE: i16 = 999;

/// The original's `in_port`: whether a unit is in a colony, or in Europe when the colony's
/// number is [`EUROPE`].
pub fn in_port(game: &Game, unit_index: i16, colony: i16) -> bool {
    const ROUTINE: &str = "in_port";

    let unit = unit_record(game, unit_index);
    if colony == EUROPE {
        return is_in_europe(unit);
    }
    let colony_x_position = field_position::<Colony>(colony, colony::X_OFFSET);
    let colony_y_position = field_position::<Colony>(colony, colony::Y_OFFSET);
    unit.x() == table_byte(&game.colonies, colony_x_position, ROUTINE)
        && unit.y() == table_byte(&game.colonies, colony_y_position, ROUTINE)
}

/// The original's `free_galleon`: does nothing. Its body in the 1995 program is empty.
pub fn free_galleon(_unit_index: i16) {}

/// The original's `get_unit_region`: the number of the body of land a unit stands on, or -1
/// when it is on water or not on the map.
pub fn get_unit_region(game: &Game, unit_index: i16) -> i16 {
    let unit = unit_record(game, unit_index);
    land_region_at(game, i16::from(unit.x()), i16::from(unit.y()))
}

/// The original's `orders_sentry`: puts the unit the player is giving orders to on sentry
/// duty.
pub fn orders_sentry(game: &mut Game) {
    let position = field_position::<Unit>(game.header.selected_unit(), unit::ORDERS_OFFSET);
    *table_byte_mut(&mut game.units.records, position, "orders_sentry") = Orders::SENTRY.0;
}

/// The original's `clear_selected_orders`: takes the orders off the unit the player is
/// giving orders to.
pub fn clear_selected_orders(game: &mut Game) {
    let position = field_position::<Unit>(game.header.selected_unit(), unit::ORDERS_OFFSET);
    *table_byte_mut(&mut game.units.records, position, "clear_selected_orders") = Orders::NONE.0;
}

/// The original's `unspot_unit`: clears the flags a unit keeps beside its owner, which say
/// who has seen it. "No unit" is left alone.
pub fn unspot_unit(game: &mut Game, unit_index: i16) {
    if unit_index < 0 {
        return;
    }
    let position = field_position::<Unit>(unit_index, unit::OWNER_AND_FLAGS_OFFSET);
    *table_byte_mut(&mut game.units.records, position, "unspot_unit") &= unit::OWNER_NATION_MASK;
}

/// The original's `order_to`: sends a unit on a mission to a square. Only the low byte of
/// each number is kept.
pub fn order_to(game: &mut Game, unit_index: i16, mission: i16, x: i16, y: i16) {
    let orders_given = [
        (unit::MISSION_OFFSET, mission as u8),
        (unit::ORDERS_OFFSET, Orders::MISSION.0),
        (unit::DESTINATION_X_OFFSET, x as u8),
        (unit::DESTINATION_Y_OFFSET, y as u8),
    ];
    for (field_offset, byte) in orders_given {
        let position = field_position::<Unit>(unit_index, field_offset);
        *table_byte_mut(&mut game.units.records, position, "order_to") = byte;
    }
}

/// The original's `check_for_colonist`: notes that a unit is a colonist, and that it is a
/// pioneer. What was noted before is never taken back.
pub fn check_for_colonist(
    game: &Game,
    unit_index: i16,
    is_colonist_found: &mut bool,
    is_pioneer_found: &mut bool,
) {
    if job_of_unit(game, unit_index) >= 0 {
        *is_colonist_found = true;
    }
    if unit_record(game, unit_index).kind() == UnitKind::PIONEERS {
        *is_pioneer_found = true;
    }
}

const NOTHING: u8 = 0;
const HAMMERS_OF_TEMPORARY_KIND: u8 = 1;

/// The original's `make_fake_type`: makes the temporary kind of unit one that looks as
/// asked and attacks and defends with the given strength, has no name, moves, holds or
/// guns, and costs one hammer. Only the low bytes of the icon and the strength are kept.
pub fn make_fake_type(game: &mut Game, icon: i16, strength: i16) {
    let fields = [
        (unit_type::NAME_OFFSET, NOTHING),
        (unit_type::NAME_OFFSET + 1, NOTHING),
        (unit_type::ICON_OFFSET, icon as u8),
        (unit_type::DEFENCE_OFFSET, strength as u8),
        (unit_type::ATTACK_OFFSET, strength as u8),
        (unit_type::HOLDS_OFFSET, NOTHING),
        (unit_type::MOVES_OFFSET, NOTHING),
        (unit_type::GUNS_OFFSET, NOTHING),
        (unit_type::HAMMERS_OFFSET, HAMMERS_OF_TEMPORARY_KIND),
    ];
    let temporary_kind = &mut game.unit_types[UnitKind::TEMPORARY.0 as usize];
    for (field_offset, byte) in fields {
        temporary_kind.0[field_offset] = byte;
    }
}

const FARTHEST_DISTANCE: i16 = 9999;
const NO_UNIT_FOUND: i16 = -1;

/// The original's `find_my_close_unit`: the unit of a nation nearest to a square, leaving
/// out one unit; the last of those equally near, and -1 when the nation has no other unit.
/// How far it is, 9999 for none, is noted in the game.
pub fn find_my_close_unit(game: &mut Game, nation: u8, unit_left_out: i16, x: i16, y: i16) -> i16 {
    let mut nearest_unit = NO_UNIT_FOUND;
    let mut nearest_distance = FARTHEST_DISTANCE;
    for unit_index in 0..game.header.unit_count() {
        let unit = unit_record(game, unit_index);
        if unit.owner_nation() != nation || unit_index == unit_left_out {
            continue;
        }
        let distance = xy_dist(
            x.wrapping_sub(i16::from(unit.x())),
            y.wrapping_sub(i16::from(unit.y())),
        );
        if distance <= nearest_distance {
            nearest_unit = unit_index;
            nearest_distance = distance;
        }
    }
    game.nearest_unit_distance = nearest_distance;
    nearest_unit
}

/// The original's `get_next_active_unit`: the next unit after a unit, going round from the
/// last to the first, that can be given orders now; the unit itself when no other can and
/// it can; -1 when none can. From a number that is no unit's the search starts at the
/// first unit.
pub fn get_next_active_unit(game: &Game, unit_index: i16) -> i16 {
    let unit_count = game.header.unit_count();
    let is_unit_given = unit_index >= 0 && unit_index < unit_count;
    if !is_unit_given && unit_count == 0 {
        return NO_UNIT_FOUND;
    }
    let (unit_before_first_looked_at, last_unit_looked_at) = if is_unit_given {
        (unit_index, unit_index)
    } else {
        (NO_UNIT_FOUND, unit_count.wrapping_sub(1))
    };
    let mut candidate = unit_before_first_looked_at;
    loop {
        candidate = candidate.wrapping_add(1);
        if candidate >= unit_count {
            candidate = 0;
        }
        if unit_special_active(game, candidate) {
            return candidate;
        }
        if candidate == last_unit_looked_at {
            return NO_UNIT_FOUND;
        }
    }
}
