//! What a European power comes to see around a colony.

use crate::colony::{self, Colony};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::site_loc;
use crate::map_searches::find_colony;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte_mut};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "coronado_colony";
/// How many squares each way of the colony the power comes to see.
const SIGHT_REACH: i16 = 5;
/// A square's site byte marks each power that has seen it in its high four bits.
const FIRST_SEEN_BIT: u16 = 0x10;
const NOT_YET_SEEN: u8 = 0;
const SEEN: u8 = 1;

/// The original's `coronado_colony`: `nation` comes to see every square within five of the
/// colony, and comes to know each colony on them it did not know, as having no buildings
/// yet seen.
#[allow(clippy::too_many_arguments)]
pub fn coronado_colony(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony_index: i16,
    nation: i16,
    fonts: PopupFonts,
) {
    let colony = &game.colonies[colony_index as usize];
    let (colony_x, colony_y) = (i16::from(colony.x()), i16::from(colony.y()));
    let seen_bit = (FIRST_SEEN_BIT << nation) as u8;
    for x in colony_x - SIGHT_REACH..=colony_x + SIGHT_REACH {
        for y in colony_y - SIGHT_REACH..=colony_y + SIGHT_REACH {
            if !on_map(game.map_size, x, y) {
                continue;
            }
            *site_loc(game, x, y) |= seen_bit;
            let found = find_colony(game, host, controls, report, x, y, fonts);
            if found >= 0 {
                come_to_know(game, found, nation);
            }
        }
    }
}

fn come_to_know(game: &mut Game, colony_index: i16, nation: i16) {
    let population_seen = seen_byte(game, colony_index, colony::POPULATION_SEEN_OFFSET, nation);
    if *population_seen != NOT_YET_SEEN {
        return;
    }
    *population_seen = SEEN;
    *seen_byte(game, colony_index, colony::BUILDINGS_SEEN_OFFSET, nation) = NOT_YET_SEEN;
}

/// The byte of a colony's record at `offset` kept for `nation`.
fn seen_byte(game: &mut Game, colony_index: i16, offset: usize, nation: i16) -> &mut u8 {
    let position = field_position::<Colony>(colony_index, offset) + i32::from(nation);
    table_byte_mut(&mut game.colonies, position, ROUTINE)
}
