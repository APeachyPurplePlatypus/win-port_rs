//! Puts a unit on top of the stack on a square, marking the square as holding units.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{feature_set, lost_city_at, owner_set, UNIT_FEATURE};
use crate::map_searches::top_unit_in_square;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::popup_text::PopupFonts;
use crate::unit::Unit;
use crate::window_classes::ReportWindowParts;

const NO_UNIT: i16 = -1;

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
    report: &ReportWindowParts,
    unit_index: i16,
    square: Square,
    fonts: PopupFonts,
) {
    let Square { x, y } = square;
    let unit_beneath = top_unit_in_square(game, host, controls, report, x, y, fonts);
    let unit = unit_record_mut(game, unit_index);
    unit.set_position(x as u8, y as u8);
    unit.set_unit_above(NO_UNIT);
    unit.set_unit_below(unit_beneath);
    let nation = unit.owner_nation();
    if unit_beneath >= 0 {
        unit_record_mut(game, unit_beneath).set_unit_above(unit_index);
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

/// Panics past the unit table: the original would write over whatever lies beside it.
fn unit_record_mut(game: &mut Game, unit_index: i16) -> &mut Unit {
    let capacity = game.units.records.len();
    usize::try_from(unit_index)
        .ok()
        .and_then(|index| game.units.records.get_mut(index))
        .unwrap_or_else(|| {
            panic!("put_down_unit writes unit {unit_index}, past the {capacity} the table holds")
        })
}
