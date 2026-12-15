//! Fortifying the selected unit, once the player agrees where a colony at peace is near.

use crate::control_chain::Controls;
use crate::diplomacy::get_treaty;
use crate::directions::DIRECTION_COUNT;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_planes::is_colony;
use crate::message_arguments::popup_say;
use crate::nation_words::get_name;
use crate::popup_text::PopupFonts;
use crate::sound::sound_play;
use crate::text_dialogs::popm;
use crate::unit::Orders;
use crate::unit_table::UNIT_TABLE_CAPACITY;
use crate::unit_turn::end_unit_turn;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "orders_fortify";
/// The bit of a treaty that says two nations are at peace.
const AT_PEACE: i16 = 0x40;
const HAVE_TREATY: &[u8] = b"HAVETREATY";
const NATION_SLOT: i16 = 0;
const FIGURE: i16 = 1;
/// The answer that fortifies the unit all the same.
const FORTIFY_ANYWAY: i16 = 2;
const COCKING_GUN: u16 = 0x58;

/// The first power, other than `nation`, with a colony beside the square and a treaty of
/// peace with `nation`.
fn neighbour_at_peace(game: &Game, nation: i16, x: i16, y: i16) -> Option<i16> {
    (0..DIRECTION_COUNT).find_map(|direction| {
        let neighbour_x = i16::from(game.steps.column_steps[direction]).wrapping_add(x);
        let neighbour_y = i16::from(game.steps.row_steps[direction]).wrapping_add(y);
        let owner = is_colony(game, neighbour_x, neighbour_y);
        let is_foreign = owner >= 0 && owner != nation;
        let is_at_peace =
            is_foreign && get_treaty(&game.nations, &game.tribes, nation, owner) & AT_PEACE != 0;
        is_at_peace.then_some(owner)
    })
}

/// The original's `orders_fortify`: fortifies the selected unit and ends its turn. Beside a
/// colony of a power at peace with the unit's owner, the player is asked first, and any
/// answer but the one that goes ahead leaves the unit as it is.
pub fn orders_fortify(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let unit = game.header.selected_unit();
    let record = game.units.records.get(unit as usize).unwrap_or_else(|| {
        panic!("{ROUTINE} reads unit {unit}, past the {UNIT_TABLE_CAPACITY} the table holds")
    });
    let nation = i16::from(record.owner_nation());
    let (x, y) = (i16::from(record.x()), i16::from(record.y()));
    if let Some(neighbour) = neighbour_at_peace(game, nation, x, y) {
        popup_say(game, NATION_SLOT, get_name(game, neighbour));
        if popm(game, host, controls, report, HAVE_TREATY, FIGURE, fonts) != FORTIFY_ANYWAY {
            return;
        }
    }
    sound_play(game, host, COCKING_GUN);
    let record = &mut game.units.records[unit as usize];
    record.set_orders(Orders::FORTIFY);
    record.set_counter(0);
    end_unit_turn(game, unit);
}
