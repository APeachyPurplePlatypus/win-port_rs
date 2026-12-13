//! A missionary founding a mission in a native settlement.

use crate::colony;
use crate::control_chain::Controls;
use crate::current::set_village;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::message_arguments::{popup_say, set_name_slot};
use crate::nation::{has_father, is_played_by_a_person};
use crate::nation_words::get_adjective;
use crate::nearest::find_close_colony;
use crate::popup_text::PopupFonts;
use crate::sound::sound_play;
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::tribe::{piss_factor, pissed};
use crate::tribe_alarm::piss_off;
use crate::unit_removal::delete_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "tribe_mission";
const FATHER_POCAHONTAS: i16 = 16;
const FATHER_JEAN_DE_BREBEUF: i16 = 22;
const FATHER_JUAN_DE_SEPULVEDA: i16 = 23;
const FATHER_BARTOLOME_DE_LAS_CASAS: i16 = 24;
const FRANCE: i16 = 1;
const MISSIONARY: i8 = 24;
const MISSION_NATION_MASK: i8 = 0x0f;
const MISSION_EXPERT: i8 = 0x10;
const ANY_LAND: i16 = -1;
const SOUND_OF_AMEN: u16 = 0x8024;
const MESSAGE_FIGURE: i16 = 4;
/// The message is `MISSION0` to `MISSION3`, its last letter raised by the tribe's mood.
const MESSAGE_NAME: [u8; 8] = *b"MISSION0";
/// How far each mood of the tribe lowers the alarm a mission brings; moods past the last
/// take the last.
const ALARM_BY_MOOD: [i16; 4] = [-25, -15, -10, -5];
const MOOD_OF_SOME_ALARM: i16 = 1;
const MOOD_OF_ALARM: i16 = 2;
const MOOD_OF_GREAT_ALARM: i16 = 3;
const ALARM_SOME: i16 = -5;
const ALARM_GREAT: i16 = 10;

/// The original's `tribe_mission`: a power's missionary founds a mission in the current
/// settlement. The tribe's alarm grows with the power's missions among it and with its
/// mood; a person playing the power is told, with the amen. The settlement takes the
/// mission, an expert one for a trained missionary or with Jean de Brebeuf, the missionary
/// leaves the game, and the tribe's alarm at the power changes.
#[allow(clippy::too_many_arguments)]
pub fn tribe_mission(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &ReportWindowParts,
    unit_index: i16,
    nation: i16,
    named: i16,
    fonts: PopupFonts,
) {
    let missions = missions_felt(game, nation);
    let anger = piss_factor(pissed(&game.tribes, game.current.tribe_requested, nation));
    let mut alarm = (missions << 3).wrapping_add(alarm_of_mood(anger));
    if current_settlement(game).is_capital() {
        alarm = alarm.wrapping_add(alarm.wrapping_abs() << 3);
    }
    let mood = mood_shown(anger, alarm);
    tell_of_the_mission(game, host, controls, report, nation, named, mood, fonts);
    found_the_mission(game, unit_index, nation);
    delete_unit(game, unit_index);
    let tribe = game.current.tribe_requested;
    piss_off(game, host, controls, report, tribe, nation, alarm, fonts);
}

/// The power's missions among the current tribe, as the tribe weighs them.
fn missions_felt(game: &mut Game, nation: i16) -> i16 {
    let tribe = game.current.tribe_requested;
    let saved_settlement = game.current.settlement_requested;
    let mut missions: i16 = 0;
    for settlement in 0..game.header.settlement_count() {
        set_village(game, settlement);
        if game.current.tribe_requested != tribe {
            continue;
        }
        if i16::from(current_settlement(game).mission() & MISSION_NATION_MASK) == nation {
            missions += 1;
        }
    }
    set_village(game, saved_settlement);
    if has_father(&game.nations, nation, FATHER_JUAN_DE_SEPULVEDA) {
        missions = missions.wrapping_add(missions);
    }
    if has_father(&game.nations, nation, FATHER_BARTOLOME_DE_LAS_CASAS) {
        missions >>= 1;
    }
    if has_father(&game.nations, nation, FATHER_POCAHONTAS) {
        missions >>= 1;
    }
    if nation == FRANCE {
        missions >>= 1;
    }
    missions
}

fn alarm_of_mood(mood: i16) -> i16 {
    usize::try_from(mood)
        .ok()
        .and_then(|mood| ALARM_BY_MOOD.get(mood).copied())
        .unwrap_or(ALARM_BY_MOOD[ALARM_BY_MOOD.len() - 1])
}

/// The mood the message shows: the tribe's own, raised by the alarm the mission brings.
fn mood_shown(mood: i16, alarm: i16) -> i16 {
    let mut shown = mood;
    if alarm >= ALARM_SOME {
        shown = shown.max(MOOD_OF_SOME_ALARM);
    }
    if alarm > 0 {
        shown = shown.max(MOOD_OF_ALARM);
    }
    if alarm >= ALARM_GREAT {
        shown = MOOD_OF_GREAT_ALARM;
    }
    shown
}

#[allow(clippy::too_many_arguments)]
fn tell_of_the_mission(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &ReportWindowParts,
    nation: i16,
    named: i16,
    mood: i16,
    fonts: PopupFonts,
) {
    let mut message = MESSAGE_NAME;
    let last = message.len() - 1;
    message[last] = message[last].wrapping_add(mood as u8);
    let settlement = *current_settlement(game);
    let nearest_colony = find_close_colony(
        game,
        i16::from(settlement.x()),
        i16::from(settlement.y()),
        nation,
        ANY_LAND,
    );
    popup_say(game, 0, word_of_nation(&game.data_words.missions, nation));
    if nearest_colony >= 0 {
        let record = &game.colonies[nearest_colony as usize];
        let name = terminated_text(&record.0, colony::NAME_OFFSET, ROUTINE).to_vec();
        set_name_slot(&mut game.message_arguments, 1, &name);
    } else {
        popup_say(game, 1, word_of_nation(&game.data_words.home_ports, nation));
    }
    popup_say(game, 2, season_word(game));
    game.message_arguments.numbers[0] = i32::from(game.header.year());
    popup_say(game, 3, get_adjective(game, named));
    if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        sound_play(game, host, SOUND_OF_AMEN);
        popm(
            game,
            host,
            controls,
            report,
            &message,
            MESSAGE_FIGURE,
            fonts,
        );
    }
}

fn found_the_mission(game: &mut Game, unit_index: i16, nation: i16) {
    let is_trained = game.units.records[unit_index as usize].specialty().0 == MISSIONARY;
    let is_expert = is_trained || has_father(&game.nations, nation, FATHER_JEAN_DE_BREBEUF);
    let mut mission = nation as i8;
    if is_expert {
        mission |= MISSION_EXPERT;
    }
    let record = game.current.settlement_record;
    game.settlements[record].set_mission(mission);
}

fn current_settlement(game: &Game) -> &crate::settlement::Settlement {
    &game.settlements[game.current.settlement_record]
}

fn word_of_nation(words: &[i16], nation: i16) -> i16 {
    usize::try_from(nation)
        .ok()
        .and_then(|nation| words.get(nation).copied())
        .unwrap_or_else(|| panic!("{ROUTINE} reads the word of nation {nation}, past the table"))
}

fn season_word(game: &Game) -> i16 {
    let season = game.header.season();
    usize::try_from(season)
        .ok()
        .and_then(|season| game.data_words.seasons.get(season).copied())
        .unwrap_or_else(|| panic!("{ROUTINE} reads the word of season {season}, past the table"))
}
