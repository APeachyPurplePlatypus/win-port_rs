//! Wiping a whole tribe's settlements off the map.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::popup_text::PopupFonts;
use crate::village_removal::delete_village;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "kill_tribe";

/// The original's `kill_tribe`: deletes every settlement of `tribe`, from the last
/// settlement to the first, so that those still to be looked at keep their numbers.
pub fn kill_tribe(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    tribe: i16,
    fonts: PopupFonts,
) {
    let owner = tribe.wrapping_add(i16::from(EUROPEAN_NATION_COUNT)) as u8;
    for settlement in (0..game.header.settlement_count()).rev() {
        if owner_of(game, settlement) == owner {
            delete_village(game, host, controls, report, settlement, fonts);
        }
    }
}

fn owner_of(game: &Game, settlement: i16) -> u8 {
    match game.settlements.get(settlement as usize) {
        Some(record) => record.owner(),
        None => panic!("{ROUTINE} reads settlement {settlement}"),
    }
}
