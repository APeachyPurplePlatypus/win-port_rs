//! The declaration of a foreign power for the rebels, made once in a game.

use std::cell::RefCell;

use crate::colony::NAME_OFFSET;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::message_arguments::{popup_say, set_name_slot_1038_8775};
use crate::music::force_mood;
use crate::named_lines::popup_country;
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::shared_host::SharedHost;
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::text_reader::text_search;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "intervention";

const MOOD_OF_WAR: i16 = 3;
const FRIEND_TEXT: &[u8] = b"FRIEND";
const INTERVENTION_TEXT: &[u8] = b"INTERVENTION";
const INTERVENTION_FIGURE: i16 = 1;

const INTERVENING_COUNTRY_SLOT: i16 = 0;
const PLAYER_COUNTRY_SLOT: i16 = 1;
const FRIEND_SLOT: i16 = 2;
const COLONY_SLOT: i16 = 3;
const ADJECTIVE_SLOT: i16 = 4;

const CAPITAL_KEPT: i16 = 1;
const MADE_SMALL: i16 = 0;
/// The colonies the message may name are those whose status has this bit.
const NAMED_COLONY_FLAG: u8 = 0x40;

/// The original's `intervention`: the foreign power declares for the rebels. The message
/// names the two countries, the power's friend, its adjective and the largest of the
/// player's colonies whose status has bit 0x40, or the first colony where there is none.
/// The declaration is then marked in the game's flags, so that it is made only once.
pub fn intervention(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let named_colony = largest_named_colony(game);
    play_the_mood_of_war(game, host);
    let intervening = game.header.intervention_nation();
    let player = game.header.player_nation();
    popup_country(game, INTERVENING_COUNTRY_SLOT, CAPITAL_KEPT, intervening);
    popup_country(game, PLAYER_COUNTRY_SLOT, MADE_SMALL, player);
    text_search(&mut game.text_reader, host, Some(FRIEND_TEXT), intervening);
    let friend = terminated_text(&game.text_reader.line, 0, ROUTINE).to_vec();
    set_name_slot_1038_8775(&mut game.message_arguments, FRIEND_SLOT, &friend);
    let colony_name = colony_name(game, named_colony);
    set_name_slot_1038_8775(&mut game.message_arguments, COLONY_SLOT, &colony_name);
    let adjective = get_adjective(game, intervening);
    popup_say(game, ADJECTIVE_SLOT, adjective);
    popm(
        game,
        host,
        controls,
        report,
        INTERVENTION_TEXT,
        INTERVENTION_FIGURE,
        fonts,
    );
    game.header.declare_intervention();
}

/// The player's colony of the most colonists among those whose status has the named
/// colony's bit, the first of them on a tie, or colony 0 where there is none. Colonies
/// and the player are told apart by the low byte of the player's nation.
fn largest_named_colony(game: &mut Game) -> usize {
    let player = game.header.player_nation() as u8;
    let mut largest_population: i8 = -1;
    let mut largest_colony = 0;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        if record.nation() != player || record.status() & NAMED_COLONY_FLAG == 0 {
            continue;
        }
        if record.population() > largest_population {
            largest_population = record.population();
            largest_colony = colony as usize;
        }
    }
    largest_colony
}

fn colony_name(game: &Game, colony: usize) -> Vec<u8> {
    let record = &game.colonies[colony];
    terminated_text(&record.0, NAME_OFFSET, ROUTINE).to_vec()
}

pub(crate) fn play_the_mood_of_war(
    game: &mut Game,
    host: &mut (impl CdPlayer + SoundPlayer + TickClock),
) {
    let shared = RefCell::new(host);
    force_mood(
        game,
        &mut SharedHost(&shared),
        &mut SharedHost(&shared),
        MOOD_OF_WAR,
    );
}
