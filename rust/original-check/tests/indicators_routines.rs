//! Clearing the three indicators of the screen gives the same result as the original
//! routine.
//!
//! Every byte is handed over as it is and nothing is worked out from it, so nothing is left
//! out for the oracle's wider `int`.

use colonization_rules::game::Game;
use colonization_rules::indicators::{refresh_three_indicators, Indicator, INDICATOR_COUNT};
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
