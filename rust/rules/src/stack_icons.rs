//! The icon a stack of units is drawn with.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::find_colony;
use crate::popup_text::PopupFonts;
use crate::unit::{Unit, UnitKind};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_table::UNIT_TABLE_CAPACITY;
use crate::unit_type::{unit_type_byte, ICON_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "stack_icon";
/// Given for a stack drawn without an icon.
pub const NO_ICON: i16 = -1;
const NO_UNIT: i16 = -1;

/// What [`stack_icon`] finds: the icon, or [`NO_ICON`], and whether the stack holds more
/// than one unit, which is left unset when a colony stands on the square.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackIcon {
    pub icon: i16,
    pub has_more_units: Option<bool>,
}

fn unit_record(game: &Game, unit: i16) -> Unit {
    *game.units.records.get(unit as usize).unwrap_or_else(|| {
        panic!("{ROUTINE} reads unit {unit}, past the {UNIT_TABLE_CAPACITY} the table holds")
    })
}

/// The ships a stack's icon is taken from. The man-o'-war, the last kind of ship, is left
/// out.
fn is_carrier_shown(kind: UnitKind) -> bool {
    (UnitKind::FIRST_SHIP.0..=UnitKind::FRIGATE.0).contains(&kind.0)
}

fn icon_of(game: &Game, unit: i16) -> i16 {
    let kind = unit_record(game, unit).kind();
    i16::from(unit_type_byte(&game.unit_types, kind, ICON_OFFSET, ROUTINE))
}

fn last_ship_in_stack(game: &Game, top: i16) -> i16 {
    let mut ship = NO_UNIT;
    let mut unit = top;
    while unit >= 0 {
        if is_carrier_shown(unit_record(game, unit).kind()) {
            ship = unit;
        }
        unit = next_unit(&game.units, unit);
    }
    ship
}

/// The original's `stack_icon`: the icon to draw `unit`'s stack with. For a stack seen from
/// outside (`own` nought) it is the last ship in the stack, or else the top unit; for one's
/// own unit shown alone (`own` and `alone` both set) the unit's own; for one's own unit in a
/// stack, the last ship's, unless the unit is a ship itself or there is none. A stack seen
/// from outside or in a stack is not drawn on a colony's square.
#[allow(clippy::too_many_arguments)]
pub fn stack_icon(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    own: i16,
    alone: i16,
    fonts: PopupFonts,
) -> StackIcon {
    let is_shown_alone = own != 0 && alone != 0;
    if !is_shown_alone {
        let record = unit_record(game, unit);
        let (x, y) = (i16::from(record.x()), i16::from(record.y()));
        if find_colony(game, host, controls, report, x, y, fonts) >= 0 {
            return StackIcon {
                icon: NO_ICON,
                has_more_units: None,
            };
        }
    }
    let top = top_unit(&game.units, unit);
    let has_more_units = Some(next_unit(&game.units, top) >= 0);
    if is_shown_alone {
        return StackIcon {
            icon: icon_of(game, unit),
            has_more_units,
        };
    }
    let shown_unit = if own == 0 { top } else { unit };
    let ship = last_ship_in_stack(game, top);
    let icon = if own != 0 && (is_carrier_shown(unit_record(game, shown_unit).kind()) || ship < 0) {
        NO_ICON
    } else if ship >= 0 {
        icon_of(game, ship)
    } else {
        icon_of(game, shown_unit)
    };
    StackIcon {
        icon,
        has_more_units,
    }
}
