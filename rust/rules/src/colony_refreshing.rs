//! Bringing the current colony's counts and production up to date.

use crate::colony_production::compute_colony_yield;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::stack_counts::reset_colony_units;
use crate::window_classes::ReportWindowParts;

/// The original's `compute_colony_dynamic`: recounts the units on the current colony's
/// square, then works out what the colony makes and uses this turn.
pub fn compute_colony_dynamic(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    reset_colony_units(game, host, controls, report, fonts);
    compute_colony_yield(game);
}
