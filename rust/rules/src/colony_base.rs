//! What the colony screen works out about the current colony before it shows it.

use crate::colony_people::sort_colonists_by_profession;
use crate::colony_refreshing::compute_colony_dynamic;
use crate::control_chain::Controls;
use crate::field_assignment::preassign_colonists_to_fields;
use crate::field_status::colony_field_table;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::land_taking::pick_up_invalid_colonists;
use crate::placeholders::{
    draw_colonists, draw_colony_map, draw_colony_ships, draw_market, draw_miscellaneous,
    empty_1010_bddc, empty_1010_bdf8, empty_1010_be3e, empty_1010_bf37,
};
use crate::popup_text::PopupFonts;
use crate::stack_counts::colony_cargo_units;
use crate::window_classes::ReportWindowParts;

const FIRST_CARRIER: i16 = 0;

/// The original's `compute_colony_base_parameters`: marks the current colony's squares,
/// takes its colonists off squares they may not work, puts those who work no field to work
/// on its land, sorts them by their jobs, and counts the units on its square that can carry
/// cargo, picking and lighting the first.
pub fn compute_colony_base_parameters(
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
    fonts: PopupFonts,
) {
    colony_field_table(game, host, controls, report, fonts);
    pick_up_invalid_colonists(game, host, controls, report, fonts);
    preassign_colonists_to_fields(game, host, clock, controls, report, fonts);
    sort_colonists_by_profession(game);
    game.colony_square_carriers = colony_cargo_units(game, host, controls, report, fonts);
    game.selected_carrier = FIRST_CARRIER;
    game.highlighted_carrier = FIRST_CARRIER;
}

/// The original's `compute_colony_parameters`: works out the current colony as
/// [`compute_colony_base_parameters`] does, then recounts the units on its square and what
/// it makes.
pub fn compute_colony_parameters(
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
    fonts: PopupFonts,
) {
    compute_colony_base_parameters(game, host, clock, controls, report, fonts);
    compute_colony_dynamic(game, host, controls, report, fonts);
}

/// The original's `colony_panels_reset`: works out the current colony as
/// [`compute_colony_parameters`] does, then resets each of the colony screen's panels, none
/// of which does anything.
pub fn colony_panels_reset(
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
    fonts: PopupFonts,
) {
    const UNREAD: i16 = 0;
    compute_colony_parameters(game, host, clock, controls, report, fonts);
    empty_1010_bddc();
    empty_1010_bdf8(UNREAD);
    draw_colony_map(UNREAD);
    draw_colonists(UNREAD);
    draw_market(UNREAD);
    empty_1010_bf37(UNREAD, UNREAD);
    draw_colony_ships(UNREAD);
    draw_miscellaneous(UNREAD);
    empty_1010_be3e(UNREAD);
}
