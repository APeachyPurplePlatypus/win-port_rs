//! Mines a colony works running out.

use crate::colony_announcement::possible_popup;
use crate::colony_fields::get_field;
use crate::colony_people::get_job;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_planes::feature_set;
use crate::popup_text::PopupFonts;
use crate::resources::resource_at;
use crate::window_classes::ReportWindowParts;

const COLONY_MAP_ROWS: i16 = 5;
/// The original reads one column past the colony's map; no field lies there, so nobody is
/// found working it.
const LAST_COLUMN_READ: i16 = 5;
const MIDDLE_OF_COLONY_MAP: i16 = 2;

const ORE_MINER: i16 = 6;
const SILVER_MINER: i16 = 7;
/// The resources a miner's square loses once it is worked.
const RESOURCES_MINED_OUT: [i16; 2] = [0x0c, 6];
const DEPLETED_FEATURE: i16 = 0x04;

const DEPLETION_TEXT: &[u8] = b"DEPLETION";
const COLONY_MODE_KEPT: i16 = -1;
const DEPLETION_FIGURE: i16 = 3;
const NO_SOUND: i16 = 0;

/// The original's `colony_depletion`: every square of the current colony's map where a
/// miner works a resource that runs out loses it, and each such square is announced.
pub fn colony_depletion(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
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
    for row in 0..COLONY_MAP_ROWS {
        for column in 0..=LAST_COLUMN_READ {
            let Some((x, y)) = mined_out_square(game, column, row) else {
                continue;
            };
            feature_set(game, x, y, DEPLETED_FEATURE, true);
            announce_depletion(game, host, controls, report, (x, y), fonts);
        }
    }
}

/// The square of a place of the colony's map, where a miner works a resource that runs out.
fn mined_out_square(game: &Game, column: i16, row: i16) -> Option<(i16, i16)> {
    let colonist = get_field(game, column, row);
    if colonist < 0 {
        return None;
    }
    let job = get_job(game, i16::from(colonist));
    if job != ORE_MINER && job != SILVER_MINER {
        return None;
    }
    let colony = &game.colonies[game.current.colony_record];
    let x = i16::from(colony.x()) + column - MIDDLE_OF_COLONY_MAP;
    let y = i16::from(colony.y()) + row - MIDDLE_OF_COLONY_MAP;
    RESOURCES_MINED_OUT
        .contains(&resource_at(game, x, y))
        .then_some((x, y))
}

fn announce_depletion(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    square: (i16, i16),
    fonts: PopupFonts,
) {
    let may_zoom = i16::from(!game.has_zoomed_to_the_colony);
    let has_zoomed = possible_popup(
        game,
        host,
        controls,
        report,
        DEPLETION_TEXT,
        may_zoom,
        COLONY_MODE_KEPT,
        square,
        DEPLETION_FIGURE,
        NO_SOUND,
        fonts,
    );
    game.has_zoomed_to_the_colony |= has_zoomed;
}
