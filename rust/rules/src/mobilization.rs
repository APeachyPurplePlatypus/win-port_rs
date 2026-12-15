//! The Continental Army raised in the rebels' colonies when independence is declared.

use crate::arithmetic::{max_int_1038_86a6, min_int_1038_8680};
use crate::colony::NAME_OFFSET;
use crate::colony_facts::colony_rebel;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::intervention::play_the_mood_of_war;
use crate::map_redraw::force_map;
use crate::map_searches::top_unit_in_square;
use crate::message_arguments::{popup_say, set_name_slot_1038_8775, set_text_arg_i_1038_86cc};
use crate::popup_text::PopupFonts;
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::unit::{Specialty, UnitKind};
use crate::unit_chain::next_unit;
use crate::unit_type::kind_name;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "revolution_mobilize";

/// Colonies where at least this share backs independence raise soldiers.
const REBEL_PERCENT_NEEDED: i16 = 50;
const FEWEST_RAISED: i16 = 1;

const COLONY_SLOT: i16 = 0;
const KIND_SLOT: i16 = 1;
const COUNT_ARGUMENT: i16 = 0;
const ONE_RAISED_TEXT: &[u8] = b"MOBILIZE";
const MANY_RAISED_TEXT: &[u8] = b"MOBILIZE2";
const MOBILIZE_FIGURE: i16 = 1;

/// The original's `revolution_mobilize`: in each of the nation's colonies where at least
/// half the colonists back independence, some of the soldiers and dragoons trained as
/// soldiers become the Continental Army and Cavalry: as many as the population times the
/// support over half, over half, but no more than half the population and at least one,
/// counted from the top of the colony's square. Each colony that raised any is shown and
/// announced.
pub fn revolution_mobilize(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i8,
    fonts: PopupFonts,
) {
    play_the_mood_of_war(game, host);
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        if record.nation() as i8 != nation {
            continue;
        }
        let rebel_percent = colony_rebel(game);
        if rebel_percent < REBEL_PERCENT_NEEDED {
            continue;
        }
        let quota = soldiers_to_raise(i16::from(record.population()), rebel_percent);
        let raised = raise_continentals(game, host, controls, report, quota, fonts);
        if raised != 0 {
            announce_raised(game, host, controls, report, raised, fonts);
        }
    }
}

fn soldiers_to_raise(population: i16, rebel_percent: i16) -> i16 {
    let share_over_half = rebel_percent - REBEL_PERCENT_NEEDED;
    let by_support = population * share_over_half / REBEL_PERCENT_NEEDED;
    let at_most_half = min_int_1038_8680(by_support, population >> 1);
    max_int_1038_86a6(FEWEST_RAISED, at_most_half)
}

/// Turns up to `quota` of the soldiers and dragoons trained as soldiers on the current
/// colony's square into Continental units, from the top, naming the colony and the kind
/// each had for the message. Gives how many were turned.
fn raise_continentals(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    quota: i16,
    fonts: PopupFonts,
) -> i16 {
    let (x, y) = current_colony_square(game);
    let mut still_to_raise = quota;
    let mut raised = 0;
    let mut unit_index = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while still_to_raise > 0 && unit_index >= 0 {
        let unit = game.units.records[unit_index as usize];
        if let Some(continental) = continental_kind(unit.kind()) {
            if unit.specialty() == Specialty::SOLDIER {
                still_to_raise -= 1;
                name_colony_and_kind(game, unit.kind());
                game.units.records[unit_index as usize].set_kind(continental);
                raised += 1;
            }
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    raised
}

fn continental_kind(kind: UnitKind) -> Option<UnitKind> {
    match kind {
        UnitKind::SOLDIERS => Some(UnitKind::CONTINENTAL_ARMY),
        UnitKind::DRAGOONS => Some(UnitKind::CONTINENTAL_CAVALRY),
        _ => None,
    }
}

fn name_colony_and_kind(game: &mut Game, kind: UnitKind) {
    let record = &game.colonies[game.current.colony_record];
    let colony_name = terminated_text(&record.0, NAME_OFFSET, ROUTINE).to_vec();
    set_name_slot_1038_8775(&mut game.message_arguments, COLONY_SLOT, &colony_name);
    let kind_name = kind_name(&game.unit_types, kind, ROUTINE);
    popup_say(game, KIND_SLOT, kind_name);
}

fn announce_raised(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    raised: i16,
    fonts: PopupFonts,
) {
    let (x, y) = current_colony_square(game);
    force_map(game, host, controls, report, x, y, fonts);
    let text = if raised == 1 {
        ONE_RAISED_TEXT
    } else {
        set_text_arg_i_1038_86cc(&mut game.message_arguments, COUNT_ARGUMENT, raised);
        MANY_RAISED_TEXT
    };
    popm(game, host, controls, report, text, MOBILIZE_FIGURE, fonts);
}

fn current_colony_square(game: &Game) -> (i16, i16) {
    let record = &game.colonies[game.current.colony_record];
    (i16::from(record.x()), i16::from(record.y()))
}
