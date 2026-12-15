//! A power's rebel sentiment, measured each turn and announced to the player as it rises
//! and falls, and the turn of the war once independence is declared.

use crate::allied_landing::{LandingHost, LandingWindows};
use crate::colony_facts::rebel_level;
use crate::control_chain::Controls;
use crate::crown_purchases::royal_edicts;
use crate::game::Game;
use crate::host::TickClock;
use crate::independence_war::revolution_check;
use crate::message_arguments::set_text_arg_i_1038_86cc;
use crate::music::force_mood;
use crate::named_lines::popup_country;
use crate::nation::{Nation, SUPPORT_OFFSET};
use crate::record::{field_position, table_byte_mut};
use crate::succession::conquest;
use crate::text_dialogs::popm;

const ROUTINE: &str = "rebel_check";

/// From this share of rebels, with no power yet out of the game, the War of Spanish
/// Succession is fought, and a rise is announced with the larger text.
const SENTIMENT_OF_SUCCESSION: i16 = 50;
/// The sentiment is announced in steps of ten percent, to a power of four colonists or more.
const PERCENT_OF_A_STEP: i16 = 10;
const POPULATION_TOLD_OF_STEPS: u8 = 4;
/// A fall is announced once the sentiment is more than four short of the step.
const SLACK_BEFORE_A_FALL: i16 = 4;

const MOOD_OF_A_RISE: i16 = 3;
const MOOD_OF_A_FALL: i16 = 1;
const SENTIMENT_ARGUMENT: i16 = 0;
const NATION_SLOT: i16 = 0;
const CAPITAL_KEPT: i16 = 0;
const STEP_FIGURE: i16 = 1;

/// The original's `rebel_check`: the turn's rebel sentiment of `nation`.
///
/// Once independence is declared it is the turn of the war, for the player or for the
/// crown, and nothing else. Before that, the crown makes its edicts to the player, and the
/// share of rebels is kept in the power's record. For the player it is also kept as the
/// game's sentiment: at half or more with no power yet out of the game the War of Spanish
/// Succession is fought, and with four colonists or more each new step of ten percent up or
/// down is announced and kept.
pub fn rebel_check(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
) {
    let (report, fonts) = (&mut *windows.report, windows.fonts);
    let is_independence_declared = game.header.is_independence_declared();
    let is_crown_at_war = is_independence_declared && game.header.mother_country() == nation;
    let is_player = game.header.player_nation() == nation || is_crown_at_war;
    if is_independence_declared {
        if is_player {
            revolution_check(game, host, clock, controls, windows, nation);
        }
        return;
    }
    if is_player {
        royal_edicts(game, host, controls, report, nation, fonts);
    }
    let sentiment = rebel_level(game, nation);
    let position = field_position::<Nation>(nation, SUPPORT_OFFSET);
    *table_byte_mut(&mut game.nations, position, ROUTINE) = sentiment as u8;
    if !is_player {
        return;
    }
    game.header.set_rebel_sentiment(sentiment);
    if sentiment >= SENTIMENT_OF_SUCCESSION && game.header.mother_country() < 0 {
        conquest(game, host, controls, report, fonts);
    }
    if population(game, nation) < POPULATION_TOLD_OF_STEPS {
        return;
    }
    let step = game.header.rebel_step();
    let text: &[u8] = if sentiment / PERCENT_OF_A_STEP > step {
        force_mood(game, host, clock, MOOD_OF_A_RISE);
        if sentiment >= SENTIMENT_OF_SUCCESSION {
            b"REBELUP50"
        } else {
            b"REBELUP"
        }
    } else if sentiment.wrapping_add(SLACK_BEFORE_A_FALL) / PERCENT_OF_A_STEP < step {
        force_mood(game, host, clock, MOOD_OF_A_FALL);
        b"REBELDOWN"
    } else {
        return;
    };
    set_text_arg_i_1038_86cc(&mut game.message_arguments, SENTIMENT_ARGUMENT, sentiment);
    let player = game.header.player_nation();
    popup_country(game, NATION_SLOT, CAPITAL_KEPT, player);
    popm(game, host, controls, report, text, STEP_FIGURE, fonts);
    game.header.set_rebel_step(sentiment / PERCENT_OF_A_STEP);
}

fn population(game: &Game, nation: i16) -> u8 {
    match usize::try_from(nation)
        .ok()
        .and_then(|nation| game.standings.populations.get(nation))
    {
        Some(&population) => population,
        None => panic!("{ROUTINE} reads the population of power {nation}"),
    }
}
