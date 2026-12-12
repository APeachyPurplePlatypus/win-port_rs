//! A tribe's alarm at a European power: raising or lowering it, and what follows from that.

use crate::arithmetic::{min_int_1038_8680, minimax};
use crate::control_chain::Controls;
use crate::diplomacy::{get_treaty, treaty_off, PEACE_TERM};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::popup_say;
use crate::mission_burning::tribe_burn_missions;
use crate::nation::{has_father, NationControl, EUROPEAN_NATION_COUNT};
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_i16, write_table_i16};
use crate::settlement::{self, Settlement};
use crate::tribe::{piss_factor, pissed, set_anger};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "piss_off";
const NATION_FRANCE: i16 = 1;
/// Pocahontas: rises in a tribe's alarm at her power are halved.
const FATHER_POCAHONTAS: i16 = 16;
const ALARM_LOWEST: i16 = 0;
const ALARM_HIGHEST: i16 = 100;
/// The alarm compared for a change of step: the highest alarm counts as one below it.
const ALARM_COMPARED_HIGHEST: i16 = 99;
const ALARM_STEP: i16 = 5;
/// Below this alarm a tribe calmed by a power leaves off its war with it.
const ALARM_OF_WAR: i16 = 0x4b;
/// The term a power holds once its player has agreed to attack the tribe.
const ATTACK_AGREED_TERM: i16 = 4;
/// The term of a war between the tribe and the power.
const WAR_TERM: i16 = 2;
/// The missions burn on a roll from 0 to 10 at most one above the power's level of
/// difficulty; a computer power counts as at the second level.
const BURNING_ROLL_HIGHEST: i16 = 10;
const COMPUTER_DIFFICULTY: i16 = 1;
const BURNING_ROLLS_ABOVE_DIFFICULTY: i16 = 1;
/// How far the tribe's mood falls before every settlement forgets its anger at the power.
const MOODS_FALLEN_TO_FORGET: i16 = 1;
/// The anger settlements keep at most when the tribe is content, and otherwise.
const CONTENT_SETTLEMENT_ANGER: i16 = 0x20;
const CALMED_SETTLEMENT_ANGER: i16 = 0x60;
const FORGOTTEN_SETTLEMENT_ANGER: i16 = 0;
const POWER_SLOT: i16 = 0;
const TRIBE_SLOT: i16 = 1;

/// The original's `piss_off`: changes how alarmed a tribe is at a European power by
/// `change`, rises halved for France and again for a power with Pocahontas. A tribe calmed
/// loses the power's agreement to attack it and, calmed enough, the war; a tribe at peace
/// whose alarm reaches the highest may burn the power's missions. Otherwise, when the alarm
/// passes a step of five, the power and the tribe are named for the next message and, if
/// the tribe was calmed, its settlements' anger at the power is cut down.
#[allow(clippy::too_many_arguments)]
pub fn piss_off(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    tribe: i16,
    nation: i16,
    change: i16,
    fonts: PopupFonts,
) {
    let tribe_nation = tribe.wrapping_add(i16::from(EUROPEAN_NATION_COUNT));
    let before = minimax(
        pissed(&game.tribes, tribe, nation),
        ALARM_LOWEST,
        ALARM_HIGHEST,
    );
    let change = change_felt(game, nation, change);
    let after = minimax(
        pissed(&game.tribes, tribe, nation).wrapping_add(change),
        ALARM_LOWEST,
        ALARM_HIGHEST,
    );
    set_anger(&mut game.tribes, tribe, nation, after, ROUTINE);
    // BUG(1995) B108: halved, the moods fall by one at most, so anger is never forgotten.
    let moods_fallen = (piss_factor(before) >> 1) - (piss_factor(after) >> 1);
    let mood_after = piss_factor(after) >> 1;
    let is_calmed = change < 0;
    if is_calmed {
        treaty_off(
            &mut game.nations,
            &mut game.tribes,
            tribe_nation,
            nation,
            ATTACK_AGREED_TERM,
        );
        if after < ALARM_OF_WAR {
            treaty_off(
                &mut game.nations,
                &mut game.tribes,
                tribe_nation,
                nation,
                WAR_TERM,
            );
        }
    }
    let is_at_peace =
        get_treaty(&game.nations, &game.tribes, tribe_nation, nation) & PEACE_TERM != 0;
    if after >= ALARM_HIGHEST && is_at_peace {
        let highest_burning_roll =
            difficulty_for_burning(game, nation).wrapping_add(BURNING_ROLLS_ABOVE_DIFFICULTY);
        if rand_range(&mut game.random, 0, BURNING_ROLL_HIGHEST) <= highest_burning_roll {
            tribe_burn_missions(game, host, controls, report, tribe, nation, fonts);
        }
        return;
    }
    let after_compared = min_int_1038_8680(ALARM_COMPARED_HIGHEST, after);
    if before / ALARM_STEP == after_compared / ALARM_STEP {
        return;
    }
    let power_adjective = get_adjective(game, nation);
    popup_say(game, POWER_SLOT, power_adjective);
    let tribe_adjective = get_adjective(game, tribe_nation);
    popup_say(game, TRIBE_SLOT, tribe_adjective);
    if is_calmed {
        let anger_kept = if moods_fallen > MOODS_FALLEN_TO_FORGET {
            FORGOTTEN_SETTLEMENT_ANGER
        } else if mood_after == 0 {
            CONTENT_SETTLEMENT_ANGER
        } else {
            CALMED_SETTLEMENT_ANGER
        };
        cut_settlements_anger(game, tribe_nation, nation, anger_kept);
    }
}

/// A rise in alarm is halved for France, and halved again for a power with Pocahontas.
fn change_felt(game: &Game, nation: i16, change: i16) -> i16 {
    let mut change = change;
    if nation == NATION_FRANCE && change > 0 {
        change >>= 1;
    }
    if has_father(&game.nations, nation, FATHER_POCAHONTAS) && change > 0 {
        change >>= 1;
    }
    change
}

fn difficulty_for_burning(game: &Game, nation: i16) -> i16 {
    if is_played_by_a_person(game, nation) {
        i16::from(game.header.difficulty())
    } else {
        COMPUTER_DIFFICULTY
    }
}

fn is_played_by_a_person(game: &Game, nation: i16) -> bool {
    if nation >= i16::from(EUROPEAN_NATION_COUNT) {
        return false;
    }
    let nation_text = game.nation_texts.get(nation as usize).unwrap_or_else(|| {
        panic!("{ROUTINE} reads the control of nation {nation}, before the nation table")
    });
    nation_text.control() == NationControl::HUMAN
}

fn cut_settlements_anger(game: &mut Game, tribe_nation: i16, nation: i16, anger_kept: i16) {
    for index in 0..game.header.settlement_count() {
        let owner = game
            .settlements
            .get(index as usize)
            .unwrap_or_else(|| {
                panic!("{ROUTINE} reads settlement {index}, past the settlement table")
            })
            .owner();
        if owner != tribe_nation as u8 {
            continue;
        }
        let position = field_position::<Settlement>(index, settlement::ANGER_OFFSET)
            + i32::from(nation) * settlement::ANGER_ENTRY_BYTES;
        let anger = table_i16(&game.settlements, position, ROUTINE);
        let anger = if anger_kept == FORGOTTEN_SETTLEMENT_ANGER {
            FORGOTTEN_SETTLEMENT_ANGER
        } else {
            min_int_1038_8680(anger, anger_kept)
        };
        write_table_i16(&mut game.settlements, position, anger, ROUTINE);
    }
}
