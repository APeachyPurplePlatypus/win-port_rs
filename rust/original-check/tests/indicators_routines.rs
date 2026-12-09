//! Clearing the three indicators of the screen, and redrawing the colony screen's chosen
//! panel, give the same results as the original routines.
//!
//! Every byte is handed over as it is and nothing is worked out from it, so nothing is left
//! out for the oracle's wider `int`.

use colonization_rules::colony_panels::colony_cursor_update;
use colonization_rules::game::Game;
use colonization_rules::indicators::{
    refresh_three_indicators, Indicator, COLONY_MAP_INDICATOR, INDICATOR_COUNT, MARKET_INDICATOR,
};
use original_check::assert_matches_original;

/// Clear, set and the largest status; nought, a small number, the cleared value and the
/// largest byte as the paired value.
const STATUSES: [u8; 3] = [0, 1, 0xff];
const PAIRED_VALUES: [u8; 4] = [0, 7, 0xfe, 0xff];

fn every_indicator() -> impl Iterator<Item = Indicator> {
    STATUSES.into_iter().flat_map(|status| {
        PAIRED_VALUES
            .into_iter()
            .map(move |paired_value| Indicator {
                paired_value,
                status,
            })
    })
}

/// Every status and paired value for each of the three indicators.
#[test]
fn refresh_three_indicators_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first in every_indicator() {
        for second in every_indicator() {
            for third in every_indicator() {
                let indicators: [Indicator; INDICATOR_COUNT] = [first, second, third];
                for indicator in indicators {
                    oracle_input.extend(i16::from(indicator.paired_value).to_le_bytes());
                    oracle_input.extend(i16::from(indicator.status).to_le_bytes());
                }

                let mut game = Game::blank();
                game.indicators = indicators;
                refresh_three_indicators(&mut game);
                for indicator in game.indicators {
                    ported_results.extend([indicator.paired_value, indicator.status]);
                }
            }
        }
    }
    assert_matches_original("refresh_three_indicators", &oracle_input, &ported_results);
}

/// Toggles of nought, one and others; every panel and one each side of them; each status of
/// the two indicators that hold back a redraw; and the colony screen's modes on each side of
/// the one the original tests at the end.
#[test]
fn colony_cursor_update_matches_the_original() {
    const TOGGLES: [i16; 5] = [0, 1, 2, -1, i16::MIN];
    const PANELS: std::ops::RangeInclusive<i16> = -1..=5;
    const COLONY_MODES: [u8; 3] = [0, 2, 3];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for toggle in TOGGLES {
        for panel in PANELS {
            for market_status in STATUSES {
                for colony_map_status in STATUSES {
                    for colony_mode in COLONY_MODES {
                        for argument in [
                            toggle,
                            panel,
                            i16::from(market_status),
                            i16::from(colony_map_status),
                            i16::from(colony_mode),
                        ] {
                            oracle_input.extend(argument.to_le_bytes());
                        }

                        let mut game = Game::blank();
                        game.panel_toggle = toggle;
                        game.panel_mode = panel;
                        game.indicators[MARKET_INDICATOR].status = market_status;
                        game.indicators[COLONY_MAP_INDICATOR].status = colony_map_status;
                        game.colony_mode = colony_mode;
                        colony_cursor_update(&mut game);
                        ported_results.extend(game.panel_toggle.to_le_bytes());
                    }
                }
            }
        }
    }
    assert_matches_original("colony_cursor_update", &oracle_input, &ported_results);
}
