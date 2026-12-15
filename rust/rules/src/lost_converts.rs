//! Converts who wander off on their own and, in time, lose their faith and leave.

use crate::colonist::CONVERT;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Handlers, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::is_city;
use crate::map_redraw::{draw_map_region, force_map};
use crate::mini_map_highlight::MiniMapPicture;
use crate::nation::is_played_by_a_person;
use crate::popup_text::PopupFonts;
use crate::stack::{stack_check, UNITS};
use crate::text_dialogs::popm;
use crate::unit::UnitKind;
use crate::unit_removal::delete_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "unit_rules";

/// How many turns a convert may stray before it leaves; it goes on the turn after.
const TURNS_A_CONVERT_STRAYS: u8 = 8;
const NO_SETTLEMENT: i16 = 0;
const UNITS_OF_A_LONE_UNIT: i16 = 1;
const LEAVING_TEXT: &[u8] = b"DEADCONVERTS";
const LEAVING_FIGURE: i16 = 4;
const UNIT_KEPT: i16 = 1;
const UNIT_REMOVED: i16 = 0;

/// The original's `unit_rules`: a convert on the map, outside any settlement and alone on its
/// square, strays one turn further; past the last turn it may stray, it is removed, and a
/// person who owned it sees its square drawn afresh and is told it left. Gives 0 when the unit
/// was removed, else 1.
#[allow(clippy::too_many_arguments)]
pub fn unit_rules(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    unit_index: i16,
    fonts: PopupFonts,
) -> i16 {
    let unit = game.units.records[unit_index as usize];
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    if !on_map(game.map_size, x, y) || !is_straying_convert(game, unit_index) {
        return UNIT_KEPT;
    }
    let turns_strayed = unit.counter().wrapping_add(1);
    game.units.records[unit_index as usize].set_counter(turns_strayed);
    if turns_strayed <= TURNS_A_CONVERT_STRAYS {
        return UNIT_KEPT;
    }
    let owner = i16::from(unit.owner_nation());
    if is_played_by_a_person(&game.nation_texts, owner, ROUTINE) {
        force_map(game, host, controls, report, x, y, fonts);
    }
    delete_unit(game, unit_index);
    if is_played_by_a_person(&game.nation_texts, owner, ROUTINE) {
        draw_map_region(
            game, host, controls, report, mini_map, x, y, 1, 1, true, fonts,
        );
        popm(
            game,
            host,
            controls,
            report,
            LEAVING_TEXT,
            LEAVING_FIGURE,
            fonts,
        );
    }
    UNIT_REMOVED
}

fn is_straying_convert(game: &mut Game, unit_index: i16) -> bool {
    let unit = game.units.records[unit_index as usize];
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    unit.kind() == UnitKind::COLONISTS
        && i16::from(unit.specialty().0) == CONVERT
        && is_city(game, x, y) < NO_SETTLEMENT
        && stack_check(game, unit_index, UNITS) <= UNITS_OF_A_LONE_UNIT
}
