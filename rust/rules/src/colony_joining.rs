//! A unit on a colony's square joining the colony's people.

use crate::colony_base::compute_colony_parameters;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::job_moves::try_to_set_job;
use crate::job_setting::set_job;
use crate::land_claims::colony_indian_table;
use crate::popup_text::PopupFonts;
use crate::unit_chain::guy_number_of_unit;
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;

/// The job a joining unit is given: the first, which the colony's people choose among.
const FIRST_JOB: i16 = 0;

/// The original's `colony_add_unit`: a unit on a colony's square asks to join its people,
/// as a person moving it onto the colony screen does: the colony is made current and worked
/// out afresh, and the unit is moved to the first job past the advisor's objections and a
/// tribe's claim on the land. Gives nought when the unit joined.
#[allow(clippy::too_many_arguments)]
pub fn colony_add_unit(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony_screen: &mut Screen,
    colony: i16,
    unit_index: i16,
    fonts: PopupFonts,
) -> i16 {
    let colonist = refreshed_colonist(
        game, host, clock, controls, report, colony, unit_index, fonts,
    );
    try_to_set_job(
        game,
        host,
        clock,
        controls,
        report,
        colony_screen,
        colonist,
        FIRST_JOB,
        fonts,
    )
}

/// The original's `colony_add_unit_2`: a unit on a colony's square joins its people at the
/// first job, without objections: the colony is made current and worked out afresh first.
#[allow(clippy::too_many_arguments)]
pub fn colony_add_unit_2(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony: i16,
    unit_index: i16,
    fonts: PopupFonts,
) {
    let colonist = refreshed_colonist(
        game, host, clock, controls, report, colony, unit_index, fonts,
    );
    // BUG(1995) B122: the original gives back a word of its frame it never set, which its only
    // caller ignores.
    set_job(
        game, host, clock, controls, report, colonist, FIRST_JOB, fonts,
    );
}

/// Makes the colony current, works out its claims and its people afresh, and gives the
/// number the unit has among its people.
#[allow(clippy::too_many_arguments)]
fn refreshed_colonist(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony: i16,
    unit_index: i16,
    fonts: PopupFonts,
) -> i16 {
    set_colony(game, colony);
    colony_indian_table(game, host, controls, report, fonts);
    compute_colony_parameters(game, host, clock, controls, report, fonts);
    guy_number_of_unit(game, unit_index)
}
