//! The three indicators of the screen that are redrawn when their status is cleared: the
//! first, the market and the colony map.

use crate::game::Game;
use crate::placeholders::{draw_colony_map, draw_market, empty_1010_be3e, empty_1010_e1aa};

/// How many indicators there are.
pub const INDICATOR_COUNT: usize = 3;

/// What an indicator's paired value is set to when its status is clear.
pub const CLEARED_PAIRED_VALUE: u8 = 0xfe;

/// The indicator of the market.
pub const MARKET_INDICATOR: usize = 1;
/// The indicator of the colony map.
pub const COLONY_MAP_INDICATOR: usize = 2;

/// What each indicator's redraw is asked to draw.
pub const REDRAW_WHOLE: i16 = 1;

/// One indicator's two bytes, which the original keeps next to each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Indicator {
    pub paired_value: u8,
    pub status: u8,
}

/// The original's `refresh_three_indicators`: clears the three indicators' statuses, lets
/// them be worked out again, redraws each one whose status went from set to clear, and
/// resets the paired value of each one whose status is clear.
pub fn refresh_three_indicators(game: &mut Game) {
    let statuses_before = game.indicators.map(|indicator| indicator.status);
    for indicator in &mut game.indicators {
        indicator.status = 0;
    }
    empty_1010_e1aa();
    let redraws: [fn(i16); INDICATOR_COUNT] = [empty_1010_be3e, draw_market, draw_colony_map];
    for ((indicator, status_before), redraw) in
        game.indicators.iter().zip(statuses_before).zip(redraws)
    {
        if indicator.status == 0 && status_before != 0 {
            redraw(REDRAW_WHOLE);
        }
    }
    for indicator in &mut game.indicators {
        if indicator.status == 0 {
            indicator.paired_value = CLEARED_PAIRED_VALUE;
        }
    }
}
