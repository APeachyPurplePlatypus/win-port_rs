//! The panels of the colony screen, one of which is chosen at a time.

use crate::game::Game;
use crate::indicators::{COLONY_MAP_INDICATOR, MARKET_INDICATOR, REDRAW_WHOLE};
use crate::placeholders::{
    draw_colonists, draw_colony_map, draw_colony_ships, draw_market, draw_miscellaneous,
};

pub const COLONY_MAP_PANEL: i16 = 0;
pub const COLONISTS_PANEL: i16 = 1;
pub const COLONY_SHIPS_PANEL: i16 = 2;
pub const MISCELLANEOUS_PANEL: i16 = 3;
pub const MARKET_PANEL: i16 = 4;

/// The original's `colony_cursor_update`: flips the colony screen's toggle and redraws the
/// chosen panel. The colony map and the market are redrawn only while their indicators'
/// statuses are clear.
pub fn colony_cursor_update(game: &mut Game) {
    game.panel_toggle = i16::from(game.panel_toggle == 0);
    let is_clear = |indicator: usize| game.indicators[indicator].status == 0;
    let redraw: fn(i16) = match game.panel_mode {
        COLONISTS_PANEL => draw_colonists,
        COLONY_MAP_PANEL if is_clear(COLONY_MAP_INDICATOR) => draw_colony_map,
        MARKET_PANEL if is_clear(MARKET_INDICATOR) => draw_market,
        MISCELLANEOUS_PANEL => draw_miscellaneous,
        COLONY_SHIPS_PANEL => draw_colony_ships,
        _ => return,
    };
    redraw(REDRAW_WHOLE);
}
