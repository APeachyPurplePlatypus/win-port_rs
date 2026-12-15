//! Burns the missions a European power keeps in a tribe's settlements, telling that power's
//! human player.

use crate::control_chain::Controls;
use crate::diplomacy::{treaty_off, PEACE_TERM};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::popup_say;
use crate::nation::{
    european_controls, is_played_by_a_person, is_played_by_human, EUROPEAN_NATION_COUNT,
};
use crate::nation_words::{get_adjective, get_name};
use crate::popup_text::PopupFonts;
use crate::text_dialogs::{popm, show_text_dialog_1038_865b};
use crate::window_classes::ReportWindowParts;

/// The low four bits of a settlement's mission byte: the power whose missionary lives there.
const MISSION_NATION_MASK: u8 = 0x0f;
const NO_MISSION: i8 = -1;
const BURNED_TEXT: &[u8] = b"INDIANBURN";
/// The figure that tells of burned missions.
const BURNED_FIGURE: i16 = 1;
const TRIBE_SLOT: i16 = 0;
const MISSION_BURNED: &str = "mission_burned";
const NATION_SLOT: i16 = 1;

/// The original's `tribe_burn_missions`: takes from every settlement of a tribe the mission
/// a power keeps there, and where any was taken, names the tribe and the power for the
/// next message and tells the power's player if that is a person.
pub fn tribe_burn_missions(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    tribe: i16,
    nation: i16,
    fonts: PopupFonts,
) {
    let tribe_nation = tribe.wrapping_add(i16::from(EUROPEAN_NATION_COUNT));
    let mut is_any_burned = false;
    for index in 0..game.header.settlement_count() {
        let settlement = game.settlements.get_mut(index as usize).unwrap_or_else(|| {
            panic!("tribe_burn_missions reads settlement {index}, past the settlement table")
        });
        let is_tribes = settlement.owner() == tribe_nation as u8;
        let mission_nation = settlement.mission() as u8 & MISSION_NATION_MASK;
        if is_tribes && i16::from(mission_nation) == nation {
            is_any_burned = true;
            settlement.set_mission(NO_MISSION);
        }
    }
    if !is_any_burned {
        return;
    }
    let tribe_name = get_name(game, tribe_nation);
    popup_say(game, TRIBE_SLOT, tribe_name);
    let adjective = get_adjective(game, nation);
    popup_say(game, NATION_SLOT, adjective);
    if is_played_by_human(nation as u8, &european_controls(&game.nation_texts)) {
        popm(
            game,
            host,
            controls,
            report,
            BURNED_TEXT,
            BURNED_FIGURE,
            fonts,
        );
    }
}

/// The original's `mission_burned`: a tribe burns a power's missions. A person playing the
/// power is shown `text`, where one is given, with the tribe named; the two nations' peace
/// ends, and every mission the power keeps among the tribe is burned.
#[allow(clippy::too_many_arguments)]
pub fn mission_burned(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    text: Option<&[u8]>,
    tribe: i16,
    nation: i16,
    fonts: PopupFonts,
) {
    let tribe_nation = tribe.wrapping_add(i16::from(EUROPEAN_NATION_COUNT));
    let is_a_person_told = is_played_by_a_person(&game.nation_texts, nation, MISSION_BURNED);
    if let (true, Some(text)) = (is_a_person_told, text) {
        let tribe_name = get_name(game, tribe_nation);
        popup_say(game, TRIBE_SLOT, tribe_name);
        show_text_dialog_1038_865b(game, host, controls, report, text, fonts);
    }
    treaty_off(
        &mut game.nations,
        &mut game.tribes,
        tribe_nation,
        nation,
        PEACE_TERM,
    );
    tribe_burn_missions(game, host, controls, report, tribe, nation, fonts);
}
