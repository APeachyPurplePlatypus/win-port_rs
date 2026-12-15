//! Puts a unit on top of the stack on a square, marking the square as holding units: a unit
//! moved there, or a unit made for the moment and added after the game's units.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{feature_set, lost_city_at, owner_set, UNIT_FEATURE};
use crate::map_searches::top_unit_in_square;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::ownership::set_owner;
use crate::popup_text::PopupFonts;
use crate::unit::{Unit, UnitKind};
use crate::unit_chain::pick_up_unit;
use crate::unit_facts::make_fake_type;
use crate::window_classes::ReportWindowParts;

const NO_UNIT: i16 = -1;
/// What a unit made for the moment has for its home colony and for its mission.
const NO_HOME: i8 = -1;
const FAKE_UNIT_MISSION: i8 = 0x2d;
/// Where a unit made by `make_fake_unit_2` stands before it is put down.
const NOWHERE: u8 = 0xff;

/// The square a unit is put down on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Square {
    pub x: i16,
    pub y: i16,
}

/// The original's `put_down_unit`: puts a unit on top of the stack on a square, its position
/// kept as bytes. On a square of the map that held no unit, the square is marked as holding
/// units and as held by the unit's nation, unless a tribe's unit stands on rumours of a lost
/// city.
pub fn put_down_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    square: Square,
    fonts: PopupFonts,
) {
    let Square { x, y } = square;
    let unit_beneath = top_unit_in_square(game, host, controls, report, x, y, fonts);
    let unit = unit_record_mut(game, unit_index, "put_down_unit");
    unit.set_position(x as u8, y as u8);
    unit.set_unit_above(NO_UNIT);
    unit.set_unit_below(unit_beneath);
    let nation = unit.owner_nation();
    if unit_beneath >= 0 {
        unit_record_mut(game, unit_beneath, "put_down_unit").set_unit_above(unit_index);
        return;
    }
    if !on_map(game.map_size, x, y) {
        return;
    }
    feature_set(game, x, y, i16::from(UNIT_FEATURE), true);
    if nation < EUROPEAN_NATION_COUNT || !lost_city_at(game, x, y) {
        owner_set(game, x, y, i16::from(nation));
    }
}

/// The original's `relocate_unit`: takes a unit off its square and puts it on top of the
/// stack on another.
pub fn relocate_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    square: Square,
    fonts: PopupFonts,
) {
    pick_up_unit(game, unit_index);
    put_down_unit(game, host, controls, report, unit_index, square, fonts);
}

/// The original's `make_fake_unit`: adds a unit of the kind kept for the moment after the
/// game's units, the kind given the picture and strength asked for, and puts it down on a
/// square. Gives the new unit's number.
#[allow(clippy::too_many_arguments)]
pub fn make_fake_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    icon: i16,
    square: Square,
    owner: i16,
    strength: i16,
    fonts: PopupFonts,
) -> i16 {
    make_fake_type(game, icon, strength);
    let unit_index = add_unit_owned_by(game, owner, "make_fake_unit");
    let unit = &mut game.units.records[unit_index as usize];
    unit.set_kind(UnitKind::TEMPORARY);
    unit.set_home(NO_HOME);
    unit.set_mission(FAKE_UNIT_MISSION);
    unit.set_cargo_count(0);
    put_down_unit(game, host, controls, report, unit_index, square, fonts);
    unit_index
}

/// The original's `make_fake_unit_2`: adds a ship of the first kind, or colonists where
/// `kind` is nought, after the game's units, and puts it down on a square. Gives the new
/// unit's number.
#[allow(clippy::too_many_arguments)]
pub fn make_fake_unit_2(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    kind: i16,
    square: Square,
    owner: i16,
    fonts: PopupFonts,
) -> i16 {
    let unit_index = add_unit_owned_by(game, owner, "make_fake_unit_2");
    let unit = &mut game.units.records[unit_index as usize];
    unit.set_position(NOWHERE, NOWHERE);
    unit.set_kind(match kind {
        0 => UnitKind::COLONISTS,
        _ => UnitKind::FIRST_SHIP,
    });
    unit.set_home(NO_HOME);
    unit.set_cargo_count(0);
    put_down_unit(game, host, controls, report, unit_index, square, fonts);
    unit_index
}

/// Counts one unit more and gives the record that count newly takes in its owner's hands.
fn add_unit_owned_by(game: &mut Game, owner: i16, routine: &str) -> i16 {
    let unit_index = game.header.unit_count();
    game.header.set_unit_count(unit_index.wrapping_add(1));
    let record = record_in_table(game, unit_index, routine);
    set_owner(&mut game.units, record, owner);
    unit_index
}

fn unit_record_mut<'game>(
    game: &'game mut Game,
    unit_index: i16,
    routine: &str,
) -> &'game mut Unit {
    let record = record_in_table(game, unit_index, routine);
    &mut game.units.records[record]
}

/// Panics past the unit table, naming `routine`: the original would write over whatever lies
/// beside it.
fn record_in_table(game: &Game, unit_index: i16, routine: &str) -> usize {
    let capacity = game.units.records.len();
    usize::try_from(unit_index)
        .ok()
        .filter(|&record| record < capacity)
        .unwrap_or_else(|| {
            panic!("{routine} writes unit {unit_index}, past the {capacity} the table holds")
        })
}
